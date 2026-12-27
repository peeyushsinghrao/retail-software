//! Accounting controls: period locks, expenses, purchase orders and the three-way match.
//!
//! The match answers one question an owner has when a supplier's bill arrives: did we order
//! this, did it arrive, and is the bill for what arrived? It reports differences; it never
//! posts a correction by itself, because a price variance is an accountant's decision.

use crate::model::*;
use crate::ops::write_journal;
use crate::{new_id, now, Result, Store, StoreError};
use kosh_core::TenderType;
use kosh_core::{post, Document};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LineState {
    /// Everything ordered has arrived.
    Complete,
    /// Some has arrived; more is expected.
    Short,
    /// More arrived than was ordered.
    Over,
    /// Nothing has arrived yet.
    NotReceived,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MatchLine {
    pub product_id: String,
    pub name: String,
    pub ordered_qty_base: i64,
    pub received_qty_base: i64,
    pub ordered_cost: i64,
    pub received_cost: i64,
    pub state: LineState,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MatchStatus {
    /// Ordered, received and billed agree, within tolerance.
    Matched,
    /// The bill agrees with what has arrived, but more is still due.
    Partial,
    /// Something does not agree. See `reasons`.
    Mismatch,
    /// No supplier bill has been recorded against this order yet.
    AwaitingInvoice,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MatchReport {
    pub po_id: String,
    pub po_no: String,
    pub status: MatchStatus,
    pub lines: Vec<MatchLine>,
    pub ordered_value: i64,
    pub received_value: i64,
    pub invoiced_value: i64,
    pub reasons: Vec<String>,
    /// Said every time, because it changes what a "mismatch" can mean.
    pub caveats: Vec<String>,
}

fn tender_for(via: &str) -> Result<TenderType> {
    Ok(match via {
        "cash" => TenderType::Cash,
        "bank" => TenderType::Bank,
        "upi" => TenderType::Upi,
        "card" => TenderType::Card,
        other => {
            return Err(StoreError::Rejected(format!(
                "an expense cannot be paid by '{other}'"
            )))
        }
    })
}

fn valid_period(p: &str) -> bool {
    let b = p.as_bytes();
    let digits = |r: std::ops::Range<usize>| {
        r.into_iter()
            .all(|i| b.get(i).is_some_and(u8::is_ascii_digit))
    };
    match p.len() {
        7 => digits(0..4) && b[4] == b'-' && digits(5..7),
        10 => digits(0..4) && b[4] == b'-' && digits(5..7) && b[7] == b'-' && digits(8..10),
        _ => false,
    }
}

impl Store {
    /// Lock a month (`2026-11`) or a single day (`2026-11-30`). After this, nothing can post
    /// into it, and it cannot be reopened.
    pub fn lock_period(&self, period: &str, user_id: &str) -> Result<()> {
        if !valid_period(period) {
            return Err(StoreError::Rejected(format!(
                "'{period}' is not a month (YYYY-MM) or a day (YYYY-MM-DD)"
            )));
        }
        let role: Option<String> = self
            .conn
            .query_row(
                "SELECT role FROM app_user WHERE id = ?1 AND tenant_id = ?2 AND active = 1",
                params![user_id, self.tenant_id],
                |r| r.get(0),
            )
            .optional()?;
        if !matches!(
            role.as_deref(),
            Some("owner") | Some("manager") | Some("accountant")
        ) {
            return Err(StoreError::Rejected(
                "only an owner, manager or accountant can lock a period".into(),
            ));
        }
        self.conn.execute(
            "INSERT INTO accounting_period (id, tenant_id, period, status, locked_at, locked_by)
             VALUES (?1, ?2, ?3, 'locked', ?4, ?5)
             ON CONFLICT (tenant_id, period) DO UPDATE SET status = 'locked', locked_at = excluded.locked_at, locked_by = excluded.locked_by",
            params![new_id(), self.tenant_id, period, now(), user_id],
        )?;
        self.audit(Some(user_id), "period.locked", period, None)?;
        Ok(())
    }

    /// Record an expense and post it to the books in one transaction. Repeating the same
    /// `expense_id` records it once.
    pub fn record_expense(&mut self, req: &ExpenseRequest) -> Result<()> {
        if req.amount <= 0 {
            return Err(StoreError::Rejected(
                "an expense must be for more than zero".into(),
            ));
        }
        if req.category.trim().is_empty() {
            return Err(StoreError::Rejected("say what the expense was for".into()));
        }
        let via = tender_for(&req.paid_via)?;
        let seen: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM expense WHERE id = ?1",
                [&req.expense_id],
                |r| r.get(0),
            )
            .optional()?;
        if seen.is_some() {
            return Ok(());
        }
        let out = post(&Document::Expense {
            amount: req.amount,
            via,
        })?;
        let tx = self.conn.transaction()?;
        write_journal(
            &tx,
            &self.tenant_id,
            "expense",
            &req.expense_id,
            &req.business_date,
            &out.journal,
        )?;
        tx.execute(
            "INSERT INTO expense (id, tenant_id, business_date, category, amount, paid_via, note, approved_by, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![req.expense_id, self.tenant_id, req.business_date, req.category, req.amount, req.paid_via, req.note, req.approved_by, now()],
        )?;
        tx.commit()?;
        self.audit(
            Some(&req.approved_by),
            "expense.recorded",
            &req.expense_id,
            Some(&req.category),
        )?;
        Ok(())
    }

    pub fn create_purchase_order(&mut self, req: &PurchaseOrderRequest) -> Result<()> {
        if req.lines.is_empty() {
            return Err(StoreError::Rejected(
                "an order needs at least one line".into(),
            ));
        }
        let seen: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM purchase_order WHERE id = ?1",
                [&req.po_id],
                |r| r.get(0),
            )
            .optional()?;
        if seen.is_some() {
            return Ok(());
        }
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO purchase_order (id, tenant_id, supplier_id, po_no, created_by, created_at) VALUES (?1,?2,?3,?4,?5,?6)",
            params![req.po_id, self.tenant_id, req.supplier_id, req.po_no, req.created_by, now()],
        )?;
        for l in &req.lines {
            if l.qty_base <= 0 {
                return Err(StoreError::Rejected(
                    "an order line needs a quantity above zero".into(),
                ));
            }
            tx.execute(
                "INSERT INTO purchase_order_line (id, po_id, tenant_id, product_id, qty_base, unit_cost) VALUES (?1,?2,?3,?4,?5,?6)",
                params![new_id(), req.po_id, self.tenant_id, l.product_id, l.qty_base, l.unit_cost],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Record the supplier's bill. Goods were already booked when they were received, so
    /// this posts only the input tax it carries; the difference between the bill's goods
    /// value and what was received is reported by the match, not auto-posted.
    pub fn record_supplier_invoice(&mut self, req: &SupplierInvoiceRequest) -> Result<()> {
        let seen: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM supplier_invoice WHERE id = ?1",
                [&req.invoice_id],
                |r| r.get(0),
            )
            .optional()?;
        if seen.is_some() {
            return Ok(());
        }
        let dup: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM supplier_invoice WHERE tenant_id = ?1 AND supplier_id = ?2 AND invoice_no = ?3",
                params![self.tenant_id, req.supplier_id, req.invoice_no],
                |r| r.get(0),
            )
            .optional()?;
        if dup.is_some() {
            return Err(StoreError::Rejected(format!(
                "this supplier's bill {} is already recorded; recording it again would pay it twice",
                req.invoice_no
            )));
        }
        let tax = req.input_cgst + req.input_sgst + req.input_igst;
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO supplier_invoice (id, tenant_id, supplier_id, invoice_no, invoice_date, goods_value, input_cgst, input_sgst, input_igst, total, created_at, po_id)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            params![
                req.invoice_id, self.tenant_id, req.supplier_id, req.invoice_no, req.invoice_date, req.goods_value,
                req.input_cgst, req.input_sgst, req.input_igst, req.goods_value + tax, now(), req.po_id
            ],
        )?;
        if tax > 0 {
            let out = post(&Document::Purchase {
                goods_value: 0,
                input_cgst: req.input_cgst,
                input_sgst: req.input_sgst,
                input_igst: req.input_igst,
            })?;
            write_journal(
                &tx,
                &self.tenant_id,
                "supplier_invoice",
                &req.invoice_id,
                &req.invoice_date,
                &out.journal,
            )?;
            tx.execute(
                "INSERT INTO party_ledger (id, tenant_id, party_kind, party_id, doc_type, doc_id, amount, created_at)
                 VALUES (?1,?2,'supplier',?3,'supplier_invoice',?4,?5,?6)",
                params![new_id(), self.tenant_id, req.supplier_id, req.invoice_id, tax, now()],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Compare what was ordered, what arrived and what was billed.
    /// `tolerance_bps` is how far apart two values may be and still count as agreeing.
    pub fn three_way_match(&self, po_id: &str, tolerance_bps: i64) -> Result<MatchReport> {
        let po_no: String = self
            .conn
            .query_row(
                "SELECT po_no FROM purchase_order WHERE id = ?1 AND tenant_id = ?2",
                params![po_id, self.tenant_id],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| StoreError::Rejected("no such purchase order".into()))?;
        let mut stmt = self.conn.prepare(
            "SELECT l.product_id, p.name, l.qty_base, l.qty_base * l.unit_cost,
                    COALESCE((SELECT SUM(lot.received_qty_base) FROM lot JOIN goods_receipt g ON g.id = lot.source_doc
                              WHERE g.po_id = l.po_id AND lot.product_id = l.product_id), 0),
                    COALESCE((SELECT SUM(lot.total_cost) FROM lot JOIN goods_receipt g ON g.id = lot.source_doc
                              WHERE g.po_id = l.po_id AND lot.product_id = l.product_id), 0)
             FROM purchase_order_line l JOIN product p ON p.id = l.product_id
             WHERE l.po_id = ?1 ORDER BY p.name",
        )?;
        let lines = stmt
            .query_map([po_id], |r| {
                let ordered: i64 = r.get(2)?;
                let received: i64 = r.get(4)?;
                Ok(MatchLine {
                    product_id: r.get(0)?,
                    name: r.get(1)?,
                    ordered_qty_base: ordered,
                    received_qty_base: received,
                    ordered_cost: r.get(3)?,
                    received_cost: r.get(5)?,
                    state: if received == 0 {
                        LineState::NotReceived
                    } else if received < ordered {
                        LineState::Short
                    } else if received > ordered {
                        LineState::Over
                    } else {
                        LineState::Complete
                    },
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        // anything received against the order that was never on it
        let stray: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM lot JOIN goods_receipt g ON g.id = lot.source_doc
             WHERE g.po_id = ?1 AND lot.product_id NOT IN (SELECT product_id FROM purchase_order_line WHERE po_id = ?1)",
            [po_id],
            |r| r.get(0),
        )?;
        let (n_invoices, invoiced): (i64, i64) = self.conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(goods_value), 0) FROM supplier_invoice WHERE po_id = ?1",
            [po_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let ordered_value: i64 = lines.iter().map(|l| l.ordered_cost).sum();
        let received_value: i64 = lines.iter().map(|l| l.received_cost).sum();

        let within =
            |a: i64, b: i64| (a - b).abs() * 10_000 <= tolerance_bps * a.abs().max(b.abs()).max(1);
        let mut reasons = Vec::new();
        if stray > 0 {
            reasons.push(format!(
                "{stray} item(s) arrived that were not on the order"
            ));
        }
        for l in lines.iter().filter(|l| l.state == LineState::Over) {
            reasons.push(format!(
                "{}: {} arrived but {} was ordered",
                l.name, l.received_qty_base, l.ordered_qty_base
            ));
        }
        let all_in = lines
            .iter()
            .all(|l| matches!(l.state, LineState::Complete | LineState::Over));
        let partial = lines
            .iter()
            .any(|l| l.state == LineState::Short || l.state == LineState::NotReceived);
        if n_invoices > 0 && !within(invoiced, received_value) {
            reasons.push(format!(
                "the supplier billed {invoiced} for goods but {received_value} was received"
            ));
        }
        if all_in && !within(ordered_value, received_value) {
            reasons.push(format!("the delivery came to {received_value} against {ordered_value} ordered: the price differs from the order"));
        }

        let status = if !reasons.is_empty() {
            MatchStatus::Mismatch
        } else if n_invoices == 0 {
            MatchStatus::AwaitingInvoice
        } else if partial {
            MatchStatus::Partial
        } else {
            MatchStatus::Matched
        };
        Ok(MatchReport {
            po_id: po_id.into(),
            po_no,
            status,
            lines,
            ordered_value,
            received_value,
            invoiced_value: invoiced,
            reasons,
            caveats: vec![
                "Free goods given with a delivery count as received quantity, so they can show as 'over'.".into(),
                "A price difference is reported, not posted: whether to book it is the accountant's call.".into(),
            ],
        })
    }
}
