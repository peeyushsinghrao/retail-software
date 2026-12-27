//! The open bill. Held in memory for speed and mirrored to `cart_draft` so a crash or a power
//! cut does not lose what the cashier has already scanned.

use kosh_store::model::CartLine;
use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct Cart {
    pub lines: Vec<CartLine>,
    pub customer_id: Option<String>,
    pub interstate: bool,
}

impl Cart {
    pub fn clear(&mut self) {
        self.lines.clear();
        self.customer_id = None;
        self.interstate = false;
    }

    /// Scanning the same item again adds to the line already there, which is what a cashier
    /// expects when they pass three identical packets over the scanner.
    pub fn add(&mut self, product_id: &str, qty_base: i64, mergeable: bool) {
        if mergeable {
            if let Some(l) = self.lines.iter_mut().find(|l| l.product_id == product_id && l.price_override.is_none()) {
                l.qty_base += qty_base;
                return;
            }
        }
        self.lines.push(CartLine { product_id: product_id.into(), qty_base, discount: 0, price_override: None });
    }
}
