//! Invoice numbering (TRD 3.4, D-04). Each counter owns a series so offline devices never
//! collide. CA question C6 (whether parallel per-counter series satisfy "consecutive") is open.

use crate::money::CoreError;
use serde::{Deserialize, Serialize};

pub const MAX_LEN: usize = 16;

#[derive(Debug, Deserialize)]
pub struct SeriesIn {
    pub prefix: String,
    pub fy: String,
    pub next_seq: u64,
    pub count: u32,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct SeriesOut {
    pub numbers: Vec<String>,
    pub next_seq: u64,
    pub max_len: usize,
}

/// Format one number: `<prefix>-<fy>-<seq padded to 6>`, e.g. `C1-2627-000123`.
pub fn format(prefix: &str, fy: &str, seq: u64) -> Result<String, CoreError> {
    if prefix.is_empty() || !prefix.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(CoreError::BadInput("prefix must be alphanumeric"));
    }
    if !fy.chars().all(|c| c.is_ascii_digit()) {
        return Err(CoreError::BadInput("financial year must be digits"));
    }
    let n = format!("{prefix}-{fy}-{seq:06}");
    if n.len() > MAX_LEN {
        return Err(CoreError::BadInput("invoice number exceeds 16 characters"));
    }
    Ok(n)
}

pub fn allocate(i: &SeriesIn) -> Result<SeriesOut, CoreError> {
    let mut numbers = Vec::new();
    let mut seq = i.next_seq;
    for _ in 0..i.count {
        numbers.push(format(&i.prefix, &i.fy, seq)?);
        seq += 1;
    }
    let max_len = numbers.iter().map(|x| x.len()).max().unwrap_or(0);
    Ok(SeriesOut {
        numbers,
        next_seq: seq,
        max_len,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_fit_the_legal_limit() {
        let o = allocate(&SeriesIn {
            prefix: "C1".into(),
            fy: "2627".into(),
            next_seq: 1,
            count: 3,
        })
        .unwrap();
        assert_eq!(o.numbers[0], "C1-2627-000001");
        assert!(o.max_len <= MAX_LEN);
    }

    #[test]
    fn rejects_anything_too_long_or_malformed() {
        assert!(format("COUNTER-ONE", "2627", 1).is_err());
        assert!(format("C1", "26-27", 1).is_err());
        assert!(format("C1", "2627", 9_999_999_999).is_err());
    }
}
