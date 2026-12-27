//! Reports: GST returns, the books, and the figures an owner acts on.
//!
//! Every figure here is derived from posted documents. Nothing is recomputed from today's
//! rates: a sale carries the tax split and the cost it was given when it happened, so a
//! return filed in April still shows what was actually charged in March.
//!
//! **These are not certified.** The shapes follow the published GSTR-1 and GSTR-3B tables,
//! but no qualified accountant has reviewed them, and KoshOS does not file anything. The
//! output is working papers for the shop's accountant, and says so on its face.

use crate::{Result, Store, StoreError};
use rusqlite::params;
use serde::{Deserialize, Serialize};

/// One row of the GSTR-1 B2C (small) table: sales to unregistered buyers, by rate.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct B2cRow {
    pub place_of_supply: String,
    pub rate_bps: i64,
    pub taxable: i64,
    pub cgst: i64,
    pub sgst: i64,
    pub igst: i64,
    pub cess: i64,
    pub invoices: i64,
}

/// One row of the HSN summary, which GSTR-1 requires alongside the value tables.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HsnRow {
    pub hsn: String,
    pub description: String,
    pub uqc: String,
    pub qty_base: i64,
    pub factor: i64,
    pub taxable: i64,
    pub cgst: i64,
    pub sgst: i64,
    pub igst: i64,
    pub cess: i64,
    pub total: i64,
}

/// A sale to a registered buyer, which GSTR-1 reports invoice by invoice.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct B2bRow {
    pub gstin: String,
    pub invoice_no: String,
    pub invoice_date: String,
    pub place_of_supply: String,
    pub rate_bps: i64,
    pub taxable: i64,
    pub cgst: i64,
    pub sgst: i64,
    pub igst: i64,
    pub cess: i64,
    pub invoice_total: i64,
}

/// Credit notes, which reduce the period's liability.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreditNoteRow {
    pub note_no: String,
    pub note_date: String,
    pub against_invoice: String,
    pub rate_bps: i64,
    pub taxable: i64,
    pub cgst: i64,
    pub sgst: i64,
    pub igst: i64,
    pub cess: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gstr1 {
    pub from: String,
    pub to: String,
    pub gstin: Option<String>,
    pub b2c: Vec<B2cRow>,
    pub b2b: Vec<B2bRow>,
    pub credit_notes: Vec<CreditNoteRow>,
    pub hsn: Vec<HsnRow>,
    /// Sales of goods that carry no GST. They belong in the return, not in the rate tables.
    pub nil_rated_taxable: i64,
    pub notice: String,
}

/// The 3.1(a) line of GSTR-3B: outward taxable supplies, as one set of totals.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Gstr3bSummary {
    pub from: String,
    pub to: String,
    pub taxable: i64,
    pub cgst: i64,
    pub sgst: i64,
    pub igst: i64,
    pub cess: i64,
    pub nil_rated_exempt: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrialBalanceRow {
    pub account: String,
    pub name: String,
    pub debit: i64,
    pub credit: i64,
}

/// Profit and loss for a period. Gross profit is sales net of tax, less what the goods cost.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProfitAndLoss {
    pub from: String,
    pub to: String,
    pub sales_ex_tax: i64,
    pub returns_ex_tax: i64,
    pub net_sales: i64,
    pub cost_of_goods_sold: i64,
    pub gross_profit: i64,
    pub expenses: i64,
    pub net_profit: i64,
}

fn check_range(from: &str, to: &str) -> Result<()> {
    if from > to {
        return Err(StoreError::Rejected(format!(
            "the period starts after it ends: {from} to {to}"
        )));
    }
    Ok(())
}

const NOTICE: &str = "Working papers prepared by KoshOS from posted records. \
Not reviewed by a qualified accountant and not filed with any authority. \
Check against the portal before filing.";

impl Store {
    /// The GSTR-1 tables for a period, from what was actually charged.
    pub fn gstr1(&self, from: &str, to: &str) -> Result<Gstr1> {
        check_range(from, to)?;
        let gstin: Option<String> = self
            .conn
            .query_row(
                "SELECT gstin FROM tenant WHERE id = ?1",
                [&self.tenant_id],
                |r| r.get(0),
            )
            .unwrap_or(None);
        let state: String = self
            .conn
            .query_row(
                "SELECT COALESCE(state_code, '') FROM tenant WHERE id = ?1",
                [&self.tenant_id],
                |r| r.get(0),
            )
            .unwrap_or_default();

        // B2C: everything not billed to a registered buyer, grouped by rate. Nil-rated goods
        // are counted separately, because a 0% line is not a rate band.
        let mut stmt = self.conn.prepare(
            "SELECT l.rate_bps,
                    SUM(l.taxable), SUM(l.cgst), SUM(l.sgst), SUM(l.igst), SUM(l.cess),
                    COUNT(DISTINCT s.id)
             FROM sale_line l
             JOIN sale s ON s.id = l.sale_id
             LEFT JOIN customer c ON c.id = s.customer_id
             WHERE s.tenant_id = ?1 AND s.business_date BETWEEN ?2 AND ?3
               AND s.status = 'completed'
               AND (c.gstin IS NULL OR c.gstin = '')
               AND (l.cgst + l.sgst + l.igst) > 0
             GROUP BY l.rate_bps ORDER BY l.rate_bps",
        )?;
        let b2c = stmt
            .query_map(params![self.tenant_id, from, to], |r| {
                Ok(B2cRow {
                    place_of_supply: state.clone(),
                    rate_bps: r.get(0)?,
                    taxable: r.get(1)?,
                    cgst: r.get(2)?,
                    sgst: r.get(3)?,
                    igst: r.get(4)?,
                    cess: r.get(5)?,
                    invoices: r.get(6)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        let nil_rated_taxable: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(SUM(l.taxable), 0) FROM sale_line l JOIN sale s ON s.id = l.sale_id
                 WHERE s.tenant_id = ?1 AND s.business_date BETWEEN ?2 AND ?3 AND s.status = 'completed'
                   AND (l.cgst + l.sgst + l.igst) = 0",
                params![self.tenant_id, from, to],
                |r| r.get(0),
            )
            .unwrap_or(0);

        // B2B: invoice by invoice, as the return requires
        let mut stmt = self.conn.prepare(
            "SELECT c.gstin, s.invoice_no, s.business_date, l.rate_bps,
                    SUM(l.taxable), SUM(l.cgst), SUM(l.sgst), SUM(l.igst), SUM(l.cess), s.total
             FROM sale_line l
             JOIN sale s ON s.id = l.sale_id
             JOIN customer c ON c.id = s.customer_id
             WHERE s.tenant_id = ?1 AND s.business_date BETWEEN ?2 AND ?3
               AND s.status = 'completed' AND c.gstin IS NOT NULL AND c.gstin <> ''
             GROUP BY s.id, l.rate_bps ORDER BY s.business_date, s.invoice_no, l.rate_bps",
        )?;
        let b2b = stmt
            .query_map(params![self.tenant_id, from, to], |r| {
                Ok(B2bRow {
                    gstin: r.get(0)?,
                    invoice_no: r.get(1)?,
                    invoice_date: r.get(2)?,
                    place_of_supply: state.clone(),
                    rate_bps: r.get(3)?,
                    taxable: r.get(4)?,
                    cgst: r.get(5)?,
                    sgst: r.get(6)?,
                    igst: r.get(7)?,
                    cess: r.get(8)?,
                    invoice_total: r.get(9)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        // Credit notes reduce the period's liability and are reported against the original bill.
        let mut stmt = self.conn.prepare(
            "SELECT r.credit_note_no, substr(r.created_at, 1, 10), s.invoice_no, sl.rate_bps,
                    SUM(rl.taxable), SUM(rl.cgst), SUM(rl.sgst), SUM(rl.igst), SUM(rl.cess)
             FROM sale_return_line rl
             JOIN sale_return r ON r.id = rl.return_id
             JOIN sale_line sl ON sl.id = rl.sale_line_id
             JOIN sale s ON s.id = r.original_sale
             WHERE r.tenant_id = ?1 AND substr(r.created_at, 1, 10) BETWEEN ?2 AND ?3
             GROUP BY r.id, sl.rate_bps ORDER BY r.created_at, r.credit_note_no",
        )?;
        let credit_notes = stmt
            .query_map(params![self.tenant_id, from, to], |r| {
                Ok(CreditNoteRow {
                    note_no: r.get(0)?,
                    note_date: r.get(1)?,
                    against_invoice: r.get(2)?,
                    rate_bps: r.get(3)?,
                    taxable: r.get(4)?,
                    cgst: r.get(5)?,
                    sgst: r.get(6)?,
                    igst: r.get(7)?,
                    cess: r.get(8)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        // HSN summary. A missing HSN is reported as such rather than guessed: filing a wrong
        // code is worse than showing the owner which products still need one.
        let mut stmt = self.conn.prepare(
            "SELECT COALESCE(NULLIF(l.hsn, ''), '(not set)'),
                    MIN(p.name), COALESCE(p.base_unit, 'NOS'), p.factor_to_base,
                    SUM(l.qty_base), SUM(l.taxable), SUM(l.cgst), SUM(l.sgst), SUM(l.igst),
                    SUM(l.cess), SUM(l.total)
             FROM sale_line l
             JOIN sale s ON s.id = l.sale_id
             JOIN product p ON p.id = l.product_id
             WHERE s.tenant_id = ?1 AND s.business_date BETWEEN ?2 AND ?3 AND s.status = 'completed'
             GROUP BY COALESCE(NULLIF(l.hsn, ''), '(not set)'), p.base_unit, p.factor_to_base
             ORDER BY 1",
        )?;
        let hsn = stmt
            .query_map(params![self.tenant_id, from, to], |r| {
                Ok(HsnRow {
                    hsn: r.get(0)?,
                    description: r.get(1)?,
                    uqc: r.get(2)?,
                    factor: r.get(3)?,
                    qty_base: r.get(4)?,
                    taxable: r.get(5)?,
                    cgst: r.get(6)?,
                    sgst: r.get(7)?,
                    igst: r.get(8)?,
                    cess: r.get(9)?,
                    total: r.get(10)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(Gstr1 {
            from: from.into(),
            to: to.into(),
            gstin,
            b2c,
            b2b,
            credit_notes,
            hsn,
            nil_rated_taxable,
            notice: NOTICE.into(),
        })
    }

    /// GSTR-3B's outward-supply summary: the same sales, totalled.
    ///
    /// Credit notes are netted off, because 3B reports the period's net liability.
    pub fn gstr3b(&self, from: &str, to: &str) -> Result<Gstr3bSummary> {
        check_range(from, to)?;
        let g1 = self.gstr1(from, to)?;
        let mut s = Gstr3bSummary {
            from: from.into(),
            to: to.into(),
            taxable: 0,
            cgst: 0,
            sgst: 0,
            igst: 0,
            cess: 0,
            nil_rated_exempt: g1.nil_rated_taxable,
        };
        for r in g1.b2c.iter() {
            s.taxable += r.taxable;
            s.cgst += r.cgst;
            s.sgst += r.sgst;
            s.igst += r.igst;
            s.cess += r.cess;
        }
        for r in g1.b2b.iter() {
            s.taxable += r.taxable;
            s.cgst += r.cgst;
            s.sgst += r.sgst;
            s.igst += r.igst;
            s.cess += r.cess;
        }
        for r in g1.credit_notes.iter() {
            s.taxable -= r.taxable;
            s.cgst -= r.cgst;
            s.sgst -= r.sgst;
            s.igst -= r.igst;
            s.cess -= r.cess;
        }
        Ok(s)
    }

    /// The trial balance as at a date. Debits and credits must agree, or the books are wrong.
    pub fn trial_balance_as_at(&self, as_at: &str) -> Result<Vec<TrialBalanceRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT a.code, a.name,
                    COALESCE(SUM(jl.debit), 0), COALESCE(SUM(jl.credit), 0)
             FROM account a
             LEFT JOIN journal_line jl ON jl.account = a.code AND jl.tenant_id = a.tenant_id
             LEFT JOIN journal_entry je ON je.id = jl.entry_id AND je.business_date <= ?2
             WHERE a.tenant_id = ?1 AND (jl.id IS NULL OR je.id IS NOT NULL)
             GROUP BY a.code, a.name
             HAVING COALESCE(SUM(jl.debit), 0) <> 0 OR COALESCE(SUM(jl.credit), 0) <> 0
             ORDER BY a.code",
        )?;
        let rows = stmt
            .query_map(params![self.tenant_id, as_at], |r| {
                Ok(TrialBalanceRow {
                    account: r.get(0)?,
                    name: r.get(1)?,
                    debit: r.get(2)?,
                    credit: r.get(3)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Profit and loss for a period, from posted documents.
    pub fn profit_and_loss(&self, from: &str, to: &str) -> Result<ProfitAndLoss> {
        check_range(from, to)?;
        let sales_ex_tax: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(SUM(l.taxable), 0) FROM sale_line l JOIN sale s ON s.id = l.sale_id
                 WHERE s.tenant_id = ?1 AND s.business_date BETWEEN ?2 AND ?3 AND s.status = 'completed'",
                params![self.tenant_id, from, to],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let returns_ex_tax: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(SUM(rl.taxable), 0) FROM sale_return_line rl JOIN sale_return r ON r.id = rl.return_id
                 WHERE r.tenant_id = ?1 AND substr(r.created_at, 1, 10) BETWEEN ?2 AND ?3",
                params![self.tenant_id, from, to],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let cogs: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(SUM(l.cogs_paise), 0) FROM sale_line l JOIN sale s ON s.id = l.sale_id
                 WHERE s.tenant_id = ?1 AND s.business_date BETWEEN ?2 AND ?3 AND s.status = 'completed'",
                params![self.tenant_id, from, to],
                |r| r.get(0),
            )
            .unwrap_or(0);
        // expenses are the debit balances on expense accounts for the period
        let expenses: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(SUM(jl.debit) - SUM(jl.credit), 0)
                 FROM journal_line jl
                 JOIN journal_entry je ON je.id = jl.entry_id
                 JOIN account a ON a.code = jl.account AND a.tenant_id = jl.tenant_id
                 WHERE jl.tenant_id = ?1 AND je.business_date BETWEEN ?2 AND ?3
                   AND a.kind = 'expense' AND a.code <> 'cogs'",
                params![self.tenant_id, from, to],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let net_sales = sales_ex_tax - returns_ex_tax;
        let gross_profit = net_sales - cogs;
        Ok(ProfitAndLoss {
            from: from.into(),
            to: to.into(),
            sales_ex_tax,
            returns_ex_tax,
            net_sales,
            cost_of_goods_sold: cogs,
            gross_profit,
            expenses,
            net_profit: gross_profit - expenses,
        })
    }

    /// Write the GSTR-1 tables as CSV files an accountant can open.
    pub fn export_gstr1_csv(
        &self,
        from: &str,
        to: &str,
        dir: &std::path::Path,
    ) -> Result<Vec<std::path::PathBuf>> {
        let g = self.gstr1(from, to)?;
        std::fs::create_dir_all(dir)
            .map_err(|e| StoreError::Rejected(format!("cannot write to {}: {e}", dir.display())))?;
        let mut written = Vec::new();

        let rupees = |p: i64| format!("{}.{:02}", p / 100, (p % 100).abs());

        let mut b2c =
            String::from("Place of supply,Rate %,Taxable value,CGST,SGST,IGST,Cess,Invoices\n");
        for r in &g.b2c {
            b2c.push_str(&format!(
                "{},{},{},{},{},{},{},{}\n",
                r.place_of_supply,
                r.rate_bps as f64 / 100.0,
                rupees(r.taxable),
                rupees(r.cgst),
                rupees(r.sgst),
                rupees(r.igst),
                rupees(r.cess),
                r.invoices
            ));
        }
        b2c.push_str(&format!("\n# {}\n", g.notice));
        let p = dir.join("gstr1_b2c.csv");
        std::fs::write(&p, b2c).map_err(|e| StoreError::Rejected(e.to_string()))?;
        written.push(p);

        let mut hsn =
            String::from("HSN,Description,UQC,Quantity,Taxable value,CGST,SGST,IGST,Cess,Total\n");
        for r in &g.hsn {
            hsn.push_str(&format!(
                "{},\"{}\",{},{},{},{},{},{},{},{}\n",
                r.hsn,
                r.description.replace('"', "'"),
                r.uqc,
                r.qty_base as f64 / r.factor as f64,
                rupees(r.taxable),
                rupees(r.cgst),
                rupees(r.sgst),
                rupees(r.igst),
                rupees(r.cess),
                rupees(r.total)
            ));
        }
        hsn.push_str(&format!("\n# {}\n", g.notice));
        let p = dir.join("gstr1_hsn.csv");
        std::fs::write(&p, hsn).map_err(|e| StoreError::Rejected(e.to_string()))?;
        written.push(p);

        let mut b2b = String::from("GSTIN,Invoice,Date,Place of supply,Rate %,Taxable value,CGST,SGST,IGST,Cess,Invoice total\n");
        for r in &g.b2b {
            b2b.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{}\n",
                r.gstin,
                r.invoice_no,
                r.invoice_date,
                r.place_of_supply,
                r.rate_bps as f64 / 100.0,
                rupees(r.taxable),
                rupees(r.cgst),
                rupees(r.sgst),
                rupees(r.igst),
                rupees(r.cess),
                rupees(r.invoice_total)
            ));
        }
        b2b.push_str(&format!("\n# {}\n", g.notice));
        let p = dir.join("gstr1_b2b.csv");
        std::fs::write(&p, b2b).map_err(|e| StoreError::Rejected(e.to_string()))?;
        written.push(p);

        Ok(written)
    }
}

/// What a cart comes to, without recording anything.
///
/// The counter needs this on every keystroke, and a caller that wants to know the total
/// before taking payment should not have to write a sale to find out. It reads the same
/// catalogue and calls the same rules engine as `record_sale`, so the two cannot disagree.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Quote {
    pub taxable: i64,
    pub cgst: i64,
    pub sgst: i64,
    pub igst: i64,
    pub cess: i64,
    pub round_off: i64,
    pub total: i64,
    pub lines: Vec<QuoteLine>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct QuoteLine {
    pub line_no: i64,
    pub product_id: String,
    pub name: String,
    pub qty_base: i64,
    pub factor: i64,
    pub unit_price: i64,
    pub discount: i64,
    pub taxable: i64,
    pub tax: i64,
    pub total: i64,
    pub hsn: Option<String>,
}

impl Store {
    pub fn quote(&self, lines: &[crate::model::CartLine], interstate: bool) -> Result<Quote> {
        let round = self.tenant_round_mode()?;
        let mut ins = Vec::new();
        let mut meta = Vec::new();
        for cl in lines {
            let (name, price, factor, rate_bps, cess_bps, inclusive, hsn): (
                String,
                i64,
                i64,
                i64,
                i64,
                i64,
                Option<String>,
            ) = self.conn.query_row(
                "SELECT name, price, factor_to_base, rate_bps, cess_bps, price_inclusive, hsn
                     FROM product WHERE id = ?1 AND tenant_id = ?2",
                params![cl.product_id, self.tenant_id],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                    ))
                },
            )?;
            let unit_price = cl.price_override.unwrap_or(price);
            ins.push(kosh_core::tax::LineIn {
                unit_price,
                qty_base: cl.qty_base,
                factor,
                discount: cl.discount,
                rate_bps,
                inclusive: inclusive != 0,
                cess_bps,
                interstate,
            });
            meta.push((
                name,
                unit_price,
                factor,
                hsn,
                cl.product_id.clone(),
                cl.discount,
            ));
        }
        let priced = kosh_core::price_sale(&kosh_core::tax::SaleIn {
            round_mode: round,
            lines: ins,
        })?;
        let out = priced
            .lines
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let (name, unit_price, factor, hsn, product_id, discount) = meta[i].clone();
                QuoteLine {
                    line_no: i as i64 + 1,
                    product_id,
                    name,
                    qty_base: lines[i].qty_base,
                    factor,
                    unit_price,
                    discount,
                    taxable: p.taxable,
                    tax: p.cgst + p.sgst + p.igst + p.cess,
                    total: p.total,
                    hsn,
                }
            })
            .collect();
        Ok(Quote {
            taxable: priced.taxable,
            cgst: priced.cgst,
            sgst: priced.sgst,
            igst: priced.igst,
            cess: priced.cess,
            round_off: priced.round_off,
            total: priced.total,
            lines: out,
        })
    }
}
