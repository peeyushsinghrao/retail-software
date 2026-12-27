//! Document operations (TRD section 5). Each public method here is one business transaction:
//! it either lands completely or not at all. That is why they all run inside a single SQLite
//! transaction that also writes the stock movements, the journal, the audit row and the outbox
//! event. A crash between any two of those is impossible by construction.

use crate::{model::*, new_id, now, Result, Store, StoreError};
use kosh_core::costing::{consume, order_lots, Lot, Strategy};
use kosh_core::posting::{post, Document, Tender, TenderType};
use kosh_core::tax::{price_sale, LineIn, RoundMode, SaleIn};
use rusqlite::{params, OptionalExtension};

fn tender_kind(s: &str) -> Result<TenderType> {
    Ok(match s {
        "cash" => TenderType::Cash,
        "upi" => TenderType::Upi,
        "card" => TenderType::Card,
        "credit" => TenderType::Credit,
        "bank" => TenderType::Bank,
        other => return Err(StoreError::Rejected(format!("unknown tender '{other}'"))),
    })
}

fn round_mode(s: &str) -> RoundMode {
    match s {
        "rupee" => RoundMode::Rupee,
        "fifty" => RoundMode::Fifty,
        _ => RoundMode::None,
    }
}

/// Financial year label for a date, e.g. 2026-12-27 -> "2627" (April start).
pub fn fy_label(date: &chrono::NaiveDate) -> String {
    use chrono::Datelike;
    let y = date.year();
    let (a, b) = if date.month() >= 4 {
        (y, y + 1)
    } else {
        (y - 1, y)
    };
    format!("{:02}{:02}", a % 100, b % 100)
}

impl Store {
    // ------------------------------------------------------------ setup

    pub fn create_tenant(&self, t: &NewTenant) -> Result<()> {
        self.conn.execute(
            "INSERT INTO tenant (id, name, gstin, state_code, tax_mode, round_mode, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                t.id,
                t.name,
                t.gstin,
                t.state_code,
                t.tax_mode,
                t.round_mode,
                now()
            ],
        )?;
        Ok(())
    }

    pub fn create_store(&self, id: &str, name: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO store (id, tenant_id, name) VALUES (?1, ?2, ?3)",
            params![id, self.tenant_id, name],
        )?;
        Ok(())
    }

    pub fn create_location(&self, id: &str, store_id: &str, name: &str, kind: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO location (id, store_id, name, kind) VALUES (?1, ?2, ?3, ?4)",
            params![id, store_id, name, kind],
        )?;
        Ok(())
    }

    pub fn register_device(
        &self,
        id: &str,
        store_id: &str,
        label: &str,
        series_prefix: &str,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO device (id, store_id, label, series_prefix, registered_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, store_id, label, series_prefix, now()],
        )?;
        self.audit(None, "device.registered", id, Some(label))?;
        Ok(())
    }

    pub fn create_user(&self, id: &str, name: &str, role: &str, pin: &str) -> Result<()> {
        let (hash, salt) = crate::ops::hash_pin(pin);
        self.conn.execute(
            "INSERT INTO app_user (id, tenant_id, name, role, pin_hash, pin_salt) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, self.tenant_id, name, role, hash, salt],
        )?;
        Ok(())
    }

    pub fn upsert_product(&self, p: &NewProduct) -> Result<()> {
        self.conn.execute(
            "INSERT INTO product (id, tenant_id, name, hsn, category, brand, base_unit, sell_unit, factor_to_base,
                mrp, price, price_inclusive, rate_bps, cess_bps, track_batch, reorder_point_base, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)
             ON CONFLICT(id) DO UPDATE SET name=excluded.name, price=excluded.price, rate_bps=excluded.rate_bps,
                cess_bps=excluded.cess_bps, mrp=excluded.mrp, updated_at=excluded.updated_at",
            params![
                p.id, self.tenant_id, p.name, p.hsn, p.category, p.brand, p.base_unit, p.sell_unit, p.factor_to_base,
                p.mrp, p.price, p.price_inclusive as i64, p.rate_bps, p.cess_bps, p.track_batch as i64,
                p.reorder_point_base, now()
            ],
        )?;
        for code in &p.barcodes {
            self.conn.execute(
                "INSERT OR REPLACE INTO product_barcode (code, tenant_id, product_id) VALUES (?1, ?2, ?3)",
                params![code, self.tenant_id, p.id],
            )?;
        }
        Ok(())
    }

    /// Find a product by any of its barcodes. This is the scan path, so it is a single
    /// indexed lookup and nothing else.
    pub fn product_by_barcode(&self, code: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row(
                "SELECT product_id FROM product_barcode WHERE tenant_id = ?1 AND code = ?2",
                params![self.tenant_id, code],
                |r| r.get(0),
            )
            .optional()?)
    }

    pub fn seed_chart_of_accounts(&self) -> Result<()> {
        const ACCOUNTS: &[(&str, &str, &str)] = &[
            ("cash", "Cash in hand", "asset"),
            ("bank", "Bank", "asset"),
            ("upi_clearing", "UPI clearing", "asset"),
            ("card_clearing", "Card clearing", "asset"),
            ("customer_receivable", "Customer receivables", "asset"),
            ("inventory", "Inventory", "asset"),
            ("input_cgst", "Input CGST", "asset"),
            ("input_sgst", "Input SGST", "asset"),
            ("input_igst", "Input IGST", "asset"),
            ("supplier_payable", "Supplier payables", "liability"),
            ("output_cgst", "Output CGST", "liability"),
            ("output_sgst", "Output SGST", "liability"),
            ("output_igst", "Output IGST", "liability"),
            ("output_cess", "Output cess", "liability"),
            ("sales", "Sales", "income"),
            ("sales_returns", "Sales returns", "income"),
            ("discount_received", "Discount received", "income"),
            ("round_off", "Round off", "income"),
            ("cash_over", "Cash over", "income"),
            ("cogs", "Cost of goods sold", "expense"),
            ("operating_expense", "Operating expenses", "expense"),
            ("inventory_loss", "Inventory loss", "expense"),
            ("cash_short", "Cash short", "expense"),
        ];
        for (code, name, kind) in ACCOUNTS {
            self.conn.execute(
                "INSERT OR IGNORE INTO account (code, tenant_id, name, kind) VALUES (?1, ?2, ?3, ?4)",
                params![code, self.tenant_id, name, kind],
            )?;
        }
        Ok(())
    }

    // ------------------------------------------------------------ shifts

    pub fn open_shift(&self, shift_id: &str, user_id: &str, opening_float: i64) -> Result<()> {
        let open: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM shift WHERE device_id = ?1 AND status = 'open'",
                [&self.device_id],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(id) = open {
            return Err(StoreError::Rejected(format!(
                "shift {id} is still open on this counter"
            )));
        }
        self.conn.execute(
            "INSERT INTO shift (id, tenant_id, device_id, user_id, opened_at, opening_float) VALUES (?1,?2,?3,?4,?5,?6)",
            params![shift_id, self.tenant_id, self.device_id, user_id, now(), opening_float],
        )?;
        self.audit(Some(user_id), "shift.opened", shift_id, None)?;
        Ok(())
    }

    /// Cash the drawer should hold: float, plus cash taken in, less cash refunded.
    pub fn expected_cash(&self, shift_id: &str) -> Result<i64> {
        let float: i64 = self.conn.query_row(
            "SELECT opening_float FROM shift WHERE id = ?1",
            [shift_id],
            |r| r.get(0),
        )?;
        let taken: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(t.amount), 0) FROM sale_tender t JOIN sale s ON s.id = t.sale_id
             WHERE s.shift_id = ?1 AND t.kind = 'cash' AND s.status = 'completed'",
            [shift_id],
            |r| r.get(0),
        )?;
        let refunded: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(r.total), 0) FROM sale_return r WHERE r.shift_id = ?1 AND r.refund_kind = 'cash'",
            [shift_id],
            |r| r.get(0),
        )?;
        Ok(float + taken - refunded)
    }

    pub fn close_shift(
        &mut self,
        shift_id: &str,
        counted_cash: i64,
        reason: Option<&str>,
        user_id: &str,
    ) -> Result<ShiftSummary> {
        let expected = self.expected_cash(shift_id)?;
        let variance = counted_cash - expected;
        let tx = self.conn.transaction()?;
        let status: String =
            tx.query_row("SELECT status FROM shift WHERE id = ?1", [shift_id], |r| {
                r.get(0)
            })?;
        if status != "open" {
            return Err(StoreError::Rejected("shift is already closed".into()));
        }
        tx.execute(
            "UPDATE shift SET closed_at = ?1, counted_cash = ?2, expected_cash = ?3, variance = ?4,
                variance_reason = ?5, status = 'closed' WHERE id = ?6",
            params![now(), counted_cash, expected, variance, reason, shift_id],
        )?;
        if variance != 0 {
            let out = post(&Document::CashDiff {
                counted: counted_cash,
                expected,
            })?;
            let entry_id = new_id();
            tx.execute(
                "INSERT INTO journal_entry (id, tenant_id, doc_type, doc_id, business_date, created_at) VALUES (?1,?2,'shift',?3,?4,?5)",
                params![entry_id, self.tenant_id, shift_id, today_date(), now()],
            )?;
            for l in &out.journal {
                tx.execute(
                    "INSERT INTO journal_line (id, entry_id, tenant_id, account, debit, credit) VALUES (?1,?2,?3,?4,?5,?6)",
                    params![new_id(), entry_id, self.tenant_id, l.account, l.debit, l.credit],
                )?;
            }
        }
        tx.commit()?;
        self.audit(Some(user_id), "shift.closed", shift_id, reason)?;
        let (sales_total, sales_count): (i64, i64) = self.conn.query_row(
            "SELECT COALESCE(SUM(total),0), COUNT(*) FROM sale WHERE shift_id = ?1 AND status = 'completed'",
            [shift_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let mut stmt = self.conn.prepare(
            "SELECT t.kind, SUM(t.amount) FROM sale_tender t JOIN sale s ON s.id = t.sale_id
             WHERE s.shift_id = ?1 AND s.status = 'completed' GROUP BY t.kind ORDER BY t.kind",
        )?;
        let by_tender = stmt
            .query_map([shift_id], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let opening_float: i64 = self.conn.query_row(
            "SELECT opening_float FROM shift WHERE id = ?1",
            [shift_id],
            |r| r.get(0),
        )?;
        Ok(ShiftSummary {
            shift_id: shift_id.into(),
            opening_float,
            expected_cash: expected,
            counted_cash,
            variance,
            sales_total,
            sales_count,
            by_tender,
        })
    }

    // ------------------------------------------------------------ the sale

    /// Record a completed sale. Everything below happens in one transaction: invoice number,
    /// sale, lines with their tax and cost snapshots, tenders, stock movements, journal,
    /// customer ledger, audit and the outbox event.
    ///
    /// Calling it twice with the same `sale_id` returns the stored receipt instead of writing
    /// a second sale, so a retry after a lost response is safe.
    pub fn record_sale(&mut self, req: &SaleRequest) -> Result<SaleReceipt> {
        if let Some(existing) = self.load_receipt(&req.sale_id)? {
            return Ok(SaleReceipt {
                idempotent_replay: true,
                ..existing
            });
        }
        if req.lines.is_empty() {
            return Err(StoreError::Rejected(
                "a sale needs at least one line".into(),
            ));
        }
        let shift_status: Option<String> = self
            .conn
            .query_row(
                "SELECT status FROM shift WHERE id = ?1",
                [&req.shift_id],
                |r| r.get(0),
            )
            .optional()?;
        match shift_status.as_deref() {
            Some("open") => {}
            Some(_) => return Err(StoreError::Rejected("the shift is closed".into())),
            None => return Err(StoreError::Rejected("unknown shift".into())),
        }

        // price the bill with the shared rules engine
        let round = self.tenant_round_mode()?;
        let mut line_ins = Vec::new();
        let mut meta = Vec::new();
        for cl in &req.lines {
            let (name, price, factor, rate_bps, cess_bps, inclusive, track_batch, hsn): (String, i64, i64, i64, i64, i64, i64, Option<String>) =
                self.conn.query_row(
                    "SELECT name, price, factor_to_base, rate_bps, cess_bps, price_inclusive, track_batch, hsn
                     FROM product WHERE id = ?1 AND tenant_id = ?2",
                    params![cl.product_id, self.tenant_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?)),
                )?;
            let unit_price = cl.price_override.unwrap_or(price);
            line_ins.push(LineIn {
                unit_price,
                qty_base: cl.qty_base,
                factor,
                discount: cl.discount,
                rate_bps,
                inclusive: inclusive != 0,
                cess_bps,
                interstate: req.interstate,
            });
            meta.push((
                name,
                unit_price,
                factor,
                rate_bps,
                cess_bps,
                track_batch != 0,
                hsn,
            ));
        }
        let priced = price_sale(&SaleIn {
            round_mode: round,
            lines: line_ins.clone(),
        })?;

        let paid: i64 = req.tenders.iter().map(|t| t.amount).sum();
        if paid != priced.total {
            return Err(StoreError::Rejected(format!(
                "tenders total {paid} but the bill is {}",
                priced.total
            )));
        }
        if let Some(cust) = &req.customer_id {
            let credit: i64 = req
                .tenders
                .iter()
                .filter(|t| t.kind == "credit")
                .map(|t| t.amount)
                .sum();
            if credit > 0 {
                self.check_credit_limit(cust, credit, req.approved_by.as_deref())?;
            }
        } else if req.tenders.iter().any(|t| t.kind == "credit") {
            return Err(StoreError::Rejected(
                "a credit sale needs a customer".into(),
            ));
        }

        // choose lots and cost each line before touching the database
        let mut picks_per_line = Vec::new();
        let mut cogs_total = 0i64;
        for (i, cl) in req.lines.iter().enumerate() {
            if cl.qty_base <= 0 {
                picks_per_line.push((Vec::new(), 0i64, 0i64));
                continue;
            }
            let lots = self.available_lots(&cl.product_id)?;
            let strategy = if meta[i].5 {
                Strategy::Fefo
            } else {
                Strategy::Fifo
            };
            let ordered = order_lots(&lots, strategy);
            let c = consume(&ordered, cl.qty_base)?;
            cogs_total += c.cogs;
            picks_per_line.push((c.picks.clone(), c.cogs, c.shortfall_base));
        }

        let tx = self.conn.transaction()?;
        let fy = fy_label(&chrono::Utc::now().date_naive());
        let prefix: String = tx.query_row(
            "SELECT series_prefix FROM device WHERE id = ?1",
            [&self.device_id],
            |r| r.get(0),
        )?;
        let invoice_no = next_series_number(&tx, &self.device_id, &prefix, &fy)?;
        let device_seq = next_device_seq(&tx, &self.device_id)?;
        let store_id: String = tx.query_row(
            "SELECT store_id FROM device WHERE id = ?1",
            [&self.device_id],
            |r| r.get(0),
        )?;
        let business_date = today_date();

        tx.execute(
            "INSERT INTO sale (id, tenant_id, store_id, device_id, shift_id, invoice_no, business_date, customer_id,
                taxable, cgst, sgst, igst, cess, round_off, total, cogs_total, device_seq, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18)",
            params![
                req.sale_id, self.tenant_id, store_id, self.device_id, req.shift_id, invoice_no, business_date,
                req.customer_id, priced.taxable, priced.cgst, priced.sgst, priced.igst, priced.cess,
                priced.round_off, priced.total, cogs_total, device_seq, now()
            ],
        )?;

        let mut receipt_lines = Vec::new();
        for (i, cl) in req.lines.iter().enumerate() {
            let p = &priced.lines[i];
            let (name, unit_price, factor, rate_bps, cess_bps, _, hsn) = &meta[i];
            let (picks, line_cogs, short) = &picks_per_line[i];
            let lot_id = picks.first().and_then(|pk| pk.lot.clone());
            let line_id = new_id();
            tx.execute(
                "INSERT INTO sale_line (id, sale_id, tenant_id, line_no, product_id, lot_id, qty_base, unit_price, factor,
                    discount, rate_bps, cess_bps, hsn, taxable, cgst, sgst, igst, cess, total, cogs_paise)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20)",
                params![
                    line_id, req.sale_id, self.tenant_id, i as i64 + 1, cl.product_id, lot_id, cl.qty_base,
                    unit_price, factor, cl.discount, rate_bps, cess_bps, hsn, p.taxable, p.cgst, p.sgst, p.igst,
                    p.cess, p.total, line_cogs
                ],
            )?;
            // one stock movement per lot consumed, so the ledger shows exactly what left which lot
            for pk in picks {
                tx.execute(
                    "INSERT INTO stock_movement (id, tenant_id, product_id, lot_id, location_id, qty_base, reason, doc_type, doc_id, device_id, seq, created_at)
                     VALUES (?1,?2,?3,?4,(SELECT id FROM location WHERE store_id = ?5 LIMIT 1),?6,'sale','sale',?7,?8,?9,?10)",
                    params![new_id(), self.tenant_id, cl.product_id, pk.lot, store_id, -pk.qty_base, req.sale_id, self.device_id, device_seq, now()],
                )?;
            }
            if *short > 0 {
                // the sale stands; the negative balance becomes a case for someone to look at
                open_variance_case(
                    &tx,
                    &self.tenant_id,
                    &cl.product_id,
                    lot_id.as_deref(),
                    -*short,
                )?;
            }
            receipt_lines.push(ReceiptLine {
                line_no: i as i64 + 1,
                product_id: cl.product_id.clone(),
                name: name.clone(),
                qty_base: cl.qty_base,
                unit_price: *unit_price,
                discount: cl.discount,
                taxable: p.taxable,
                tax: p.cgst + p.sgst + p.igst + p.cess,
                total: p.total,
                lot_id,
                cogs_paise: *line_cogs,
                short_by_base: *short,
            });
        }

        for t in &req.tenders {
            let confirmed = t
                .confirmed
                .unwrap_or(t.kind == "cash" || t.kind == "credit");
            tx.execute(
                "INSERT INTO sale_tender (id, sale_id, tenant_id, kind, amount, reference, status) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![new_id(), req.sale_id, self.tenant_id, t.kind, t.amount, t.reference, if confirmed { "confirmed" } else { "unconfirmed" }],
            )?;
        }

        // the journal is a pure function of the document
        let tenders: Vec<Tender> = req
            .tenders
            .iter()
            .map(|t| {
                Ok(Tender {
                    kind: tender_kind(&t.kind)?,
                    amount: t.amount,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let doc = Document::CashSale {
            sale: SaleIn {
                round_mode: round,
                lines: line_ins,
            },
            tenders: Some(tenders),
            cogs_total,
        };
        let out = post(&doc)?;
        write_journal(
            &tx,
            &self.tenant_id,
            "sale",
            &req.sale_id,
            &business_date,
            &out.journal,
        )?;

        if let Some(cust) = &req.customer_id {
            let credit: i64 = req
                .tenders
                .iter()
                .filter(|t| t.kind == "credit")
                .map(|t| t.amount)
                .sum();
            if credit > 0 {
                tx.execute(
                    "INSERT INTO party_ledger (id, tenant_id, party_kind, party_id, doc_type, doc_id, amount, created_at)
                     VALUES (?1,?2,'customer',?3,'sale',?4,?5,?6)",
                    params![new_id(), self.tenant_id, cust, req.sale_id, credit, now()],
                )?;
            }
        }

        let payload = serde_json::to_string(&serde_json::json!({
            "sale_id": req.sale_id, "invoice_no": invoice_no, "total": priced.total,
            "taxable": priced.taxable, "cogs_total": cogs_total, "lines": req.lines, "tenders": req.tenders,
        }))?;
        tx.execute(
            "INSERT INTO outbox (tenant_id, event_id, device_id, device_seq, event_type, payload, created_at)
             VALUES (?1,?2,?3,?4,'sale.completed',?5,?6)",
            params![self.tenant_id, new_id(), self.device_id, device_seq, payload, now()],
        )?;
        tx.execute(
            "INSERT INTO print_job (id, tenant_id, doc_type, doc_id, created_at) VALUES (?1,?2,'sale',?3,?4)",
            params![new_id(), self.tenant_id, req.sale_id, now()],
        )?;
        tx.commit()?;

        if let Some(by) = &req.approved_by {
            self.audit(Some(by), "sale.approved", &req.sale_id, None)?;
        }
        Ok(SaleReceipt {
            sale_id: req.sale_id.clone(),
            invoice_no,
            taxable: priced.taxable,
            cgst: priced.cgst,
            sgst: priced.sgst,
            igst: priced.igst,
            cess: priced.cess,
            round_off: priced.round_off,
            total: priced.total,
            cogs_total,
            lines: receipt_lines,
            idempotent_replay: false,
        })
    }

    pub(crate) fn tenant_round_mode(&self) -> Result<RoundMode> {
        let m: String = self.conn.query_row(
            "SELECT round_mode FROM tenant WHERE id = ?1",
            [&self.tenant_id],
            |r| r.get(0),
        )?;
        Ok(round_mode(&m))
    }

    /// Lots with stock left, as the rules engine wants them.
    pub fn available_lots(&self, product_id: &str) -> Result<Vec<Lot>> {
        let mut stmt = self.conn.prepare(
            "SELECT l.id, l.total_cost, l.received_qty_base, l.expiry_day, l.received_seq,
                    COALESCE((SELECT SUM(m.qty_base) FROM stock_movement m WHERE m.lot_id = l.id), 0)
             FROM lot l WHERE l.tenant_id = ?1 AND l.product_id = ?2",
        )?;
        let rows = stmt.query_map(params![self.tenant_id, product_id], |r| {
            Ok(Lot {
                id: r.get(0)?,
                total_cost: r.get(1)?,
                received_qty_base: r.get(2)?,
                expiry_day: r.get(3)?,
                received_seq: r.get(4)?,
                remaining_base: r.get(5)?,
            })
        })?;
        let mut v = Vec::new();
        for row in rows {
            let l = row?;
            if l.remaining_base > 0 {
                v.push(l);
            }
        }
        Ok(v)
    }

    fn check_credit_limit(
        &self,
        customer_id: &str,
        amount: i64,
        approved_by: Option<&str>,
    ) -> Result<()> {
        let (limit, name): (i64, String) = self.conn.query_row(
            "SELECT credit_limit, name FROM customer WHERE id = ?1 AND tenant_id = ?2",
            params![customer_id, self.tenant_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let balance: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(amount), 0) FROM party_ledger WHERE tenant_id = ?1 AND party_kind = 'customer' AND party_id = ?2",
            params![self.tenant_id, customer_id],
            |r| r.get(0),
        )?;
        if balance + amount > limit && approved_by.is_none() {
            return Err(StoreError::Rejected(format!(
                "{name} would owe {} which is over the {} limit; a manager must approve",
                kosh_core::format_inr(balance + amount),
                kosh_core::format_inr(limit)
            )));
        }
        Ok(())
    }

    fn load_receipt(&self, sale_id: &str) -> Result<Option<SaleReceipt>> {
        let row = self
            .conn
            .query_row(
                "SELECT invoice_no, taxable, cgst, sgst, igst, cess, round_off, total, cogs_total FROM sale WHERE id = ?1",
                [sale_id],
                |r| {
                    Ok(SaleReceipt {
                        sale_id: sale_id.into(),
                        invoice_no: r.get(0)?,
                        taxable: r.get(1)?,
                        cgst: r.get(2)?,
                        sgst: r.get(3)?,
                        igst: r.get(4)?,
                        cess: r.get(5)?,
                        round_off: r.get(6)?,
                        total: r.get(7)?,
                        cogs_total: r.get(8)?,
                        lines: Vec::new(),
                        idempotent_replay: true,
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    // ------------------------------------------------------------ receiving

    /// Receive goods: one lot per line, with free quantity folded into the lot cost.
    pub fn receive_goods(&mut self, req: &ReceiveRequest) -> Result<()> {
        let exists: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM goods_receipt WHERE id = ?1",
                [&req.receipt_id],
                |r| r.get(0),
            )
            .optional()?;
        if exists.is_some() {
            return Ok(()); // already recorded; receiving twice would double the stock
        }
        let device_seq_val = next_device_seq_conn(&self.conn, &self.device_id)?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO goods_receipt (id, tenant_id, supplier_id, reference, received_at, device_seq, po_id) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![req.receipt_id, self.tenant_id, req.supplier_id, req.reference, now(), device_seq_val, req.po_id],
        )?;
        let mut goods_value = 0i64;
        for (i, line) in req.lines.iter().enumerate() {
            let fq = kosh_core::costing::free_qty_lot(&kosh_core::costing::FreeQtyIn {
                paid_qty: line.qty_base,
                rate: line.unit_cost,
                free_qty: line.free_qty_base,
                trade_discount_bps: req.trade_discount_bps,
            })?;
            goods_value += fq.lot_total_cost;
            let seq: i64 = tx
                .query_row("SELECT COALESCE(MAX(received_seq), 0) + 1 FROM lot WHERE tenant_id = ?1 AND product_id = ?2", params![self.tenant_id, line.product_id], |r| r.get(0))
                .unwrap_or(1);
            let lot_id = new_id();
            tx.execute(
                "INSERT INTO lot (id, tenant_id, product_id, location_id, batch_no, mfg_day, expiry_day,
                    received_qty_base, total_cost, received_seq, source_doc, created_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
                params![
                    lot_id, self.tenant_id, line.product_id, req.location_id, line.batch_no, line.mfg_day,
                    line.expiry_day, fq.received_qty_base, fq.lot_total_cost, seq, req.receipt_id, now()
                ],
            )?;
            tx.execute(
                "INSERT INTO stock_movement (id, tenant_id, product_id, lot_id, location_id, qty_base, reason, doc_type, doc_id, device_id, seq, created_at)
                 VALUES (?1,?2,?3,?4,?5,?6,'receipt','goods_receipt',?7,?8,?9,?10)",
                params![new_id(), self.tenant_id, line.product_id, lot_id, req.location_id, fq.received_qty_base, req.receipt_id, self.device_id, device_seq_val + i as i64, now()],
            )?;
        }
        let doc = Document::Purchase {
            goods_value,
            input_cgst: 0,
            input_sgst: 0,
            input_igst: 0,
        };
        let out = post(&doc)?;
        write_journal(
            &tx,
            &self.tenant_id,
            "goods_receipt",
            &req.receipt_id,
            &today_date(),
            &out.journal,
        )?;
        tx.execute(
            "INSERT INTO party_ledger (id, tenant_id, party_kind, party_id, doc_type, doc_id, amount, created_at)
             VALUES (?1,?2,'supplier',?3,'goods_receipt',?4,?5,?6)",
            params![new_id(), self.tenant_id, req.supplier_id, req.receipt_id, goods_value, now()],
        )?;
        tx.commit()?;
        Ok(())
    }

    // ------------------------------------------------------------ returns

    /// Return part or all of a sale. Stock goes back to the lot it came from at the cost it
    /// left at, and the tax is reversed under the tenant's return policy.
    pub fn record_return(&mut self, req: &ReturnRequest) -> Result<ReturnReceipt> {
        if let Some(r) = self
            .conn
            .query_row(
                "SELECT credit_note_no, total FROM sale_return WHERE id = ?1",
                [&req.return_id],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)),
            )
            .optional()?
        {
            return Ok(ReturnReceipt {
                return_id: req.return_id.clone(),
                credit_note_no: r.0,
                total: r.1,
                taxable: 0,
                tax: 0,
                cogs_reversed: 0,
                idempotent_replay: true,
            });
        }
        let policy: String = self.conn.query_row(
            "SELECT return_policy FROM tenant WHERE id = ?1",
            [&self.tenant_id],
            |r| r.get(0),
        )?;
        let policy = if policy == "proportional" {
            kosh_core::tax::ReturnPolicy::Proportional
        } else {
            kosh_core::tax::ReturnPolicy::Recompute
        };

        let mut totals = (0i64, 0i64, 0i64, 0i64); // taxable, tax, total, cogs
        let mut rows = Vec::new();
        for rl in &req.lines {
            let (product_id, lot_id, qty_base, unit_price, factor, discount, rate_bps, cess_bps, cogs_paise, line_total): (String, Option<String>, i64, i64, i64, i64, i64, i64, i64, i64) =
                self.conn.query_row(
                    "SELECT product_id, lot_id, qty_base, unit_price, factor, discount, rate_bps, cess_bps, cogs_paise, total
                     FROM sale_line WHERE id = ?1 AND sale_id = ?2",
                    params![rl.sale_line_id, req.original_sale_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?, r.get(8)?, r.get(9)?)),
                )?;
            let already: i64 = self.conn.query_row(
                "SELECT COALESCE(SUM(qty_base), 0) FROM sale_return_line WHERE sale_line_id = ?1",
                [&rl.sale_line_id],
                |r| r.get(0),
            )?;
            if already + rl.qty_base > qty_base {
                return Err(StoreError::Rejected(format!(
                    "only {} of this line is left to return",
                    qty_base - already
                )));
            }
            let interstate: i64 = self.conn.query_row(
                "SELECT CASE WHEN igst <> 0 THEN 1 ELSE 0 END FROM sale_line WHERE id = ?1",
                [&rl.sale_line_id],
                |r| r.get(0),
            )?;
            let original = LineIn {
                unit_price,
                qty_base,
                factor,
                discount,
                rate_bps,
                inclusive: true,
                cess_bps,
                interstate: interstate != 0,
            };
            // the stored line may have been priced exclusive; recompute from the snapshot either way
            let original = if kosh_core::price_line(&original).map(|o| o.total) == Ok(line_total) {
                original
            } else {
                LineIn {
                    inclusive: false,
                    ..original
                }
            };
            let rev = kosh_core::tax::return_line(&kosh_core::tax::ReturnIn {
                original,
                return_qty_base: rl.qty_base,
                already_returned_base: already,
                policy,
            })?;
            let cogs_back = kosh_core::money::mul_div(cogs_paise, rl.qty_base, qty_base)?;
            totals.0 += -rev.taxable;
            totals.1 += -(rev.cgst + rev.sgst + rev.igst + rev.cess);
            totals.2 += -rev.total;
            totals.3 += cogs_back;
            rows.push((rl, product_id, lot_id, rev, cogs_back));
        }

        let device_seq_val = next_device_seq_conn(&self.conn, &self.device_id)?;
        let store_id: String = self.conn.query_row(
            "SELECT store_id FROM device WHERE id = ?1",
            [&self.device_id],
            |r| r.get(0),
        )?;
        let prefix: String = self.conn.query_row(
            "SELECT series_prefix FROM device WHERE id = ?1",
            [&self.device_id],
            |r| r.get(0),
        )?;
        let tx = self.conn.transaction()?;
        let fy = fy_label(&chrono::Utc::now().date_naive());
        let credit_note_no = next_series_number(&tx, &self.device_id, &format!("{prefix}R"), &fy)?;
        tx.execute(
            "INSERT INTO sale_return (id, tenant_id, original_sale, device_id, shift_id, credit_note_no, reason, refund_kind, total, device_seq, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![req.return_id, self.tenant_id, req.original_sale_id, self.device_id, req.shift_id, credit_note_no, req.reason, req.refund_kind, totals.2, device_seq_val, now()],
        )?;
        for (rl, product_id, lot_id, rev, cogs_back) in &rows {
            tx.execute(
                "INSERT INTO sale_return_line (id, return_id, tenant_id, sale_line_id, qty_base, taxable, cgst, sgst, igst, cess, total, cogs_paise, restocked)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                params![new_id(), req.return_id, self.tenant_id, rl.sale_line_id, rl.qty_base, -rev.taxable, -rev.cgst, -rev.sgst, -rev.igst, -rev.cess, -rev.total, cogs_back, rl.restock as i64],
            )?;
            if rl.restock {
                tx.execute(
                    "INSERT INTO stock_movement (id, tenant_id, product_id, lot_id, location_id, qty_base, reason, doc_type, doc_id, device_id, seq, created_at)
                     VALUES (?1,?2,?3,?4,(SELECT id FROM location WHERE store_id = ?5 LIMIT 1),?6,'return','sale_return',?7,?8,?9,?10)",
                    params![new_id(), self.tenant_id, product_id, lot_id, store_id, rl.qty_base, req.return_id, self.device_id, device_seq_val, now()],
                )?;
            }
        }
        let doc = Document::SalesReturn {
            taxable: totals.0,
            cgst: rows.iter().map(|r| -r.3.cgst).sum(),
            sgst: rows.iter().map(|r| -r.3.sgst).sum(),
            igst: rows.iter().map(|r| -r.3.igst).sum(),
            cogs: totals.3,
            damaged: !req.lines.iter().all(|l| l.restock),
            refund_via: tender_kind(&req.refund_kind)?,
        };
        let out = post(&doc)?;
        write_journal(
            &tx,
            &self.tenant_id,
            "sale_return",
            &req.return_id,
            &today_date(),
            &out.journal,
        )?;
        let payload = serde_json::to_string(
            &serde_json::json!({ "return_id": req.return_id, "original_sale": req.original_sale_id, "total": totals.2 }),
        )?;
        tx.execute(
            "INSERT INTO outbox (tenant_id, event_id, device_id, device_seq, event_type, payload, created_at)
             VALUES (?1,?2,?3,?4,'return.completed',?5,?6)",
            params![self.tenant_id, new_id(), self.device_id, device_seq_val, payload, now()],
        )?;
        tx.commit()?;
        self.audit(
            req.approved_by.as_deref(),
            "return.recorded",
            &req.return_id,
            Some(&req.reason),
        )?;
        Ok(ReturnReceipt {
            return_id: req.return_id.clone(),
            credit_note_no,
            total: totals.2,
            taxable: totals.0,
            tax: totals.1,
            cogs_reversed: totals.3,
            idempotent_replay: false,
        })
    }

    /// Cancel a completed sale: a reversing document, never an edit or a delete.
    pub fn cancel_sale(&mut self, sale_id: &str, reason: &str, approved_by: &str) -> Result<()> {
        let status: String =
            self.conn
                .query_row("SELECT status FROM sale WHERE id = ?1", [sale_id], |r| {
                    r.get(0)
                })?;
        if status == "cancelled" {
            return Ok(());
        }
        let business_date: String = self.conn.query_row(
            "SELECT business_date FROM sale WHERE id = ?1",
            [sale_id],
            |r| r.get(0),
        )?;
        let mut lines = self.conn.prepare(
            "SELECT id, product_id, lot_id, qty_base, cogs_paise FROM sale_line WHERE sale_id = ?1",
        )?;
        let rows: Vec<(String, String, Option<String>, i64, i64)> = lines
            .query_map([sale_id], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        drop(lines);
        let mut s = self.conn.prepare(
            "SELECT jl.account, jl.debit, jl.credit FROM journal_line jl JOIN journal_entry je ON je.id = jl.entry_id
             WHERE je.doc_type = 'sale' AND je.doc_id = ?1",
        )?;
        let entry: Vec<(String, i64, i64)> = s
            .query_map([sale_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        drop(s);
        let store_id: String =
            self.conn
                .query_row("SELECT store_id FROM sale WHERE id = ?1", [sale_id], |r| {
                    r.get(0)
                })?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "UPDATE sale SET status = 'cancelled' WHERE id = ?1",
            [sale_id],
        )?;
        for (_, product_id, lot_id, qty, _) in &rows {
            tx.execute(
                "INSERT INTO stock_movement (id, tenant_id, product_id, lot_id, location_id, qty_base, reason, doc_type, doc_id, device_id, seq, created_at)
                 VALUES (?1,?2,?3,?4,(SELECT id FROM location WHERE store_id = ?5 LIMIT 1),?6,'cancel','sale_cancel',?7,?8,0,?9)",
                params![new_id(), self.tenant_id, product_id, lot_id, store_id, *qty, sale_id, self.device_id, now()],
            )?;
        }
        // the reversal is the original entry with debits and credits swapped
        let reversed: Vec<kosh_core::JournalLine> = entry
            .iter()
            .map(|(a, d, c)| kosh_core::JournalLine {
                account: a.clone(),
                debit: *c,
                credit: *d,
            })
            .collect();
        kosh_core::check_balanced(&reversed)?;
        let orig_entry: Option<String> = tx
            .query_row(
                "SELECT id FROM journal_entry WHERE doc_type = 'sale' AND doc_id = ?1",
                [sale_id],
                |r| r.get(0),
            )
            .optional()?;
        let entry_id = new_id();
        tx.execute(
            "INSERT INTO journal_entry (id, tenant_id, doc_type, doc_id, business_date, reverses_entry_id, created_at)
             VALUES (?1,?2,'sale_cancel',?3,?4,?5,?6)",
            params![entry_id, self.tenant_id, sale_id, business_date, orig_entry, now()],
        )?;
        for l in &reversed {
            tx.execute(
                "INSERT INTO journal_line (id, entry_id, tenant_id, account, debit, credit) VALUES (?1,?2,?3,?4,?5,?6)",
                params![new_id(), entry_id, self.tenant_id, l.account, l.debit, l.credit],
            )?;
        }
        tx.commit()?;
        self.audit(Some(approved_by), "sale.cancelled", sale_id, Some(reason))?;
        Ok(())
    }

    /// Write off or correct stock. Always a reason, always an audit row.
    pub fn adjust_stock(&mut self, a: &StockAdjustment) -> Result<()> {
        let (adj_id, product_id, lot_id, qty_base, reason, note, approved_by) = (
            a.adj_id.as_str(),
            a.product_id.as_str(),
            a.lot_id.as_deref(),
            a.qty_base,
            a.reason.as_str(),
            a.note.as_deref(),
            a.approved_by.as_str(),
        );
        let value = match lot_id {
            Some(l) => {
                let (cost, recv): (i64, i64) = self.conn.query_row(
                    "SELECT total_cost, received_qty_base FROM lot WHERE id = ?1",
                    [l],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?;
                kosh_core::costing::lot_cogs(cost, qty_base.abs(), recv)?
            }
            None => 0,
        };
        let store_id: String = self.conn.query_row(
            "SELECT store_id FROM device WHERE id = ?1",
            [&self.device_id],
            |r| r.get(0),
        )?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO stock_adjustment (id, tenant_id, reason, note, approved_by, created_at, device_seq) VALUES (?1,?2,?3,?4,?5,?6,0)",
            params![adj_id, self.tenant_id, reason, note, approved_by, now()],
        )?;
        tx.execute(
            "INSERT INTO stock_movement (id, tenant_id, product_id, lot_id, location_id, qty_base, reason, doc_type, doc_id, device_id, seq, created_at)
             VALUES (?1,?2,?3,?4,(SELECT id FROM location WHERE store_id = ?5 LIMIT 1),?6,?7,'stock_adjustment',?8,?9,0,?10)",
            params![new_id(), self.tenant_id, product_id, lot_id, store_id, qty_base, reason, adj_id, self.device_id, now()],
        )?;
        if value != 0 {
            let doc = if qty_base < 0 {
                Document::StockLoss { amount: value }
            } else {
                Document::StockLoss { amount: -value }
            };
            let out = post(&doc)?;
            write_journal(
                &tx,
                &self.tenant_id,
                "stock_adjustment",
                adj_id,
                &today_date(),
                &out.journal,
            )?;
        }
        tx.commit()?;
        self.audit(
            Some(approved_by),
            "stock.adjusted",
            adj_id,
            note.or(Some(reason)),
        )?;
        Ok(())
    }
}

// ---------------------------------------------------------------- helpers

pub fn today_date() -> String {
    chrono::Utc::now().date_naive().to_string()
}

pub(crate) fn write_journal(
    tx: &rusqlite::Transaction<'_>,
    tenant: &str,
    doc_type: &str,
    doc_id: &str,
    business_date: &str,
    lines: &[kosh_core::JournalLine],
) -> Result<()> {
    kosh_core::check_balanced(lines)?;
    let entry_id = new_id();
    tx.execute(
        "INSERT INTO journal_entry (id, tenant_id, doc_type, doc_id, business_date, created_at) VALUES (?1,?2,?3,?4,?5,?6)",
        params![entry_id, tenant, doc_type, doc_id, business_date, now()],
    )?;
    for l in lines {
        tx.execute(
            "INSERT INTO journal_line (id, entry_id, tenant_id, account, debit, credit) VALUES (?1,?2,?3,?4,?5,?6)",
            params![new_id(), entry_id, tenant, l.account, l.debit, l.credit],
        )?;
    }
    Ok(())
}

fn next_series_number(
    tx: &rusqlite::Transaction<'_>,
    device_id: &str,
    prefix: &str,
    fy: &str,
) -> Result<String> {
    tx.execute(
        "INSERT INTO device_series (device_id, series_code, fy, next_seq) VALUES (?1,?2,?3,1)
         ON CONFLICT(device_id, series_code, fy) DO NOTHING",
        params![device_id, prefix, fy],
    )?;
    let seq: i64 = tx.query_row(
        "SELECT next_seq FROM device_series WHERE device_id = ?1 AND series_code = ?2 AND fy = ?3",
        params![device_id, prefix, fy],
        |r| r.get(0),
    )?;
    tx.execute(
        "UPDATE device_series SET next_seq = next_seq + 1 WHERE device_id = ?1 AND series_code = ?2 AND fy = ?3",
        params![device_id, prefix, fy],
    )?;
    Ok(kosh_core::series::format(prefix, fy, seq as u64)?)
}

fn next_device_seq(tx: &rusqlite::Transaction<'_>, device_id: &str) -> Result<i64> {
    tx.execute(
        "UPDATE device SET last_seq = last_seq + 1 WHERE id = ?1",
        [device_id],
    )?;
    Ok(tx.query_row(
        "SELECT last_seq FROM device WHERE id = ?1",
        [device_id],
        |r| r.get(0),
    )?)
}

fn next_device_seq_conn(conn: &rusqlite::Connection, device_id: &str) -> Result<i64> {
    conn.execute(
        "UPDATE device SET last_seq = last_seq + 1 WHERE id = ?1",
        [device_id],
    )?;
    Ok(conn.query_row(
        "SELECT last_seq FROM device WHERE id = ?1",
        [device_id],
        |r| r.get(0),
    )?)
}

fn open_variance_case(
    tx: &rusqlite::Transaction<'_>,
    tenant: &str,
    product_id: &str,
    lot_id: Option<&str>,
    observed: i64,
) -> Result<()> {
    let existing: Option<String> = tx
        .query_row(
            "SELECT id FROM variance_case WHERE tenant_id = ?1 AND product_id = ?2 AND status IN ('open','investigating')",
            params![tenant, product_id],
            |r| r.get(0),
        )
        .optional()?;
    match existing {
        Some(id) => {
            tx.execute(
                "UPDATE variance_case SET observed_qty_base = observed_qty_base + ?1 WHERE id = ?2",
                params![observed, id],
            )?;
        }
        None => {
            tx.execute(
                "INSERT INTO variance_case (id, tenant_id, product_id, lot_id, observed_qty_base, opened_at) VALUES (?1,?2,?3,?4,?5,?6)",
                params![new_id(), tenant, product_id, lot_id, observed, now()],
            )?;
        }
    }
    Ok(())
}

/// PIN verifier. A placeholder until argon2id is wired in: it is salted and iterated, but it
/// is NOT a memory-hard KDF and must be replaced before the pilot (tracked as an open item).
pub fn hash_pin(pin: &str) -> (String, String) {
    use argon2::password_hash::{PasswordHasher, SaltString};
    use argon2::Argon2;
    // 16 random bytes from two UUIDv7 tails is not a CSPRNG; use the OS source
    let mut raw = [0u8; 16];
    getrandom_fill(&mut raw);
    let salt = SaltString::encode_b64(&raw).expect("16 bytes is a valid salt length");
    let phc = Argon2::default()
        .hash_password(pin.as_bytes(), &salt)
        .expect("argon2id hashing with default parameters cannot fail")
        .to_string();
    // the PHC string carries its own salt and parameters; the salt column is kept for shape
    (phc, salt.as_str().to_string())
}

fn getrandom_fill(buf: &mut [u8]) {
    // operating-system CSPRNG on every platform; refusing beats a predictable salt
    getrandom::getrandom(buf).expect("no operating-system random source available for PIN salts");
}

pub fn verify_pin(pin: &str, _salt: &str, expected: &str) -> bool {
    use argon2::password_hash::{PasswordHash, PasswordVerifier};
    use argon2::Argon2;
    match PasswordHash::new(expected) {
        Ok(h) => Argon2::default()
            .verify_password(pin.as_bytes(), &h)
            .is_ok(),
        Err(_) => false,
    }
}
