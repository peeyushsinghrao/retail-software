//! Shapes crossing the store boundary. These are the counter's vocabulary: a cart, a tender,
//! a receipt. They are deliberately plain so the same structures serialise into sync events.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NewTenant {
    pub id: String,
    pub name: String,
    pub gstin: Option<String>,
    pub state_code: Option<String>,
    #[serde(default = "default_regular")]
    pub tax_mode: String,
    #[serde(default = "default_rupee")]
    pub round_mode: String,
}

fn default_regular() -> String {
    "regular".into()
}
fn default_rupee() -> String {
    "rupee".into()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NewProduct {
    pub id: String,
    pub name: String,
    pub hsn: Option<String>,
    pub category: Option<String>,
    pub brand: Option<String>,
    pub base_unit: String,
    pub sell_unit: String,
    pub factor_to_base: i64,
    #[serde(default)]
    pub mrp: i64,
    pub price: i64,
    #[serde(default = "yes")]
    pub price_inclusive: bool,
    #[serde(default)]
    pub rate_bps: i64,
    #[serde(default)]
    pub cess_bps: i64,
    #[serde(default)]
    pub track_batch: bool,
    #[serde(default)]
    pub reorder_point_base: i64,
    #[serde(default)]
    pub barcodes: Vec<String>,
}

fn yes() -> bool {
    true
}

/// One line the cashier has added to the bill.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CartLine {
    pub product_id: String,
    /// Quantity in base units (grams for loose goods, pieces otherwise).
    pub qty_base: i64,
    /// Line discount in paise, a magnitude.
    #[serde(default)]
    pub discount: i64,
    /// Overrides the catalogue price when a manager approves one.
    #[serde(default)]
    pub price_override: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TenderIn {
    pub kind: String,
    pub amount: i64,
    #[serde(default)]
    pub reference: Option<String>,
    /// UPI and card start unconfirmed until the cashier marks the money received.
    #[serde(default)]
    pub confirmed: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SaleRequest {
    /// Assigned by the till when the cart opens, so a retry cannot create a second sale.
    pub sale_id: String,
    pub shift_id: String,
    pub customer_id: Option<String>,
    pub lines: Vec<CartLine>,
    pub tenders: Vec<TenderIn>,
    #[serde(default)]
    pub interstate: bool,
    #[serde(default)]
    pub approved_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SaleReceipt {
    pub sale_id: String,
    pub invoice_no: String,
    pub taxable: i64,
    pub cgst: i64,
    pub sgst: i64,
    pub igst: i64,
    pub cess: i64,
    pub round_off: i64,
    pub total: i64,
    pub cogs_total: i64,
    pub lines: Vec<ReceiptLine>,
    /// True when the sale was already recorded and this call was a duplicate.
    pub idempotent_replay: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ReceiptLine {
    pub line_no: i64,
    pub product_id: String,
    pub name: String,
    pub qty_base: i64,
    pub unit_price: i64,
    pub discount: i64,
    pub taxable: i64,
    pub tax: i64,
    pub total: i64,
    pub lot_id: Option<String>,
    pub cogs_paise: i64,
    /// Set when the shelf count could not cover the sale: the bill still stands.
    pub short_by_base: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReceiveLine {
    pub product_id: String,
    pub qty_base: i64,
    pub unit_cost: i64,
    #[serde(default)]
    pub free_qty_base: i64,
    #[serde(default)]
    pub batch_no: Option<String>,
    #[serde(default)]
    pub expiry_day: Option<i64>,
    #[serde(default)]
    pub mfg_day: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReceiveRequest {
    pub receipt_id: String,
    pub supplier_id: String,
    pub location_id: String,
    pub lines: Vec<ReceiveLine>,
    #[serde(default)]
    pub trade_discount_bps: i64,
    #[serde(default)]
    pub reference: Option<String>,
    /// The purchase order this delivery answers, if any.
    #[serde(default)]
    pub po_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReturnLineIn {
    pub sale_line_id: String,
    pub qty_base: i64,
    #[serde(default = "yes")]
    pub restock: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReturnRequest {
    pub return_id: String,
    pub original_sale_id: String,
    pub shift_id: String,
    pub reason: String,
    pub refund_kind: String,
    pub lines: Vec<ReturnLineIn>,
    #[serde(default)]
    pub approved_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ReturnReceipt {
    pub return_id: String,
    pub credit_note_no: String,
    pub total: i64,
    pub taxable: i64,
    pub tax: i64,
    pub cogs_reversed: i64,
    pub idempotent_replay: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ShiftSummary {
    pub shift_id: String,
    pub opening_float: i64,
    pub expected_cash: i64,
    pub counted_cash: i64,
    pub variance: i64,
    pub sales_total: i64,
    pub sales_count: i64,
    pub by_tender: Vec<(String, i64)>,
}

/// A stock write-off or correction. Grouped into one request so a caller cannot transpose
/// the reason and the note, or the product and the lot.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StockAdjustment {
    pub adj_id: String,
    pub product_id: String,
    #[serde(default)]
    pub lot_id: Option<String>,
    /// Signed: negative writes stock off, positive corrects it upwards.
    pub qty_base: i64,
    /// One of: damage, expiry, shrinkage, correction, count.
    pub reason: String,
    #[serde(default)]
    pub note: Option<String>,
    pub approved_by: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExpenseRequest {
    pub expense_id: String,
    pub business_date: String,
    pub category: String,
    pub amount: i64,
    /// cash, bank, upi or card
    pub paid_via: String,
    #[serde(default)]
    pub note: Option<String>,
    pub approved_by: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PoLine {
    pub product_id: String,
    pub qty_base: i64,
    pub unit_cost: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PurchaseOrderRequest {
    pub po_id: String,
    pub supplier_id: String,
    pub po_no: String,
    pub lines: Vec<PoLine>,
    pub created_by: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SupplierInvoiceRequest {
    pub invoice_id: String,
    pub supplier_id: String,
    pub invoice_no: String,
    pub invoice_date: String,
    /// What the supplier says the goods came to, before tax.
    pub goods_value: i64,
    #[serde(default)]
    pub input_cgst: i64,
    #[serde(default)]
    pub input_sgst: i64,
    #[serde(default)]
    pub input_igst: i64,
    #[serde(default)]
    pub po_id: Option<String>,
}
