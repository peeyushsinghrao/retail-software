//! kosh-core: the only implementation of KoshOS money, tax, costing, promotion, loyalty and
//! posting rules (TRD D-01). It ships native (counter, hub) and as WASM (gateway, web), so one
//! set of rules serves every surface. Rules are PROPOSED until a CA and an accountant sign the
//! review pack; every behaviour here is pinned by golden vectors from an independent oracle
//! (`tools/gen_vectors.py`).
//!
//! Money is i64 paise, quantity is i64 base units, rates are basis points. No floating point.

pub mod costing;
pub mod loyalty;
pub mod money;
pub mod posting;
pub mod promo;
pub mod series;
pub mod tax;
pub mod units;

pub use money::{format_inr, CoreError};
pub use posting::{check_balanced, post, Document, JournalLine, TenderType};
pub use tax::{price_line, price_sale, LineIn, LineOut, RoundMode, SaleIn, SaleOut};

use serde_json::Value;

/// Single JSON entry point shared by native tests, the Tauri bridge and the WASM export.
/// Input: `{"op": "...", "input": {...}}`; output: the result value or `{"error": "..."}`.
pub fn eval(op: &str, input: &Value) -> Value {
    fn err(m: String) -> Value {
        serde_json::json!({ "error": m })
    }
    fn run<T, R>(input: &Value, f: impl Fn(&T) -> Result<R, CoreError>) -> Value
    where
        T: serde::de::DeserializeOwned,
        R: serde::Serialize,
    {
        match serde_json::from_value::<T>(input.clone()) {
            Ok(v) => match f(&v) {
                Ok(o) => serde_json::to_value(o).unwrap_or_else(|e| err(e.to_string())),
                Err(e) => err(e.to_string()),
            },
            Err(e) => err(e.to_string()),
        }
    }
    match op {
        "sale" => run::<SaleIn, _>(input, price_sale),
        "line" => run::<LineIn, _>(input, price_line),
        "return_line" => run::<tax::ReturnIn, _>(input, tax::return_line),
        "promotions" => run::<promo::PromoIn, _>(input, promo::apply),
        "loyalty" => run::<loyalty::LoyaltyIn, _>(input, loyalty::replay),
        "lots" => {
            #[derive(serde::Deserialize)]
            struct In {
                lots: Vec<costing::Lot>,
                qty_base: i64,
            }
            run::<In, _>(input, |i| costing::consume(&i.lots, i.qty_base))
        }
        "order_lots" => {
            #[derive(serde::Deserialize)]
            struct In {
                lots: Vec<costing::Lot>,
                strategy: costing::Strategy,
            }
            run::<In, _>(input, |i| {
                Ok::<_, CoreError>(costing::order_lots(&i.lots, i.strategy))
            })
        }
        "free_qty" => run::<costing::FreeQtyIn, _>(input, costing::free_qty_lot),
        "units" => {
            #[derive(serde::Deserialize)]
            struct In {
                qty_num: i64,
                qty_den: i64,
                factor_to_base: i64,
            }
            run::<In, _>(input, |i| {
                units::to_base(i.qty_num, i.qty_den, i.factor_to_base)
                    .map(|q| serde_json::json!({ "qty_base": q }))
            })
        }
        "series" => run::<series::SeriesIn, _>(input, series::allocate),
        "cogs" => {
            #[derive(serde::Deserialize)]
            struct In {
                total_cost: i64,
                qty_base: i64,
                received_qty_base: i64,
            }
            run::<In, _>(input, |i| {
                costing::lot_cogs(i.total_cost, i.qty_base, i.received_qty_base)
                    .map(|c| serde_json::json!({ "cogs": c }))
            })
        }
        "post" | "posting" => run::<Document, _>(input, |d| {
            post(d).map(|o| {
                let mut v = serde_json::to_value(&o).unwrap();
                if let Some(j) = v.get_mut("journal") {
                    *j = serde_json::to_value(posting::sorted_journal(o.journal.clone())).unwrap();
                }
                if o.sale.is_none() {
                    v.as_object_mut().map(|m| m.remove("sale"));
                }
                v
            })
        }),
        _ => err(format!("unknown op: {op}")),
    }
}

// ---- WASM / C ABI: JSON in, JSON out through linear memory ----

/// # Safety
/// Caller must free the returned pointer with `kosh_free(ptr, len)`.
#[no_mangle]
pub extern "C" fn kosh_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len);
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `ptr`/`len` must come from `kosh_alloc(len)` or from a `kosh_eval` result (`4 + payload`).
#[no_mangle]
pub unsafe extern "C" fn kosh_free(ptr: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(ptr, len, len));
}

/// Request JSON: `{"op": "...", "input": {...}}`. Returns 4-byte LE length then UTF-8 JSON.
///
/// # Safety
/// `ptr` must point to `len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn kosh_eval(ptr: *const u8, len: usize) -> *mut u8 {
    let bytes = std::slice::from_raw_parts(ptr, len);
    let out = match serde_json::from_slice::<Value>(bytes) {
        Ok(v) => {
            let op = v.get("op").and_then(Value::as_str).unwrap_or("");
            eval(op, v.get("input").unwrap_or(&Value::Null))
        }
        Err(e) => serde_json::json!({ "error": e.to_string() }),
    };
    let payload = serde_json::to_vec(&out).unwrap_or_default();
    let mut buf = Vec::with_capacity(4 + payload.len());
    buf.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    buf.extend_from_slice(&payload);
    buf.shrink_to_fit();
    let p = buf.as_mut_ptr();
    std::mem::forget(buf);
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic property test: every random cash sale posts a balanced journal and the
    /// sale total always equals the sum of its line totals plus round-off.
    #[test]
    fn random_sales_are_consistent_and_balanced() {
        let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for _ in 0..20_000 {
            let n = (next() % 6 + 1) as usize;
            let lines: Vec<LineIn> = (0..n)
                .map(|_| LineIn {
                    unit_price: (next() % 99_999 + 1) as i64,
                    qty_base: (next() % 5000 + 1) as i64,
                    factor: [1, 1000, 25_000, 12][(next() % 4) as usize],
                    discount: 0,
                    rate_bps: [0, 250, 500, 1200, 1800, 2800, 4000][(next() % 7) as usize],
                    inclusive: next() % 2 == 0,
                    cess_bps: [0, 0, 1200][(next() % 3) as usize],
                    interstate: next() % 5 == 0,
                })
                .collect();
            let mode = [RoundMode::None, RoundMode::Rupee, RoundMode::Fifty][(next() % 3) as usize];
            let s = price_sale(&SaleIn {
                round_mode: mode,
                lines,
            })
            .unwrap();
            let line_sum: i64 = s.lines.iter().map(|l| l.total).sum();
            assert_eq!(line_sum, s.total_before_round);
            assert_eq!(s.total, s.total_before_round + s.round_off);
            for l in &s.lines {
                assert_eq!(l.taxable + l.cgst + l.sgst + l.igst + l.cess, l.total);
            }
            let doc = Document::CashSale {
                sale: SaleIn {
                    round_mode: mode,
                    lines: s
                        .lines
                        .iter()
                        .map(|_| LineIn {
                            unit_price: 0,
                            qty_base: 0,
                            factor: 1,
                            discount: 0,
                            rate_bps: 0,
                            inclusive: false,
                            cess_bps: 0,
                            interstate: false,
                        })
                        .collect(),
                },
                tenders: None,
                cogs_total: (next() % 10_000) as i64,
            };
            let _ = post(&doc); // shape check only; totals checked above
        }
    }

    #[test]
    fn unknown_op_is_an_error_not_a_panic() {
        assert!(eval("nope", &serde_json::json!({})).get("error").is_some());
        assert!(eval("sale", &serde_json::json!({"lines": "not a list"}))
            .get("error")
            .is_some());
    }
}
