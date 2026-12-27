//! Scale stream parser. The two profiles are GENERIC examples, not any real model's protocol (U-04 unknown).
//! Weights are parsed from text into integer grams without floating point.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    pub grams: i64,
    pub stable: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum Profile {
    /// Lines like `ST,GS,  1.250 kg` (status token ST = stable, US = unstable).
    StatusLine,
    /// Lines like ` 1.250` in kilograms; stable after `n` identical consecutive readings.
    PlainKg { stable_after: u8 },
}

pub struct ScaleParser {
    profile: Profile,
    buf: Vec<u8>,
    last: Option<i64>,
    run: u8,
}

const MAX_LINE: usize = 64;

impl ScaleParser {
    pub fn new(profile: Profile) -> Self {
        ScaleParser {
            profile,
            buf: Vec::new(),
            last: None,
            run: 0,
        }
    }

    /// Feed any chunk of bytes (may split lines anywhere, may contain noise).
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Reading> {
        let mut out = Vec::new();
        for &b in bytes {
            if b == b'\n' {
                let line = String::from_utf8_lossy(&self.buf).trim().to_string();
                self.buf.clear();
                if let Some(r) = self.parse_line(&line) {
                    out.push(r);
                }
            } else if self.buf.len() < MAX_LINE {
                self.buf.push(b);
            } else {
                self.buf.clear(); // runaway garbage: drop and resync at the next newline
            }
        }
        out
    }

    fn parse_line(&mut self, line: &str) -> Option<Reading> {
        match self.profile {
            Profile::StatusLine => {
                let p: Vec<&str> = line.split(',').map(str::trim).collect();
                if p.len() != 3 || !matches!(p[0], "ST" | "US") {
                    return None;
                }
                let (num, unit) = split_unit(p[2])?;
                Some(Reading {
                    grams: to_grams(num, unit)?,
                    stable: p[0] == "ST",
                })
            }
            Profile::PlainKg { stable_after } => {
                let g = to_grams(line, "kg")?;
                self.run = if self.last == Some(g) {
                    self.run.saturating_add(1)
                } else {
                    1
                };
                self.last = Some(g);
                Some(Reading {
                    grams: g,
                    stable: self.run >= stable_after,
                })
            }
        }
    }
}

fn split_unit(s: &str) -> Option<(&str, &str)> {
    let s = s.trim();
    let idx = s.find(|c: char| c.is_ascii_alphabetic())?;
    Some((s[..idx].trim(), s[idx..].trim()))
}

/// "1.250" kg -> 1250 g; "850" g -> 850; rejects extra precision rather than rounding.
fn to_grams(num: &str, unit: &str) -> Option<i64> {
    let (neg, s) = match num.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, num),
    };
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    if int.is_empty()
        || !int.bytes().all(|b| b.is_ascii_digit())
        || !frac.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let scale = match unit.to_ascii_lowercase().as_str() {
        "kg" => 3,
        "g" => 0,
        _ => return None,
    };
    if frac.len() > scale {
        return None;
    }
    let digits = format!("{int}{frac:0<scale$}");
    let v: i64 = digits.parse().ok()?;
    Some(if neg { -v } else { v })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grams_without_floats() {
        assert_eq!(to_grams("1.250", "kg"), Some(1250));
        assert_eq!(to_grams("0.005", "kg"), Some(5));
        assert_eq!(to_grams("12", "kg"), Some(12000));
        assert_eq!(to_grams("850", "g"), Some(850));
        assert_eq!(to_grams("-0.020", "kg"), Some(-20));
        assert_eq!(to_grams("1.2504", "kg"), None);
        assert_eq!(to_grams("abc", "kg"), None);
        assert_eq!(to_grams("1.0", "lb"), None);
    }

    #[test]
    fn status_line_survives_any_chunking_and_noise() {
        let stream =
            b"garbage\xff\xfe\nST,GS,  1.250 kg\r\nUS,GS,  1.300 kg\r\nxx\nST,NT,   850 g\r\n";
        let want = vec![
            Reading {
                grams: 1250,
                stable: true,
            },
            Reading {
                grams: 1300,
                stable: false,
            },
            Reading {
                grams: 850,
                stable: true,
            },
        ];
        // every possible split point into two chunks, plus one-byte chunks
        for cut in 0..=stream.len() {
            let mut p = ScaleParser::new(Profile::StatusLine);
            let mut got = p.feed(&stream[..cut]);
            got.extend(p.feed(&stream[cut..]));
            assert_eq!(got, want, "split at {cut}");
        }
        let mut p = ScaleParser::new(Profile::StatusLine);
        let got: Vec<Reading> = stream.iter().flat_map(|b| p.feed(&[*b])).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn plain_kg_stability_needs_repeats() {
        let mut p = ScaleParser::new(Profile::PlainKg { stable_after: 3 });
        let r = p.feed(b" 1.000\n 1.020\n 1.020\n 1.020\n 1.030\n");
        let flags: Vec<bool> = r.iter().map(|x| x.stable).collect();
        assert_eq!(flags, vec![false, false, false, true, false]);
    }

    #[test]
    fn runaway_line_is_dropped_and_parser_resyncs() {
        let mut p = ScaleParser::new(Profile::StatusLine);
        let mut s = vec![b'X'; 500];
        s.extend(b"\nST,GS,  2.000 kg\n");
        assert_eq!(
            p.feed(&s),
            vec![Reading {
                grams: 2000,
                stable: true
            }]
        );
    }
}
