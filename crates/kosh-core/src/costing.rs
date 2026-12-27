//! Cost lots and COGS (TRD 3.5, D-03). A sale's cost is fixed from the lot's own constants at
//! the moment of sale, so two offline counters cannot disagree about it and a later purchase
//! never rewrites a past sale's profit.

use crate::money::{mul_div, CoreError};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct Lot {
    pub id: String,
    pub remaining_base: i64,
    pub total_cost: i64,
    pub received_qty_base: i64,
    /// Days since epoch; `None` for items without expiry. Used by FEFO ordering.
    #[serde(default)]
    pub expiry_day: Option<i64>,
    /// Receipt order, used by FIFO and to break FEFO ties.
    #[serde(default)]
    pub received_seq: i64,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Strategy {
    Fifo,
    Fefo,
}

#[derive(Debug, Serialize, PartialEq, Eq, Clone)]
pub struct Pick {
    pub lot: Option<String>,
    pub qty_base: i64,
    pub cogs: i64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub short: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq, Clone)]
pub struct Consumption {
    pub picks: Vec<Pick>,
    pub cogs: i64,
    pub shortfall_base: i64,
}

/// Cost of taking `qty_base` from one lot.
pub fn lot_cogs(total_cost: i64, qty_base: i64, received_qty_base: i64) -> Result<i64, CoreError> {
    if received_qty_base == 0 {
        return Err(CoreError::BadInput("lot received quantity is zero"));
    }
    mul_div(total_cost, qty_base, received_qty_base)
}

/// Order lots for consumption. FEFO puts the earliest expiry first (lots without an expiry
/// last); FIFO uses receipt order. Ties break on receipt order then id, so the result is stable.
pub fn order_lots(lots: &[Lot], strategy: Strategy) -> Vec<Lot> {
    let mut v: Vec<Lot> = lots.to_vec();
    match strategy {
        Strategy::Fifo => v.sort_by(|a, b| (a.received_seq, &a.id).cmp(&(b.received_seq, &b.id))),
        Strategy::Fefo => v.sort_by(|a, b| {
            let key = |l: &Lot| {
                (
                    l.expiry_day.is_none(),
                    l.expiry_day.unwrap_or(i64::MAX),
                    l.received_seq,
                )
            };
            (key(a), a.id.clone()).cmp(&(key(b), b.id.clone()))
        }),
    }
    v
}

/// Consume `qty_base` from lots already in consumption order. A shortfall is allowed and
/// costed at the last lot's unit cost (zero when there is no lot at all): the sale is never
/// blocked by a stale count, and the negative balance becomes a variance case upstream.
pub fn consume(lots: &[Lot], qty_base: i64) -> Result<Consumption, CoreError> {
    if qty_base < 0 {
        return Err(CoreError::BadInput("consume quantity must not be negative"));
    }
    let mut need = qty_base;
    let mut picks = Vec::new();
    let mut total: i64 = 0;
    for lot in lots {
        if need <= 0 {
            break;
        }
        let take = need.min(lot.remaining_base);
        if take <= 0 {
            continue;
        }
        let c = lot_cogs(lot.total_cost, take, lot.received_qty_base)?;
        picks.push(Pick {
            lot: Some(lot.id.clone()),
            qty_base: take,
            cogs: c,
            short: false,
        });
        total = total.checked_add(c).ok_or(CoreError::Overflow)?;
        need -= take;
    }
    if need > 0 {
        let last = lots.last();
        let c = match last {
            Some(l) => lot_cogs(l.total_cost, need, l.received_qty_base)?,
            None => 0,
        };
        picks.push(Pick {
            lot: last.map(|l| l.id.clone()),
            qty_base: need,
            cogs: c,
            short: true,
        });
        total = total.checked_add(c).ok_or(CoreError::Overflow)?;
    }
    Ok(Consumption {
        picks,
        cogs: total,
        shortfall_base: need.max(0),
    })
}

#[derive(Debug, Deserialize)]
pub struct FreeQtyIn {
    pub paid_qty: i64,
    pub rate: i64,
    pub free_qty: i64,
    pub trade_discount_bps: i64,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct FreeQtyOut {
    pub gross: i64,
    pub discount: i64,
    pub lot_total_cost: i64,
    pub received_qty_base: i64,
}

/// Free quantity spreads the invoice value over paid + free units, lowering unit cost
/// (review pack A2; accountant to confirm).
pub fn free_qty_lot(i: &FreeQtyIn) -> Result<FreeQtyOut, CoreError> {
    if i.paid_qty <= 0 || i.free_qty < 0 {
        return Err(CoreError::BadInput("bad quantities"));
    }
    let gross = i.paid_qty.checked_mul(i.rate).ok_or(CoreError::Overflow)?;
    let discount = crate::money::bps_of(gross, i.trade_discount_bps)?;
    Ok(FreeQtyOut {
        gross,
        discount,
        lot_total_cost: gross - discount,
        received_qty_base: i.paid_qty + i.free_qty,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lot(id: &str, rem: i64, cost: i64, recv: i64, exp: Option<i64>, seq: i64) -> Lot {
        Lot {
            id: id.into(),
            remaining_base: rem,
            total_cost: cost,
            received_qty_base: recv,
            expiry_day: exp,
            received_seq: seq,
        }
    }

    #[test]
    fn fefo_puts_earliest_expiry_first_and_no_expiry_last() {
        let lots = vec![
            lot("late", 5, 0, 5, Some(50), 1),
            lot("none", 5, 0, 5, None, 0),
            lot("soon", 5, 0, 5, Some(20), 2),
        ];
        let ids: Vec<String> = order_lots(&lots, Strategy::Fefo)
            .into_iter()
            .map(|l| l.id)
            .collect();
        assert_eq!(ids, vec!["soon", "late", "none"]);
        let ids: Vec<String> = order_lots(&lots, Strategy::Fifo)
            .into_iter()
            .map(|l| l.id)
            .collect();
        assert_eq!(ids, vec!["none", "late", "soon"]);
    }

    #[test]
    fn consumption_spans_lots_and_allows_shortfall() {
        let lots = vec![
            lot("A", 3, 50000, 10, None, 0),
            lot("B", 10, 90000, 10, None, 1),
        ];
        let c = consume(&lots, 7).unwrap();
        assert_eq!(c.cogs, 15000 + 36000);
        assert_eq!(c.shortfall_base, 0);
        let short = consume(&[lot("A", 2, 50000, 10, None, 0)], 5).unwrap();
        assert_eq!(short.shortfall_base, 3);
        assert!(short.picks.last().unwrap().short);
    }

    #[test]
    fn no_lots_costs_nothing_but_still_records_the_quantity() {
        let c = consume(&[], 3).unwrap();
        assert_eq!(c.cogs, 0);
        assert_eq!(c.shortfall_base, 3);
        assert_eq!(c.picks[0].lot, None);
    }

    #[test]
    fn free_quantity_lowers_unit_cost() {
        let o = free_qty_lot(&FreeQtyIn {
            paid_qty: 100,
            rate: 6000,
            free_qty: 10,
            trade_discount_bps: 500,
        })
        .unwrap();
        assert_eq!(o.lot_total_cost, 570000);
        assert_eq!(o.received_qty_base, 110);
        assert_eq!(
            lot_cogs(o.lot_total_cost, 3, o.received_qty_base).unwrap(),
            15545
        );
    }
}
