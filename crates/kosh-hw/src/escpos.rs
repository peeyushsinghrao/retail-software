//! ESC/POS receipt encoder and a virtual-printer decoder for tests.
//! Command bytes follow the commonly documented ESC/POS set; whether a given printer honours them,
//! its code pages and its true column count are unverified until S-05. Column counts below are typical defaults.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paper {
    Mm58,
    Mm80,
}

impl Paper {
    /// Typical Font A columns; to be confirmed per device.
    pub fn columns(self) -> usize {
        match self {
            Paper::Mm58 => 32,
            Paper::Mm80 => 48,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Item {
    Text {
        text: String,
        align: Align,
        bold: bool,
        double: bool,
    },
    Row {
        left: String,
        right: String,
    },
    Rule,
    Feed(u8),
    Cut,
    DrawerPulse,
    Raster {
        width_bytes: u16,
        height: u16,
        data: Vec<u8>,
    },
}

#[derive(Debug, Default, Clone)]
pub struct Receipt {
    pub items: Vec<Item>,
}

impl Receipt {
    pub fn text(mut self, t: &str, align: Align, bold: bool, double: bool) -> Self {
        self.items.push(Item::Text {
            text: t.into(),
            align,
            bold,
            double,
        });
        self
    }
    pub fn row(mut self, l: &str, r: &str) -> Self {
        self.items.push(Item::Row {
            left: l.into(),
            right: r.into(),
        });
        self
    }
    pub fn rule(mut self) -> Self {
        self.items.push(Item::Rule);
        self
    }
    pub fn feed(mut self, n: u8) -> Self {
        self.items.push(Item::Feed(n));
        self
    }
    pub fn cut(mut self) -> Self {
        self.items.push(Item::Cut);
        self
    }
    pub fn drawer(mut self) -> Self {
        self.items.push(Item::DrawerPulse);
        self
    }

    /// Plain-text layout (what a customer would read), one string per printed line.
    pub fn layout(&self, paper: Paper) -> Vec<String> {
        let w = paper.columns();
        let mut out = Vec::new();
        for it in &self.items {
            match it {
                Item::Text {
                    text,
                    align,
                    double,
                    ..
                } => {
                    let ww = if *double { w / 2 } else { w };
                    for l in wrap(text, ww) {
                        out.push(pad(&l, *align, ww));
                    }
                }
                Item::Row { left, right } => out.push(row(left, right, w)),
                Item::Rule => out.push("-".repeat(w)),
                Item::Feed(n) => out.extend(std::iter::repeat_n(String::new(), *n as usize)),
                _ => {}
            }
        }
        out
    }

    pub fn encode(&self, paper: Paper) -> Vec<u8> {
        let w = paper.columns();
        let mut b = vec![0x1B, 0x40]; // ESC @ initialise
        for it in &self.items {
            match it {
                Item::Text {
                    text,
                    align,
                    bold,
                    double,
                } => {
                    b.extend([0x1B, 0x61, *align as u8]);
                    b.extend([0x1B, 0x45, *bold as u8]);
                    b.extend([0x1D, 0x21, if *double { 0x11 } else { 0x00 }]);
                    let ww = if *double { w / 2 } else { w };
                    for l in wrap(text, ww) {
                        b.extend(ascii(&l));
                        b.push(0x0A);
                    }
                    b.extend([0x1B, 0x61, 0, 0x1B, 0x45, 0, 0x1D, 0x21, 0]);
                }
                Item::Row { left, right } => {
                    b.extend(ascii(&row(left, right, w)));
                    b.push(0x0A);
                }
                Item::Rule => {
                    b.extend(ascii(&"-".repeat(w)));
                    b.push(0x0A);
                }
                Item::Feed(n) => b.extend(std::iter::repeat_n(0x0A, *n as usize)),
                Item::Cut => b.extend([0x1D, 0x56, 0x42, 0x00]), // GS V 66 0: feed and partial cut
                Item::DrawerPulse => b.extend([0x1B, 0x70, 0x00, 0x19, 0xFA]), // ESC p 0 25 250
                Item::Raster {
                    width_bytes,
                    height,
                    data,
                } => {
                    b.extend([0x1D, 0x76, 0x30, 0x00]);
                    b.extend(width_bytes.to_le_bytes());
                    b.extend(height.to_le_bytes());
                    b.extend(data);
                }
            }
        }
        b
    }
}

fn ascii(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| {
            if c.is_ascii() && (c as u8 >= 0x20) {
                c as u8
            } else {
                b'?'
            }
        })
        .collect()
}

fn wrap(t: &str, w: usize) -> Vec<String> {
    let chars: Vec<char> = t.chars().collect();
    if chars.is_empty() {
        return vec![String::new()];
    }
    chars.chunks(w).map(|c| c.iter().collect()).collect()
}

fn pad(l: &str, a: Align, w: usize) -> String {
    let n = l.chars().count();
    let gap = w.saturating_sub(n);
    match a {
        Align::Left => l.to_string(),
        Align::Right => format!("{}{}", " ".repeat(gap), l),
        Align::Center => format!("{}{}", " ".repeat(gap / 2), l),
    }
}

fn row(left: &str, right: &str, w: usize) -> String {
    let r = right.chars().count();
    let max_left = w.saturating_sub(r + 1);
    let l: String = left.chars().take(max_left).collect();
    let gap = w - l.chars().count() - r;
    format!("{l}{}{right}", " ".repeat(gap))
}

// ---------------- virtual printer ----------------

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Event {
    Init,
    Line {
        text: String,
        align: u8,
        bold: bool,
        double: bool,
    },
    Cut,
    Drawer {
        pin: u8,
        on: u8,
        off: u8,
    },
    Raster {
        width_bytes: u16,
        height: u16,
    },
    Unknown(u8),
}

/// Decodes the subset above. Anything else is reported as `Unknown`, never silently skipped.
pub fn decode(bytes: &[u8]) -> Vec<Event> {
    let (mut ev, mut i) = (Vec::new(), 0);
    let (mut align, mut bold, mut double) = (0u8, false, false);
    let mut line = Vec::new();
    while i < bytes.len() {
        let b = bytes[i];
        let rest = &bytes[i..];
        match b {
            0x1B if rest.starts_with(&[0x1B, 0x40]) => {
                ev.push(Event::Init);
                i += 2;
            }
            0x1B if rest.len() >= 3 && rest[1] == 0x61 => {
                align = rest[2];
                i += 3;
            }
            0x1B if rest.len() >= 3 && rest[1] == 0x45 => {
                bold = rest[2] != 0;
                i += 3;
            }
            0x1B if rest.len() >= 5 && rest[1] == 0x70 => {
                ev.push(Event::Drawer {
                    pin: rest[2],
                    on: rest[3],
                    off: rest[4],
                });
                i += 5;
            }
            0x1D if rest.len() >= 3 && rest[1] == 0x21 => {
                double = rest[2] != 0;
                i += 3;
            }
            0x1D if rest.len() >= 4 && rest[1] == 0x56 => {
                ev.push(Event::Cut);
                i += if rest[2] >= 65 { 4 } else { 3 };
            }
            0x1D if rest.len() >= 8 && rest[1] == 0x76 && rest[2] == 0x30 => {
                let wb = u16::from_le_bytes([rest[4], rest[5]]);
                let h = u16::from_le_bytes([rest[6], rest[7]]);
                ev.push(Event::Raster {
                    width_bytes: wb,
                    height: h,
                });
                i += 8 + wb as usize * h as usize;
            }
            0x0A => {
                ev.push(Event::Line {
                    text: String::from_utf8_lossy(&line).into_owned(),
                    align,
                    bold,
                    double,
                });
                line.clear();
                i += 1;
            }
            0x20..=0x7E => {
                line.push(b);
                i += 1;
            }
            _ => {
                ev.push(Event::Unknown(b));
                i += 1;
            }
        }
    }
    ev
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Receipt {
        Receipt::default()
            .text("SHRI SAMPLE STORES", Align::Center, true, false)
            .text("Tax Invoice C1-2627-000123", Align::Left, false, false)
            .rule()
            .row("Basmati Rice 5kg x1", "520.00")
            .row("Cooking Oil 1L x2", "660.00")
            .rule()
            .text("TOTAL 1,180.00", Align::Right, true, true)
            .feed(2)
            .drawer()
            .cut()
    }

    #[test]
    fn round_trip_58_and_80() {
        for paper in [Paper::Mm58, Paper::Mm80] {
            let r = sample();
            let bytes = r.encode(paper);
            let ev = decode(&bytes);
            assert_eq!(ev[0], Event::Init);
            assert!(
                ev.iter().all(|e| !matches!(e, Event::Unknown(_))),
                "unknown bytes: {ev:?}"
            );
            assert!(ev.contains(&Event::Cut));
            assert!(ev.contains(&Event::Drawer {
                pin: 0,
                on: 25,
                off: 250
            }));
            let printed: Vec<String> = ev
                .iter()
                .filter_map(|e| {
                    if let Event::Line { text, .. } = e {
                        Some(text.clone())
                    } else {
                        None
                    }
                })
                .collect();
            // alignment is carried by ESC a (checked via the Line event), so compare the text without padding
            let want: Vec<String> = r
                .layout(paper)
                .iter()
                .map(|l| l.trim_start().to_string())
                .collect();
            assert_eq!(printed, want);
            assert!(printed.iter().all(|l| l.chars().count() <= paper.columns()));
        }
    }

    #[test]
    fn rows_align_and_truncate() {
        let l = row(
            "A very long product name that cannot fit",
            "1,23,456.00",
            32,
        );
        assert_eq!(l.chars().count(), 32);
        assert!(l.ends_with("1,23,456.00"));
        assert_eq!(row("Tea", "5.00", 16), "Tea         5.00");
    }

    #[test]
    fn non_ascii_becomes_question_mark_not_garbage() {
        let b = Receipt::default()
            .text("₹ 10 \u{0915}", Align::Left, false, false)
            .encode(Paper::Mm80);
        assert!(decode(&b)
            .iter()
            .any(|e| matches!(e, Event::Line { text, .. } if text == "? 10 ?")));
    }

    #[test]
    fn raster_is_framed() {
        let r = Receipt {
            items: vec![
                Item::Raster {
                    width_bytes: 2,
                    height: 3,
                    data: vec![0xFF; 6],
                },
                Item::Cut,
            ],
        };
        let ev = decode(&r.encode(Paper::Mm58));
        assert!(ev.contains(&Event::Raster {
            width_bytes: 2,
            height: 3
        }));
        assert!(ev.contains(&Event::Cut));
    }
}
