//! EAN-13 check digit and configurable weight/price-embedded barcode templates (U-05 formats are unknown,
//! so the layout is data, not code).

/// EAN-13 check digit for the first 12 digits.
pub fn ean13_check_digit(first12: &str) -> Option<u8> {
    if first12.len() != 12 || !first12.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let sum: u32 = first12
        .bytes()
        .enumerate()
        .map(|(i, b)| (b - b'0') as u32 * if i % 2 == 0 { 1 } else { 3 })
        .sum();
    Some(((10 - sum % 10) % 10) as u8)
}

pub fn ean13_valid(code: &str) -> bool {
    code.len() == 13
        && ean13_check_digit(&code[..12]).map(|d| d == code.as_bytes()[12] - b'0') == Some(true)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    WeightGrams,
    PricePaise,
}

/// Positions are zero-based digit indexes into a 13-digit code.
#[derive(Debug, Clone)]
pub struct Template {
    pub prefix: String,
    pub item: (usize, usize),
    pub value: (usize, usize),
    pub kind: ValueKind,
    pub check_digit: bool,
}

impl Template {
    /// EXAMPLE ONLY: "20" + 5-digit item + 5-digit weight in grams + check digit.
    pub fn example_weight() -> Self {
        Template {
            prefix: "20".into(),
            item: (2, 5),
            value: (7, 5),
            kind: ValueKind::WeightGrams,
            check_digit: true,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Scanned {
    /// A normal product barcode.
    Plain(String),
    /// Item code plus embedded weight (grams) or price (paise).
    Embedded {
        item: String,
        kind: ValueKind,
        value: i64,
    },
    /// Looked like an embedded code but failed validation.
    Invalid(&'static str),
}

pub fn classify(code: &str, templates: &[Template]) -> Scanned {
    for t in templates {
        if code.len() == 13
            && code.starts_with(&t.prefix)
            && code.bytes().all(|b| b.is_ascii_digit())
        {
            if t.check_digit && !ean13_valid(code) {
                return Scanned::Invalid("bad check digit");
            }
            let item = code[t.item.0..t.item.0 + t.item.1].to_string();
            let value: i64 = code[t.value.0..t.value.0 + t.value.1].parse().unwrap();
            return Scanned::Embedded {
                item,
                kind: t.kind,
                value,
            };
        }
    }
    Scanned::Plain(code.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_ean13() {
        assert!(ean13_valid("4006381333931")); // widely published EAN-13 example
        assert!(!ean13_valid("4006381333932"));
        assert_eq!(ean13_check_digit("400638133393"), Some(1));
        assert_eq!(ean13_check_digit("12"), None);
    }

    fn make(prefix_item: &str, value: &str) -> String {
        let first12 = format!("{prefix_item}{value}");
        format!("{first12}{}", ean13_check_digit(&first12).unwrap())
    }

    #[test]
    fn weight_barcode() {
        let t = [Template::example_weight()];
        let code = make("2012345", "01250");
        assert_eq!(
            classify(&code, &t),
            Scanned::Embedded {
                item: "12345".into(),
                kind: ValueKind::WeightGrams,
                value: 1250
            }
        );
        let mut bad = code.clone();
        bad.replace_range(12..13, if code.ends_with('0') { "1" } else { "0" });
        assert_eq!(classify(&bad, &t), Scanned::Invalid("bad check digit"));
        assert_eq!(
            classify("4006381333931", &t),
            Scanned::Plain("4006381333931".into())
        );
        assert_eq!(classify("12345", &t), Scanned::Plain("12345".into()));
    }

    #[test]
    fn price_barcode() {
        let t = [Template {
            prefix: "21".into(),
            item: (2, 5),
            value: (7, 5),
            kind: ValueKind::PricePaise,
            check_digit: true,
        }];
        let code = make("2100042", "04550");
        assert_eq!(
            classify(&code, &t),
            Scanned::Embedded {
                item: "00042".into(),
                kind: ValueKind::PricePaise,
                value: 4550
            }
        );
    }
}
