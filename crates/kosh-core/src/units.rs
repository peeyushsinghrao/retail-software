//! Unit conversion (TRD 3.1). Stock is held in integer base units; a selling unit converts by
//! an exact integer factor, so 1 bag = 25,000 g and 1.250 kg = 1,250 g with no rounding.

use crate::money::CoreError;

/// Convert a selling-unit quantity, given as the exact fraction `num/den`, to base units.
/// Returns `BadInput` when the result is not a whole number of base units.
pub fn to_base(qty_num: i64, qty_den: i64, factor_to_base: i64) -> Result<i64, CoreError> {
    if qty_den == 0 {
        return Err(CoreError::BadInput("zero denominator"));
    }
    if factor_to_base <= 0 {
        return Err(CoreError::BadInput("factor must be positive"));
    }
    let n = qty_num as i128 * factor_to_base as i128;
    let d = qty_den as i128;
    if n % d != 0 {
        return Err(CoreError::BadInput(
            "quantity is not a whole number of base units",
        ));
    }
    crate::money::to_i64(n / d)
}

/// Convert base units back to a selling unit, exact only.
pub fn from_base(qty_base: i64, factor_to_base: i64) -> Result<i64, CoreError> {
    if factor_to_base <= 0 {
        return Err(CoreError::BadInput("factor must be positive"));
    }
    if qty_base % factor_to_base != 0 {
        return Err(CoreError::BadInput("not a whole selling unit"));
    }
    Ok(qty_base / factor_to_base)
}

/// Render base units for display, e.g. 1250 g with factor 1000 -> "1.250".
pub fn display_qty(qty_base: i64, factor_to_base: i64, decimals: usize) -> String {
    if factor_to_base <= 1 {
        return qty_base.to_string();
    }
    let neg = qty_base < 0;
    let a = qty_base.unsigned_abs() as i128;
    let f = factor_to_base as i128;
    let whole = a / f;
    let frac = a % f;
    let mut s = format!("{}{}", if neg { "-" } else { "" }, whole);
    if decimals > 0 {
        let scaled = frac * 10i128.pow(decimals as u32) / f;
        s.push('.');
        s.push_str(&format!("{:0width$}", scaled, width = decimals));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_conversions() {
        assert_eq!(to_base(1, 1, 25_000).unwrap(), 25_000);
        assert_eq!(to_base(1, 2, 1000).unwrap(), 500);
        assert_eq!(to_base(5, 4, 1000).unwrap(), 1250);
        assert_eq!(to_base(12, 1, 1).unwrap(), 12);
    }

    #[test]
    fn rejects_inexact() {
        assert!(to_base(1, 3, 1000).is_err());
        assert!(to_base(1, 7, 1000).is_err());
        assert!(to_base(1, 0, 1000).is_err());
        assert!(from_base(1250, 1000).is_err());
    }

    #[test]
    fn display() {
        assert_eq!(display_qty(1250, 1000, 3), "1.250");
        assert_eq!(display_qty(-1250, 1000, 3), "-1.250");
        assert_eq!(display_qty(7, 1, 0), "7");
        assert_eq!(display_qty(25_000, 25_000, 2), "1.00");
    }
}
