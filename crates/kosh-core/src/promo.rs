//! Promotions and discounts (PRD POS-016). Independently implemented; the stacking approach
//! (ordered application on the running amount, per-line caps, exclusions, largest-line
//! remainder) follows the behaviour described in OfferKit's MIT core -- no code was copied.

use crate::money::{bps_of, mul_div, CoreError};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CartLine {
    pub sku: String,
    pub unit_price: i64,
    pub qty: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Promo {
    Percent {
        id: String,
        bps: i64,
        #[serde(default)]
        cap: Option<i64>,
        #[serde(default)]
        exclude: Vec<String>,
        #[serde(default)]
        min_amount: Option<i64>,
    },
    Amount {
        id: String,
        amount: i64,
        #[serde(default)]
        exclude: Vec<String>,
        #[serde(default)]
        min_amount: Option<i64>,
    },
    Bogo {
        id: String,
        sku: String,
        buy: i64,
        get: i64,
        #[serde(default)]
        exclude: Vec<String>,
        #[serde(default)]
        min_amount: Option<i64>,
    },
}

impl Promo {
    fn id(&self) -> &str {
        match self {
            Promo::Percent { id, .. } | Promo::Amount { id, .. } | Promo::Bogo { id, .. } => id,
        }
    }
    fn exclude(&self) -> &[String] {
        match self {
            Promo::Percent { exclude, .. }
            | Promo::Amount { exclude, .. }
            | Promo::Bogo { exclude, .. } => exclude,
        }
    }
    fn min_amount(&self) -> Option<i64> {
        match self {
            Promo::Percent { min_amount, .. }
            | Promo::Amount { min_amount, .. }
            | Promo::Bogo { min_amount, .. } => *min_amount,
        }
    }
}

#[derive(Debug, Serialize, PartialEq, Eq, Clone)]
pub struct LineDiscount {
    pub sku: String,
    pub discount: i64,
}

#[derive(Debug, Serialize, PartialEq, Eq, Clone)]
pub struct Applied {
    pub id: String,
    pub amount: i64,
}

#[derive(Debug, Serialize, PartialEq, Eq, Clone)]
pub struct Skipped {
    pub id: String,
    pub reason: String,
}

#[derive(Debug, Serialize, PartialEq, Eq, Clone)]
pub struct PromoOut {
    pub lines: Vec<LineDiscount>,
    pub applied: Vec<Applied>,
    pub skipped: Vec<Skipped>,
    pub total_discount: i64,
}

#[derive(Debug, Deserialize)]
pub struct PromoIn {
    pub lines: Vec<CartLine>,
    pub promos: Vec<Promo>,
}

/// Apply promotions in the order given. Each one sees the amount left after the previous one,
/// so stacking never discounts more than the line is worth.
pub fn apply(input: &PromoIn) -> Result<PromoOut, CoreError> {
    let mut disc: Vec<i64> = vec![0; input.lines.len()];
    let mut applied = Vec::new();
    let mut skipped = Vec::new();
    let base_of = |i: usize, d: &[i64]| -> Result<i64, CoreError> {
        let l = &input.lines[i];
        Ok(l.unit_price.checked_mul(l.qty).ok_or(CoreError::Overflow)? - d[i])
    };
    for promo in &input.promos {
        let eligible: Vec<usize> = (0..input.lines.len())
            .filter(|i| !promo.exclude().contains(&input.lines[*i].sku))
            .collect();
        if eligible.is_empty() {
            skipped.push(Skipped {
                id: promo.id().into(),
                reason: "no_eligible_lines".into(),
            });
            continue;
        }
        if let Some(min) = promo.min_amount() {
            let mut base = 0i64;
            for &i in &eligible {
                base += base_of(i, &disc)?;
            }
            if base < min {
                skipped.push(Skipped {
                    id: promo.id().into(),
                    reason: "min_amount".into(),
                });
                continue;
            }
        }
        let amount = match promo {
            Promo::Percent { bps, cap, .. } => {
                let mut used = 0i64;
                for &i in &eligible {
                    let base = base_of(i, &disc)?;
                    let mut d = bps_of(base, *bps)?;
                    if let Some(c) = cap {
                        let left = (c - used).max(0);
                        d = d.min(left);
                    }
                    disc[i] += d;
                    used += d;
                }
                used
            }
            Promo::Amount { amount, .. } => {
                let mut base_total = 0i64;
                for &i in &eligible {
                    base_total += base_of(i, &disc)?;
                }
                let give = (*amount).min(base_total);
                // largest line absorbs the rounding remainder
                let mut order = eligible.clone();
                order.sort_by_key(|&i| -(input.lines[i].unit_price * input.lines[i].qty - disc[i]));
                let mut given = 0i64;
                for &i in order.iter().skip(1) {
                    let base = base_of(i, &disc)?;
                    let d = if base_total == 0 {
                        0
                    } else {
                        mul_div(give, base, base_total)?
                    };
                    disc[i] += d;
                    given += d;
                }
                if let Some(&first) = order.first() {
                    disc[first] += give - given;
                }
                give
            }
            Promo::Bogo { sku, buy, get, .. } => {
                if *buy <= 0 || *get <= 0 {
                    skipped.push(Skipped {
                        id: promo.id().into(),
                        reason: "bad_bogo".into(),
                    });
                    continue;
                }
                let group = buy + get;
                let mut used = 0i64;
                for &i in &eligible {
                    let l = &input.lines[i];
                    if &l.sku != sku {
                        continue;
                    }
                    let free = (l.qty / group) * get;
                    let d = free.checked_mul(l.unit_price).ok_or(CoreError::Overflow)?;
                    disc[i] += d;
                    used += d;
                }
                used
            }
        };
        applied.push(Applied {
            id: promo.id().into(),
            amount,
        });
    }
    // a line can never be discounted below zero
    for (i, l) in input.lines.iter().enumerate() {
        let base = l.unit_price.checked_mul(l.qty).ok_or(CoreError::Overflow)?;
        if disc[i] > base {
            disc[i] = base;
        }
    }
    Ok(PromoOut {
        lines: input
            .lines
            .iter()
            .zip(&disc)
            .map(|(l, d)| LineDiscount {
                sku: l.sku.clone(),
                discount: *d,
            })
            .collect(),
        applied,
        skipped,
        total_discount: disc.iter().sum(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cart() -> Vec<CartLine> {
        vec![
            CartLine {
                sku: "RICE".into(),
                unit_price: 52000,
                qty: 2,
            },
            CartLine {
                sku: "OIL".into(),
                unit_price: 14800,
                qty: 3,
            },
        ]
    }

    #[test]
    fn percent_with_cap_stops_at_the_cap() {
        let out = apply(&PromoIn {
            lines: cart(),
            promos: vec![Promo::Percent {
                id: "P".into(),
                bps: 1000,
                cap: Some(5000),
                exclude: vec![],
                min_amount: None,
            }],
        })
        .unwrap();
        assert_eq!(out.total_discount, 5000);
    }

    #[test]
    fn stacking_never_exceeds_the_cart() {
        let out = apply(&PromoIn {
            lines: cart(),
            promos: vec![Promo::Amount {
                id: "A".into(),
                amount: 9_999_900, // far more than the cart is worth
                exclude: vec![],
                min_amount: None,
            }],
        })
        .unwrap();
        let cart_total: i64 = cart().iter().map(|l| l.unit_price * l.qty).sum();
        assert_eq!(out.total_discount, cart_total);
    }

    #[test]
    fn bogo_counts_whole_groups_only() {
        let lines = vec![CartLine {
            sku: "SALT".into(),
            unit_price: 2800,
            qty: 5,
        }];
        let out = apply(&PromoIn {
            lines,
            promos: vec![Promo::Bogo {
                id: "B".into(),
                sku: "SALT".into(),
                buy: 2,
                get: 1,
                exclude: vec![],
                min_amount: None,
            }],
        })
        .unwrap();
        assert_eq!(out.total_discount, 2800); // 5 units -> one group of 3 -> 1 free
    }

    #[test]
    fn excluded_sku_is_untouched() {
        let out = apply(&PromoIn {
            lines: cart(),
            promos: vec![Promo::Percent {
                id: "P".into(),
                bps: 2000,
                cap: None,
                exclude: vec!["RICE".into()],
                min_amount: None,
            }],
        })
        .unwrap();
        assert_eq!(out.lines[0].discount, 0);
        assert!(out.lines[1].discount > 0);
    }
}
