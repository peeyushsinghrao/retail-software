//! kosh-core spike (S-01). Rules are PROPOSED (TRD section 3) and need CA/accountant approval.
//! Money is i64 paise, quantity is i64 base units, rates are basis points. No floating point.
//! Rounding: half away from zero, so a return (negative quantity) reverses a sale exactly.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, PartialEq, Eq)]
pub enum CoreError {
    BadInput(&'static str),
    Unbalanced { debit: i64, credit: i64 },
    Overflow,
}

/// Divide `n / d` (d > 0) rounding half away from zero.
pub fn div_round(n: i128, d: i128) -> Result<i128, CoreError> {
    if d <= 0 {
        return Err(CoreError::BadInput("divisor must be positive"));
    }
    let a = n.unsigned_abs();
    let d = d as u128;
    let q = (a + d / 2) / d; // d/2 floors; for odd d the half cannot be exact, for even d it rounds half up
    let q = q as i128;
    Ok(if n < 0 { -q } else { q })
}

fn to_i64(v: i128) -> Result<i64, CoreError> {
    i64::try_from(v).map_err(|_| CoreError::Overflow)
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct LineIn {
    pub unit_price: i64,
    pub qty_base: i64,
    pub factor: i64,
    pub discount: i64,
    pub rate_bps: i64,
    pub inclusive: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LineOut {
    pub amount: i64,
    pub taxable: i64,
    pub cgst: i64,
    pub sgst: i64,
    pub total: i64,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RoundMode {
    None,
    Rupee,
    Fifty,
}

impl RoundMode {
    fn step(self) -> i64 {
        match self {
            RoundMode::None => 1,
            RoundMode::Rupee => 100,
            RoundMode::Fifty => 50,
        }
    }
}

pub fn price_line(l: &LineIn) -> Result<LineOut, CoreError> {
    if l.factor <= 0 {
        return Err(CoreError::BadInput("factor must be positive"));
    }
    if l.rate_bps < 0 || l.discount < 0 {
        return Err(CoreError::BadInput("negative rate or discount"));
    }
    let amount = to_i64(div_round(
        l.unit_price as i128 * l.qty_base as i128,
        l.factor as i128,
    )?)?;
    if l.discount > amount.max(0) {
        return Err(CoreError::BadInput("discount exceeds line amount"));
    }
    let net = amount - l.discount;
    let (taxable, tax, total) = if l.inclusive {
        let taxable = to_i64(div_round(
            net as i128 * 10_000,
            10_000 + l.rate_bps as i128,
        )?)?;
        (taxable, net - taxable, net)
    } else {
        let tax = to_i64(div_round(net as i128 * l.rate_bps as i128, 10_000)?)?;
        (net, tax, net + tax)
    };
    let sgst = tax / 2; // integer division truncates toward zero; the odd paisa goes to CGST
    Ok(LineOut {
        amount,
        taxable,
        cgst: tax - sgst,
        sgst,
        total,
    })
}

#[derive(Debug, Deserialize)]
pub struct SaleIn {
    pub round_mode: RoundMode,
    pub lines: Vec<LineIn>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct SaleOut {
    pub lines: Vec<LineOut>,
    pub taxable: i64,
    pub cgst: i64,
    pub sgst: i64,
    pub total_before_round: i64,
    pub round_off: i64,
    pub total: i64,
}

pub fn price_sale(s: &SaleIn) -> Result<SaleOut, CoreError> {
    let lines: Vec<LineOut> = s.lines.iter().map(price_line).collect::<Result<_, _>>()?;
    let sum = |f: fn(&LineOut) -> i64| lines.iter().map(f).sum::<i64>();
    let total_before_round = sum(|l| l.total);
    let step = s.round_mode.step();
    let rounded = to_i64(div_round(total_before_round as i128, step as i128)? * step as i128)?;
    Ok(SaleOut {
        taxable: sum(|l| l.taxable),
        cgst: sum(|l| l.cgst),
        sgst: sum(|l| l.sgst),
        total_before_round,
        round_off: rounded - total_before_round,
        total: rounded,
        lines,
    })
}

/// Cost of consuming `qty_base` from a lot. Depends only on the lot's constants (TRD 3.5).
pub fn lot_cogs(total_cost: i64, qty_base: i64, received_qty_base: i64) -> Result<i64, CoreError> {
    to_i64(div_round(
        total_cost as i128 * qty_base as i128,
        received_qty_base as i128,
    )?)
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct JournalLine {
    pub account: &'static str,
    pub debit: i64,
    pub credit: i64,
}

pub fn post_cash_sale(s: &SaleOut, cogs_total: i64) -> Result<Vec<JournalLine>, CoreError> {
    let mut l = Vec::new();
    let mut dr = |a: &'static str, v: i64| {
        if v != 0 {
            l.push(JournalLine {
                account: a,
                debit: v,
                credit: 0,
            })
        }
    };
    dr("cash", s.total);
    drop(dr);
    let mut cr = |a: &'static str, v: i64| {
        if v != 0 {
            l.push(JournalLine {
                account: a,
                debit: 0,
                credit: v,
            })
        }
    };
    cr("sales", s.taxable);
    cr("output_cgst", s.cgst);
    cr("output_sgst", s.sgst);
    if s.round_off > 0 {
        cr("round_off", s.round_off);
    }
    cr("inventory", cogs_total);
    if s.round_off < 0 {
        l.push(JournalLine {
            account: "round_off",
            debit: -s.round_off,
            credit: 0,
        });
    }
    if cogs_total != 0 {
        l.push(JournalLine {
            account: "cogs",
            debit: cogs_total,
            credit: 0,
        });
    }
    check_balanced(&l)?;
    Ok(l)
}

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

fn sorted_journal(mut j: Vec<JournalLine>) -> Vec<JournalLine> {
    // Order is part of the contract: debits then credits in the oracle's emission order is NOT assumed;
    // we sort by (account, debit, credit) in both implementations before comparing.
    j.sort_by(|a, b| (a.account, a.debit, a.credit).cmp(&(b.account, b.debit, b.credit)));
    j
}

/// Single JSON entry point used by native tests and the WASM export.
/// Input: {"op": "sale"|"cogs"|"post", "input": {...}}. Output: JSON value or {"error": "..."}.
pub fn eval(op: &str, input: &Value) -> Value {
    let err = |m: String| serde_json::json!({ "error": m });
    match op {
        "sale" => match serde_json::from_value::<SaleIn>(input.clone()) {
            Ok(s) => match price_sale(&s) {
                Ok(o) => serde_json::to_value(o).unwrap(),
                Err(e) => err(format!("{e:?}")),
            },
            Err(e) => err(e.to_string()),
        },
        "cogs" => {
            let g = |k: &str| input.get(k).and_then(Value::as_i64);
            match (g("total_cost"), g("qty_base"), g("received_qty_base")) {
                (Some(a), Some(b), Some(c)) => match lot_cogs(a, b, c) {
                    Ok(v) => serde_json::json!({ "cogs": v }),
                    Err(e) => err(format!("{e:?}")),
                },
                _ => err("missing field".into()),
            }
        }
        "post" => {
            let cogs_total = input.get("cogs_total").and_then(Value::as_i64).unwrap_or(0);
            match serde_json::from_value::<SaleIn>(input.clone()) {
                Ok(s) => match price_sale(&s)
                    .and_then(|o| post_cash_sale(&o, cogs_total).map(|j| (o, j)))
                {
                    Ok((o, j)) => serde_json::json!({ "sale": o, "journal": sorted_journal(j) }),
                    Err(e) => err(format!("{e:?}")),
                },
                Err(e) => err(e.to_string()),
            }
        }
        _ => err("unknown op".into()),
    }
}

// ---- WASM / C ABI: JSON in, JSON out through linear memory (no wasm-bindgen needed for the spike) ----

#[no_mangle]
pub extern "C" fn kosh_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len);
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `ptr`/`len` must come from `kosh_alloc(len)` or from a `kosh_eval` result (`4 + payload` bytes).
#[no_mangle]
pub unsafe extern "C" fn kosh_free(ptr: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(ptr, len, len));
}

/// Request JSON: {"op": "...", "input": {...}}. Returns a buffer: 4-byte LE length + UTF-8 JSON.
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
    let payload = serde_json::to_vec(&out).unwrap();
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

    #[test]
    fn div_round_half_away() {
        assert_eq!(div_round(5, 2).unwrap(), 3);
        assert_eq!(div_round(-5, 2).unwrap(), -3);
        assert_eq!(div_round(4, 3).unwrap(), 1);
        assert_eq!(div_round(-4, 3).unwrap(), -1);
        assert_eq!(div_round(0, 7).unwrap(), 0);
        assert!(div_round(1, 0).is_err());
    }

    #[test]
    fn return_reverses_sale() {
        let sale = LineIn {
            unit_price: 1010,
            qty_base: 1,
            factor: 1,
            discount: 0,
            rate_bps: 500,
            inclusive: false,
        };
        let ret = LineIn {
            qty_base: -1,
            ..sale
        };
        let (a, b) = (price_line(&sale).unwrap(), price_line(&ret).unwrap());
        assert_eq!(
            (a.taxable, a.cgst, a.sgst, a.total),
            (-b.taxable, -b.cgst, -b.sgst, -b.total)
        );
    }

    #[test]
    fn rejects_bad_input() {
        let l = LineIn {
            unit_price: 100,
            qty_base: 1,
            factor: 0,
            discount: 0,
            rate_bps: 0,
            inclusive: false,
        };
        assert!(price_line(&l).is_err());
        let l = LineIn {
            factor: 1,
            discount: 200,
            ..l
        };
        assert!(price_line(&l).is_err());
    }

    /// Deterministic property test: every random cash sale posts a balanced journal.
    #[test]
    fn random_sales_post_balanced() {
        let mut x: u64 = 0x9E3779B97F4A7C15;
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
                })
                .collect();
            let mode = [RoundMode::None, RoundMode::Rupee, RoundMode::Fifty][(next() % 3) as usize];
            let s = price_sale(&SaleIn {
                round_mode: mode,
                lines,
            })
            .unwrap();
            let j = post_cash_sale(&s, (next() % 10_000) as i64).unwrap();
            check_balanced(&j).unwrap();
        }
    }
}

/// Indian digit grouping: `123456789` paise -> `"12,34,567.89"`. Negative amounts get a leading `-`.
/// Currency symbol handling is the caller's job (thermal code pages often lack the rupee sign).
pub fn format_inr(paise: i64) -> String {
    let neg = paise < 0;
    let a = paise.unsigned_abs();
    let (rupees, p) = (a / 100, a % 100);
    let s = rupees.to_string();
    let grouped = if s.len() <= 3 {
        s
    } else {
        let (head, tail) = s.split_at(s.len() - 3);
        let mut parts: Vec<String> = Vec::new();
        let hb = head.as_bytes();
        let mut i = hb.len();
        while i > 0 {
            let start = i.saturating_sub(2);
            parts.push(head[start..i].to_string());
            i = start;
        }
        parts.reverse();
        format!("{},{}", parts.join(","), tail)
    };
    format!("{}{grouped}.{p:02}", if neg { "-" } else { "" })
}

#[cfg(test)]
mod fmt_tests {
    use super::format_inr;
    #[test]
    fn indian_grouping() {
        assert_eq!(format_inr(0), "0.00");
        assert_eq!(format_inr(5), "0.05");
        assert_eq!(format_inr(99_999), "999.99");
        assert_eq!(format_inr(100_000), "1,000.00");
        assert_eq!(format_inr(12_345_678), "1,23,456.78");
        assert_eq!(format_inr(12_345_678_900), "12,34,56,789.00");
        assert_eq!(format_inr(-100_050), "-1,000.50");
        assert!(format_inr(i64::MIN).contains(','));
    }
}
