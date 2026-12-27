//! Pricing and GST (TRD 3.2). Rates are data (effective-dated tax packs), never constants:
//! India moved to 5%/18% plus 40% on 22 Sep 2025, so a hard-coded rate would be wrong by now.
//! Design influence: FloCafe's MIT "data-only tax packs" decision record; no code was copied.

use crate::money::{bps_of, div_round, split_half, to_i64, CoreError};
use serde::{Deserialize, Serialize};

/// A line as presented for pricing. Amounts are paise, quantities are base units.
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct LineIn {
    pub unit_price: i64,
    pub qty_base: i64,
    /// Base units per selling unit (1 for pieces, 1000 for kg->g).
    pub factor: i64,
    #[serde(default)]
    pub discount: i64,
    pub rate_bps: i64,
    pub inclusive: bool,
    #[serde(default)]
    pub cess_bps: i64,
    #[serde(default)]
    pub interstate: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LineOut {
    pub amount: i64,
    pub taxable: i64,
    pub igst: i64,
    pub cgst: i64,
    pub sgst: i64,
    pub cess: i64,
    pub total: i64,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RoundMode {
    #[default]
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

/// Price one line. Inclusive prices preserve what the customer pays; exclusive prices add tax.
pub fn price_line(l: &LineIn) -> Result<LineOut, CoreError> {
    if l.factor <= 0 {
        return Err(CoreError::BadInput("factor must be positive"));
    }
    if l.rate_bps < 0 || l.cess_bps < 0 || l.discount < 0 {
        return Err(CoreError::BadInput("negative rate or discount"));
    }
    let amount = to_i64(div_round(
        l.unit_price as i128 * l.qty_base as i128,
        l.factor as i128,
    )?)?;
    // a discount is a magnitude: it always reduces what the line is worth, on a sale or a return
    if l.discount > amount.abs() {
        return Err(CoreError::BadInput("discount exceeds line amount"));
    }
    let net = amount - l.discount * amount.signum();
    let (taxable, tax, cess, total) = if l.inclusive {
        let taxable = to_i64(div_round(
            net as i128 * 10_000,
            10_000 + l.rate_bps as i128 + l.cess_bps as i128,
        )?)?;
        let tax = bps_of(taxable, l.rate_bps)?;
        (taxable, tax, net - taxable - tax, net)
    } else {
        let tax = bps_of(net, l.rate_bps)?;
        let cess = bps_of(net, l.cess_bps)?;
        (net, tax, cess, net + tax + cess)
    };
    let (igst, cgst, sgst) = if l.interstate {
        (tax, 0, 0)
    } else {
        let (c, s) = split_half(tax);
        (0, c, s)
    };
    Ok(LineOut {
        amount,
        taxable,
        igst,
        cgst,
        sgst,
        cess,
        total,
    })
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SaleIn {
    #[serde(default)]
    pub round_mode: RoundMode,
    pub lines: Vec<LineIn>,
}

#[derive(Debug, Serialize, PartialEq, Eq, Clone)]
pub struct SaleOut {
    pub lines: Vec<LineOut>,
    pub taxable: i64,
    pub cgst: i64,
    pub sgst: i64,
    pub igst: i64,
    pub cess: i64,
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
        igst: sum(|l| l.igst),
        cess: sum(|l| l.cess),
        total_before_round,
        round_off: rounded - total_before_round,
        total: rounded,
        lines,
    })
}

/// How a partial return reverses tax. CA question C5 is open, so both behaviours exist and the
/// tenant chooses; the pilot default is `Recompute`.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ReturnPolicy {
    /// Price the returned quantity afresh at the original rate.
    Recompute,
    /// Take the original line's own amounts pro rata; the last return absorbs the remainder.
    Proportional,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReturnIn {
    pub original: LineIn,
    pub return_qty_base: i64,
    #[serde(default)]
    pub already_returned_base: i64,
    pub policy: ReturnPolicy,
}

pub fn return_line(r: &ReturnIn) -> Result<LineOut, CoreError> {
    if r.return_qty_base <= 0 || r.return_qty_base + r.already_returned_base > r.original.qty_base {
        return Err(CoreError::BadInput(
            "return quantity outside the original line",
        ));
    }
    match r.policy {
        ReturnPolicy::Recompute => {
            let mut l = r.original;
            l.qty_base = -r.return_qty_base;
            // the discount belongs to the whole line: take the returned share of it
            l.discount =
                crate::money::mul_div(r.original.discount, r.return_qty_base, r.original.qty_base)?;
            price_line(&l)
        }
        ReturnPolicy::Proportional => {
            let o = price_line(&r.original)?;
            let q = r.original.qty_base;
            let share = |v: i64, upto: i64| crate::money::mul_div(v, upto, q);
            let f = |v: i64| -> Result<i64, CoreError> {
                Ok(-(share(v, r.already_returned_base + r.return_qty_base)?
                    - share(v, r.already_returned_base)?))
            };
            Ok(LineOut {
                amount: f(o.amount)?,
                taxable: f(o.taxable)?,
                igst: f(o.igst)?,
                cgst: f(o.cgst)?,
                sgst: f(o.sgst)?,
                cess: f(o.cess)?,
                total: f(o.total)?,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(price: i64, qty: i64, rate: i64, incl: bool) -> LineIn {
        LineIn {
            unit_price: price,
            qty_base: qty,
            factor: 1,
            discount: 0,
            rate_bps: rate,
            inclusive: incl,
            cess_bps: 0,
            interstate: false,
        }
    }

    #[test]
    fn inclusive_preserves_what_the_customer_pays() {
        let o = price_line(&l(11800, 1, 1800, true)).unwrap();
        assert_eq!(o.total, 11800);
        assert_eq!(o.taxable + o.cgst + o.sgst, 11800);
    }

    #[test]
    fn return_reverses_sale_exactly() {
        let sale = l(1010, 1, 500, false);
        let mut ret = sale;
        ret.qty_base = -1;
        let (a, b) = (price_line(&sale).unwrap(), price_line(&ret).unwrap());
        assert_eq!(
            (a.taxable, a.cgst, a.sgst, a.total),
            (-b.taxable, -b.cgst, -b.sgst, -b.total)
        );
    }

    #[test]
    fn interstate_uses_igst_only() {
        let mut x = l(11800, 1, 1800, true);
        x.interstate = true;
        let o = price_line(&x).unwrap();
        assert!(o.igst > 0 && o.cgst == 0 && o.sgst == 0);
    }

    #[test]
    fn two_half_returns_can_differ_from_the_sale_by_a_paisa() {
        // the 1-paisa question put to the CA (review pack C5)
        let orig = LineIn {
            unit_price: 14800,
            qty_base: 2,
            factor: 1,
            discount: 600,
            rate_bps: 500,
            inclusive: true,
            cess_bps: 0,
            interstate: false,
        };
        let whole = price_line(&orig).unwrap();
        let mut sum = 0;
        for already in [0, 1] {
            let r = return_line(&ReturnIn {
                original: orig,
                return_qty_base: 1,
                already_returned_base: already,
                policy: ReturnPolicy::Recompute,
            })
            .unwrap();
            sum += -r.taxable;
        }
        assert!(
            (sum - whole.taxable).abs() <= 1,
            "difference should be at most one paisa, got {}",
            sum - whole.taxable
        );
        // proportional policy reverses exactly
        let mut psum = 0;
        for already in [0, 1] {
            let r = return_line(&ReturnIn {
                original: orig,
                return_qty_base: 1,
                already_returned_base: already,
                policy: ReturnPolicy::Proportional,
            })
            .unwrap();
            psum += -r.taxable;
        }
        assert_eq!(psum, whole.taxable);
    }

    #[test]
    fn a_discount_reduces_the_magnitude_of_a_return_too() {
        let sale = LineIn {
            unit_price: 14800,
            qty_base: 1,
            factor: 1,
            discount: 300,
            rate_bps: 500,
            inclusive: true,
            cess_bps: 0,
            interstate: false,
        };
        let ret = LineIn {
            qty_base: -1,
            ..sale
        };
        assert_eq!(price_line(&sale).unwrap().total, 14500);
        assert_eq!(price_line(&ret).unwrap().total, -14500);
    }

    #[test]
    fn rejects_bad_input() {
        let mut x = l(100, 1, 0, false);
        x.factor = 0;
        assert!(price_line(&x).is_err());
        let mut y = l(100, 1, 0, false);
        y.discount = 200;
        assert!(price_line(&y).is_err());
    }
}
