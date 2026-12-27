//! Journal generation (TRD 3.6, 6). Journal lines are a pure function of the document, so the
//! counter, the gateway and any back office compute the same entries from the same event.
//! Every row still needs accountant review (review pack section 5) before it is trusted.

use crate::money::CoreError;
use crate::tax::{price_sale, SaleIn, SaleOut};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TenderType {
    Cash,
    Upi,
    Card,
    Credit,
    Bank,
}

impl TenderType {
    pub fn account(self) -> &'static str {
        match self {
            TenderType::Cash => "cash",
            TenderType::Upi => "upi_clearing",
            TenderType::Card => "card_clearing",
            TenderType::Credit => "customer_receivable",
            TenderType::Bank => "bank",
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct Tender {
    #[serde(rename = "type")]
    pub kind: TenderType,
    pub amount: i64,
}

#[derive(Debug, Serialize, PartialEq, Eq, Clone)]
pub struct JournalLine {
    pub account: String,
    pub debit: i64,
    pub credit: i64,
}

/// Every document kind that posts to the ledger (TRD 6).
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Document {
    CashSale {
        #[serde(flatten)]
        sale: SaleIn,
        #[serde(default)]
        tenders: Option<Vec<Tender>>,
        #[serde(default)]
        cogs_total: i64,
    },
    CreditSale {
        #[serde(flatten)]
        sale: SaleIn,
        #[serde(default)]
        tenders: Option<Vec<Tender>>,
        #[serde(default)]
        cogs_total: i64,
    },
    SplitSale {
        #[serde(flatten)]
        sale: SaleIn,
        #[serde(default)]
        tenders: Option<Vec<Tender>>,
        #[serde(default)]
        cogs_total: i64,
    },
    Purchase {
        goods_value: i64,
        #[serde(default)]
        input_cgst: i64,
        #[serde(default)]
        input_sgst: i64,
        #[serde(default)]
        input_igst: i64,
    },
    SupplierPayment {
        amount: i64,
        #[serde(default)]
        discount_received: i64,
        #[serde(default = "default_cash")]
        via: TenderType,
    },
    CustomerReceipt {
        amount: i64,
        #[serde(default = "default_cash")]
        via: TenderType,
    },
    SalesReturn {
        taxable: i64,
        #[serde(default)]
        cgst: i64,
        #[serde(default)]
        sgst: i64,
        #[serde(default)]
        igst: i64,
        cogs: i64,
        #[serde(default)]
        damaged: bool,
        #[serde(default = "default_cash")]
        refund_via: TenderType,
    },
    StockLoss {
        amount: i64,
    },
    /// Running costs: rent, power, wages. Paid on the spot, so there is no payable.
    Expense {
        amount: i64,
        #[serde(default = "default_cash")]
        via: TenderType,
    },
    CashDiff {
        counted: i64,
        expected: i64,
    },
}

fn default_cash() -> TenderType {
    TenderType::Cash
}

#[derive(Debug, Serialize, PartialEq, Eq, Clone)]
pub struct PostingOut {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sale: Option<SaleOut>,
    pub journal: Vec<JournalLine>,
}

struct Builder(Vec<JournalLine>);

impl Builder {
    fn new() -> Self {
        Builder(Vec::new())
    }
    /// A negative debit is a credit. Journal lines never carry a negative amount, so an
    /// exchange (a bill mixing sales and returns) still reads correctly to an accountant.
    fn dr(&mut self, a: &str, v: i64) {
        match v.cmp(&0) {
            std::cmp::Ordering::Greater => self.0.push(JournalLine {
                account: a.into(),
                debit: v,
                credit: 0,
            }),
            std::cmp::Ordering::Less => self.0.push(JournalLine {
                account: a.into(),
                debit: 0,
                credit: -v,
            }),
            std::cmp::Ordering::Equal => {}
        }
    }
    fn cr(&mut self, a: &str, v: i64) {
        match v.cmp(&0) {
            std::cmp::Ordering::Greater => self.0.push(JournalLine {
                account: a.into(),
                debit: 0,
                credit: v,
            }),
            std::cmp::Ordering::Less => self.0.push(JournalLine {
                account: a.into(),
                debit: -v,
                credit: 0,
            }),
            std::cmp::Ordering::Equal => {}
        }
    }
}

/// Generate the journal for a document and prove it balances before returning it.
pub fn post(doc: &Document) -> Result<PostingOut, CoreError> {
    let mut b = Builder::new();
    let mut sale_out = None;
    match doc {
        Document::CashSale {
            sale,
            tenders,
            cogs_total,
        }
        | Document::CreditSale {
            sale,
            tenders,
            cogs_total,
        }
        | Document::SplitSale {
            sale,
            tenders,
            cogs_total,
        } => {
            let s = price_sale(sale)?;
            let ts: Vec<Tender> = tenders.clone().unwrap_or_else(|| {
                vec![Tender {
                    kind: TenderType::Cash,
                    amount: s.total,
                }]
            });
            let paid: i64 = ts.iter().map(|t| t.amount).sum();
            if paid != s.total {
                return Err(CoreError::BadInput("tenders do not equal the bill total"));
            }
            for t in &ts {
                b.dr(t.kind.account(), t.amount);
            }
            b.cr("sales", s.taxable);
            b.cr("output_cgst", s.cgst);
            b.cr("output_sgst", s.sgst);
            b.cr("output_igst", s.igst);
            b.cr("output_cess", s.cess);
            if s.round_off > 0 {
                b.cr("round_off", s.round_off);
            } else if s.round_off < 0 {
                b.dr("round_off", -s.round_off);
            }
            b.dr("cogs", *cogs_total);
            b.cr("inventory", *cogs_total);
            sale_out = Some(s);
        }
        Document::Purchase {
            goods_value,
            input_cgst,
            input_sgst,
            input_igst,
        } => {
            b.dr("inventory", *goods_value);
            b.dr("input_cgst", *input_cgst);
            b.dr("input_sgst", *input_sgst);
            b.dr("input_igst", *input_igst);
            b.cr(
                "supplier_payable",
                goods_value + input_cgst + input_sgst + input_igst,
            );
        }
        Document::SupplierPayment {
            amount,
            discount_received,
            via,
        } => {
            b.dr("supplier_payable", amount + discount_received);
            b.cr(via.account(), *amount);
            b.cr("discount_received", *discount_received);
        }
        Document::CustomerReceipt { amount, via } => {
            b.dr(via.account(), *amount);
            b.cr("customer_receivable", *amount);
        }
        Document::SalesReturn {
            taxable,
            cgst,
            sgst,
            igst,
            cogs,
            damaged,
            refund_via,
        } => {
            b.dr("sales_returns", *taxable);
            b.dr("output_cgst", *cgst);
            b.dr("output_sgst", *sgst);
            b.dr("output_igst", *igst);
            b.dr(
                if *damaged {
                    "inventory_loss"
                } else {
                    "inventory"
                },
                *cogs,
            );
            b.cr(refund_via.account(), taxable + cgst + sgst + igst);
            b.cr("cogs", *cogs);
        }
        Document::StockLoss { amount } => {
            b.dr("inventory_loss", *amount);
            b.cr("inventory", *amount);
        }
        Document::Expense { amount, via } => {
            b.dr("operating_expense", *amount);
            b.cr(via.account(), *amount);
        }
        Document::CashDiff { counted, expected } => {
            let d = counted - expected;
            if d < 0 {
                b.dr("cash_short", -d);
                b.cr("cash", -d);
            } else {
                b.dr("cash", d);
                b.cr("cash_over", d);
            }
        }
    }
    check_balanced(&b.0)?;
    Ok(PostingOut {
        sale: sale_out,
        journal: b.0,
    })
}

/// A journal must balance to the paisa. There is no tolerance: an unbalanced entry is a bug.
pub fn check_balanced(lines: &[JournalLine]) -> Result<(), CoreError> {
    let d: i64 = lines.iter().map(|x| x.debit).sum();
    let c: i64 = lines.iter().map(|x| x.credit).sum();
    if d == c {
        Ok(())
    } else {
        Err(CoreError::Unbalanced {
            debit: d,
            credit: c,
        })
    }
}

/// Order is not part of the contract; compare sorted.
pub fn sorted_journal(mut j: Vec<JournalLine>) -> Vec<JournalLine> {
    j.sort_by(|a, b| (&a.account, a.debit, a.credit).cmp(&(&b.account, b.debit, b.credit)));
    j
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tax::LineIn;

    fn sale_in(price: i64, rate: i64) -> SaleIn {
        SaleIn {
            round_mode: Default::default(),
            lines: vec![LineIn {
                unit_price: price,
                qty_base: 1,
                factor: 1,
                discount: 0,
                rate_bps: rate,
                inclusive: true,
                cess_bps: 0,
                interstate: false,
            }],
        }
    }

    #[test]
    fn every_document_balances() {
        let docs = vec![
            Document::CashSale {
                sale: sale_in(52000, 500),
                tenders: None,
                cogs_total: 40000,
            },
            Document::Purchase {
                goods_value: 570000,
                input_cgst: 14250,
                input_sgst: 14250,
                input_igst: 0,
            },
            Document::SupplierPayment {
                amount: 500000,
                discount_received: 5000,
                via: TenderType::Bank,
            },
            Document::CustomerReceipt {
                amount: 25000,
                via: TenderType::Cash,
            },
            Document::SalesReturn {
                taxable: 13810,
                cgst: 345,
                sgst: 345,
                igst: 0,
                cogs: 10000,
                damaged: false,
                refund_via: TenderType::Cash,
            },
            Document::StockLoss { amount: 12000 },
            Document::CashDiff {
                counted: 215206,
                expected: 215706,
            },
            Document::CashDiff {
                counted: 215806,
                expected: 215706,
            },
        ];
        for d in docs {
            let out = post(&d).expect("posts");
            check_balanced(&out.journal).expect("balances");
        }
    }

    #[test]
    fn no_journal_line_is_ever_negative() {
        // an exchange: one item sold, one returned on the same bill
        let sale = SaleIn {
            round_mode: Default::default(),
            lines: vec![
                LineIn {
                    unit_price: 52000,
                    qty_base: 1,
                    factor: 1,
                    discount: 0,
                    rate_bps: 500,
                    inclusive: true,
                    cess_bps: 0,
                    interstate: false,
                },
                LineIn {
                    unit_price: 8000,
                    qty_base: -1,
                    factor: 1,
                    discount: 0,
                    rate_bps: 1800,
                    inclusive: true,
                    cess_bps: 0,
                    interstate: false,
                },
            ],
        };
        let out = post(&Document::CashSale {
            sale,
            tenders: None,
            cogs_total: 0,
        })
        .unwrap();
        assert!(
            out.journal.iter().all(|l| l.debit >= 0 && l.credit >= 0),
            "{:?}",
            out.journal
        );
        check_balanced(&out.journal).unwrap();
    }

    #[test]
    fn tenders_must_equal_the_total() {
        let d = Document::SplitSale {
            sale: sale_in(52000, 500),
            tenders: Some(vec![Tender {
                kind: TenderType::Cash,
                amount: 1,
            }]),
            cogs_total: 0,
        };
        assert!(matches!(post(&d), Err(CoreError::BadInput(_))));
    }

    #[test]
    fn a_short_drawer_is_an_expense_and_an_over_is_income() {
        let short = post(&Document::CashDiff {
            counted: 100,
            expected: 600,
        })
        .unwrap()
        .journal;
        assert!(short
            .iter()
            .any(|l| l.account == "cash_short" && l.debit == 500));
        let over = post(&Document::CashDiff {
            counted: 700,
            expected: 600,
        })
        .unwrap()
        .journal;
        assert!(over
            .iter()
            .any(|l| l.account == "cash_over" && l.credit == 100));
    }
}
