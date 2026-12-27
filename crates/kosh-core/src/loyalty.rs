//! Loyalty point ledger (PRD LOY-001..003). Independently implemented; the ledger shape
//! (idempotency key, reversal link, expiring lots, balance after each event) follows
//! LoyaltyOS's MIT Prisma schema -- no code was copied.

use serde::{Deserialize, Serialize};

use crate::money::{bps_of, CoreError};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct PointLot {
    pub id: String,
    pub points: i64,
    /// Days since epoch; `None` never expires.
    #[serde(default)]
    pub expires_day: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Event {
    Earn {
        id: String,
        amount: i64,
        #[serde(default)]
        expires_day: Option<i64>,
    },
    Redeem {
        id: String,
        points: i64,
        #[serde(default)]
        offline: bool,
    },
    Reverse {
        id: String,
        of: String,
    },
}

#[derive(Debug, Deserialize)]
pub struct LoyaltyIn {
    pub today: i64,
    pub earn_bps: i64,
    #[serde(default)]
    pub offline_cap: Option<i64>,
    #[serde(default)]
    pub lots: Vec<PointLot>,
    pub events: Vec<Event>,
}

#[derive(Debug, Serialize, PartialEq, Eq, Clone)]
pub struct EventOut {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejected: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
    pub balance_after: i64,
}

#[derive(Debug, Serialize, PartialEq, Eq, Clone)]
pub struct LoyaltyOut {
    pub expired: i64,
    pub opening_balance: i64,
    pub events: Vec<EventOut>,
    pub closing_balance: i64,
}

/// Replay a customer's loyalty events. Expired lots are dropped before anything is spent;
/// redemptions take the earliest-expiring points first so value is not lost silently.
pub fn replay(input: &LoyaltyIn) -> Result<LoyaltyOut, CoreError> {
    if input.earn_bps < 0 {
        return Err(CoreError::BadInput("negative earn rate"));
    }
    let mut live: Vec<PointLot> = input
        .lots
        .iter()
        .filter(|l| l.expires_day.map(|d| d >= input.today).unwrap_or(true))
        .cloned()
        .collect();
    let expired: i64 = input
        .lots
        .iter()
        .filter(|l| l.expires_day.map(|d| d < input.today).unwrap_or(false))
        .map(|l| l.points)
        .sum();
    let mut balance: i64 = live.iter().map(|l| l.points).sum();
    let opening = balance;
    let mut events = Vec::new();
    for ev in &input.events {
        match ev {
            Event::Earn {
                id,
                amount,
                expires_day,
            } => {
                let pts = bps_of(*amount, input.earn_bps)?;
                live.push(PointLot {
                    id: id.clone(),
                    points: pts,
                    expires_day: *expires_day,
                });
                balance += pts;
                events.push(EventOut {
                    id: id.clone(),
                    kind: "earn".into(),
                    points: Some(pts),
                    rejected: None,
                    of: None,
                    balance_after: balance,
                });
            }
            Event::Redeem {
                id,
                points,
                offline,
            } => {
                if *offline {
                    if let Some(cap) = input.offline_cap {
                        if *points > cap {
                            events.push(EventOut {
                                id: id.clone(),
                                kind: "redeem".into(),
                                points: None,
                                rejected: Some("offline_cap".into()),
                                of: None,
                                balance_after: balance,
                            });
                            continue;
                        }
                    }
                }
                if *points > balance {
                    events.push(EventOut {
                        id: id.clone(),
                        kind: "redeem".into(),
                        points: None,
                        rejected: Some("insufficient".into()),
                        of: None,
                        balance_after: balance,
                    });
                    continue;
                }
                live.sort_by_key(|l| (l.expires_day.is_none(), l.expires_day.unwrap_or(i64::MAX)));
                let mut need = *points;
                for l in live.iter_mut() {
                    if need <= 0 {
                        break;
                    }
                    let take = need.min(l.points);
                    l.points -= take;
                    need -= take;
                }
                balance -= *points;
                events.push(EventOut {
                    id: id.clone(),
                    kind: "redeem".into(),
                    points: Some(*points),
                    rejected: None,
                    of: None,
                    balance_after: balance,
                });
            }
            Event::Reverse { id, of } => {
                let src = events
                    .iter()
                    .find(|e| &e.id == of && e.rejected.is_none())
                    .cloned();
                match src {
                    None => events.push(EventOut {
                        id: id.clone(),
                        kind: "reverse".into(),
                        points: None,
                        rejected: Some("no_source".into()),
                        of: Some(of.clone()),
                        balance_after: balance,
                    }),
                    Some(s) => {
                        let p = s.points.unwrap_or(0);
                        let delta = if s.kind == "earn" { -p } else { p };
                        balance += delta;
                        live.push(PointLot {
                            id: id.clone(),
                            points: delta,
                            expires_day: None,
                        });
                        events.push(EventOut {
                            id: id.clone(),
                            kind: "reverse".into(),
                            points: Some(delta),
                            rejected: None,
                            of: Some(of.clone()),
                            balance_after: balance,
                        });
                    }
                }
            }
        }
    }
    Ok(LoyaltyOut {
        expired,
        opening_balance: opening,
        events,
        closing_balance: balance,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expired_points_cannot_be_spent() {
        let i = LoyaltyIn {
            today: 100,
            earn_bps: 100,
            offline_cap: None,
            lots: vec![PointLot {
                id: "old".into(),
                points: 900,
                expires_day: Some(99),
            }],
            events: vec![Event::Redeem {
                id: "r".into(),
                points: 100,
                offline: false,
            }],
        };
        let o = replay(&i).unwrap();
        assert_eq!(o.expired, 900);
        assert_eq!(o.events[0].rejected.as_deref(), Some("insufficient"));
    }

    #[test]
    fn offline_cap_blocks_large_redemptions_only_offline() {
        let lots = vec![PointLot {
            id: "a".into(),
            points: 90000,
            expires_day: None,
        }];
        let blocked = replay(&LoyaltyIn {
            today: 1,
            earn_bps: 100,
            offline_cap: Some(20000),
            lots: lots.clone(),
            events: vec![Event::Redeem {
                id: "r".into(),
                points: 50000,
                offline: true,
            }],
        })
        .unwrap();
        assert_eq!(blocked.events[0].rejected.as_deref(), Some("offline_cap"));
        let allowed = replay(&LoyaltyIn {
            today: 1,
            earn_bps: 100,
            offline_cap: Some(20000),
            lots,
            events: vec![Event::Redeem {
                id: "r".into(),
                points: 50000,
                offline: false,
            }],
        })
        .unwrap();
        assert_eq!(allowed.closing_balance, 40000);
    }

    #[test]
    fn a_return_claws_back_the_points_it_earned() {
        let o = replay(&LoyaltyIn {
            today: 1,
            earn_bps: 100,
            offline_cap: None,
            lots: vec![],
            events: vec![
                Event::Earn {
                    id: "e".into(),
                    amount: 50000,
                    expires_day: None,
                },
                Event::Reverse {
                    id: "x".into(),
                    of: "e".into(),
                },
            ],
        })
        .unwrap();
        assert_eq!(o.closing_balance, 0);
    }
}
