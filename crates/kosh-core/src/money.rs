//! Integer money and quantity primitives (TRD D-11, 3.1). No floating point anywhere.

/// Errors every rule function can return. No panics on bad input.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum CoreError {
    BadInput(&'static str),
    Unbalanced { debit: i64, credit: i64 },
    Overflow,
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CoreError::BadInput(m) => write!(f, "bad input: {m}"),
            CoreError::Unbalanced { debit, credit } => {
                write!(f, "unbalanced journal: debit {debit} credit {credit}")
            }
            CoreError::Overflow => write!(f, "arithmetic overflow"),
        }
    }
}

impl std::error::Error for CoreError {}

/// Divide `n / d` (d > 0) rounding half away from zero, so a return mirrors its sale exactly.
pub fn div_round(n: i128, d: i128) -> Result<i128, CoreError> {
    if d <= 0 {
        return Err(CoreError::BadInput("divisor must be positive"));
    }
    let a = n.unsigned_abs();
    let d = d as u128;
    let q = (a + d / 2) / d;
    let q = q as i128;
    Ok(if n < 0 { -q } else { q })
}

pub fn to_i64(v: i128) -> Result<i64, CoreError> {
    i64::try_from(v).map_err(|_| CoreError::Overflow)
}

/// Multiply then divide, rounding half away from zero, in 128-bit space.
pub fn mul_div(a: i64, b: i64, d: i64) -> Result<i64, CoreError> {
    to_i64(div_round(a as i128 * b as i128, d as i128)?)
}

/// Apply a basis-point rate to an amount (10000 bps = 100%).
pub fn bps_of(amount: i64, bps: i64) -> Result<i64, CoreError> {
    if bps < 0 {
        return Err(CoreError::BadInput("negative rate"));
    }
    mul_div(amount, bps, 10_000)
}

/// Split a tax amount into (cgst, sgst); the odd paisa goes to CGST (TRD 3.2, CA question C3).
pub fn split_half(tax: i64) -> (i64, i64) {
    let sgst = tax / 2; // truncates toward zero
    (tax - sgst, sgst)
}

/// Indian digit grouping: `12345678` paise -> `"1,23,456.78"`.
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
        let mut i = head.len();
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
    fn split_gives_odd_paisa_to_cgst() {
        assert_eq!(split_half(7), (4, 3));
        assert_eq!(split_half(8), (4, 4));
        assert_eq!(split_half(-7), (-4, -3));
    }

    #[test]
    fn no_overflow_panic_on_extremes() {
        assert_eq!(mul_div(i64::MAX, 2, 1), Err(CoreError::Overflow));
        assert!(mul_div(i64::MAX, 1, 2).is_ok());
    }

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
