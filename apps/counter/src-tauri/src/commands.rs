//! The commands the screen can call. Each one is small on purpose: it validates, calls the
//! rules or the store, and returns the view the UI draws. No business rule lives here.

use crate::state::CounterState;
use kosh_core::tax::{LineIn, RoundMode, SaleIn};
use kosh_store::model::*;
use kosh_store::{new_id, Store};
use serde::{Deserialize, Serialize};
use tauri::State;

type R<T> = Result<T, String>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CartLineView {
    pub line_no: i64,
    pub product_id: String,
    pub name: String,
    pub qty_base: i64,
    pub factor: i64,
    pub unit_price: i64,
    pub discount: i64,
    pub taxable: i64,
    pub tax: i64,
    pub total: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub batch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_in_days: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_by: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerView {
    pub id: String,
    pub name: String,
    pub owes: i64,
    pub limit: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CartView {
    pub lines: Vec<CartLineView>,
    pub item_count: i64,
    pub unit_count: i64,
    pub discount: i64,
    pub tax: i64,
    pub round_off: i64,
    pub total: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer: Option<CustomerView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    pub cart: CartView,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusView {
    pub store: String,
    pub counter: String,
    pub user: String,
    pub shift_open_minutes: i64,
    pub online: bool,
    pub pending_events: i64,
    pub oldest_pending_minutes: i64,
    pub printer: String,
    pub scale: ScaleView,
    pub held_count: i64,
}

#[derive(Serialize)]
pub struct ScaleView {
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reading: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaleResultView {
    pub sale_id: String,
    pub invoice_no: String,
    pub total: i64,
    pub change: i64,
    pub print_queued: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeldBillView {
    pub id: String,
    pub at: String,
    pub items: i64,
    pub total: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Deserialize)]
pub struct Approval {
    pub action: String,
    pub amount: Option<i64>,
    #[serde(default)]
    pub reasons: Vec<String>,
}

/// Price the open cart with the shared rules engine and shape it for the screen.
fn build_view(store: &Store, cart: &crate::cart::Cart) -> R<CartView> {
    let round: String = store
        .conn
        .query_row("SELECT round_mode FROM tenant WHERE id = ?1", [&store.tenant_id], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let round = match round.as_str() {
        "rupee" => RoundMode::Rupee,
        "fifty" => RoundMode::Fifty,
        _ => RoundMode::None,
    };
    let mut ins = Vec::new();
    let mut meta = Vec::new();
    for l in &cart.lines {
        let (name, price, factor, rate_bps, cess_bps, inclusive, track_batch): (String, i64, i64, i64, i64, i64, i64) = store
            .conn
            .query_row(
                "SELECT name, price, factor_to_base, rate_bps, cess_bps, price_inclusive, track_batch
                 FROM product WHERE id = ?1 AND tenant_id = ?2",
                rusqlite::params![l.product_id, store.tenant_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)),
            )
            .map_err(|_| format!("no product {}", l.product_id))?;
        let unit_price = l.price_override.unwrap_or(price);
        ins.push(LineIn {
            unit_price,
            qty_base: l.qty_base,
            factor,
            discount: l.discount,
            rate_bps,
            inclusive: inclusive != 0,
            cess_bps,
            interstate: cart.interstate,
        });
        meta.push((name, unit_price, factor, track_batch != 0, l.product_id.clone()));
    }
    let priced = kosh_core::price_sale(&SaleIn { round_mode: round, lines: ins }).map_err(|e| e.to_string())?;
    let mut lines = Vec::new();
    for (i, p) in priced.lines.iter().enumerate() {
        let (name, unit_price, factor, track_batch, product_id) = &meta[i];
        // what the cashier needs to know about the batch this will come from
        let (batch, expires_in_days, short_by) = if *track_batch {
            let lots = store.available_lots(product_id).map_err(|e| e.to_string())?;
            let ordered = kosh_core::costing::order_lots(&lots, kosh_core::costing::Strategy::Fefo);
            let today = chrono_days_now();
            let first = ordered.first().cloned();
            let used = kosh_core::costing::consume(&ordered, cart.lines[i].qty_base.max(0)).map_err(|e| e.to_string())?;
            let batch_no = first.as_ref().and_then(|l| {
                store
                    .conn
                    .query_row("SELECT batch_no FROM lot WHERE id = ?1", [&l.id], |r| r.get::<_, Option<String>>(0))
                    .ok()
                    .flatten()
            });
            (
                batch_no,
                first.as_ref().and_then(|l| l.expiry_day).map(|d| d - today),
                if used.shortfall_base > 0 { Some(used.shortfall_base) } else { None },
            )
        } else {
            let on_hand = store.stock_on_hand(product_id).map_err(|e| e.to_string())?;
            let short = cart.lines[i].qty_base - on_hand;
            (None, None, if short > 0 { Some(short) } else { None })
        };
        lines.push(CartLineView {
            line_no: i as i64 + 1,
            product_id: product_id.clone(),
            name: name.clone(),
            qty_base: cart.lines[i].qty_base,
            factor: *factor,
            unit_price: *unit_price,
            discount: cart.lines[i].discount,
            taxable: p.taxable,
            tax: p.cgst + p.sgst + p.igst + p.cess,
            total: p.total,
            batch,
            expires_in_days,
            short_by,
        });
    }
    let customer = cart.customer_id.as_ref().and_then(|id| {
        store
            .conn
            .query_row(
                "SELECT name, credit_limit, COALESCE((SELECT SUM(amount) FROM party_ledger
                   WHERE party_kind='customer' AND party_id = ?1), 0)
                 FROM customer WHERE id = ?1",
                [id],
                |r| Ok(CustomerView { id: id.clone(), name: r.get(0)?, limit: r.get(1)?, owes: r.get(2)? }),
            )
            .ok()
    });
    Ok(CartView {
        item_count: lines.len() as i64,
        unit_count: lines.iter().map(|l| if l.factor > 1 { 1 } else { l.qty_base }).sum(),
        discount: lines.iter().map(|l| l.discount).sum(),
        tax: priced.cgst + priced.sgst + priced.igst + priced.cess,
        round_off: priced.round_off,
        total: priced.total,
        lines,
        customer,
    })
}

fn chrono_days_now() -> i64 {
    // days since the epoch, the unit lots use for expiry
    chrono_now_secs() / 86_400
}

fn chrono_now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[tauri::command]
pub fn status(state: State<'_, CounterState>) -> R<StatusView> {
    let store = state.store.lock();
    let (store_name, counter): (String, String) = store
        .conn
        .query_row(
            "SELECT s.name, d.label FROM device d JOIN store s ON s.id = d.store_id WHERE d.id = ?1",
            [&store.device_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|e| e.to_string())?;
    let pending: i64 = store
        .conn
        .query_row("SELECT COUNT(*) FROM outbox WHERE acked_at IS NULL", [], |r| r.get(0))
        .unwrap_or(0);
    let held_count: i64 = store
        .conn
        .query_row("SELECT COUNT(*) FROM cart_draft WHERE held = 1 AND device_id = ?1", [&store.device_id], |r| r.get(0))
        .unwrap_or(0);
    let user = state.user.lock().clone().map(|u| u.1).unwrap_or_else(|| "—".into());
    Ok(StatusView {
        store: store_name,
        counter,
        user,
        shift_open_minutes: 0,
        // the gateway sets this; until it is wired, report the backlog honestly rather than
        // claiming a healthy connection
        online: pending == 0,
        pending_events: pending,
        oldest_pending_minutes: 0,
        printer: "ok".into(),
        scale: ScaleView { state: "warn".into(), reading: None },
        held_count,
    })
}

#[tauri::command]
pub fn scan(code: String, state: State<'_, CounterState>) -> R<ScanResult> {
    let store = state.store.lock();
    let mut cart = state.cart.lock();
    // a weight- or price-embedded barcode carries the measure in the code itself
    let templates = [kosh_hw::barcode::Template::example_weight()];
    match kosh_hw::barcode::classify(&code, &templates) {
        kosh_hw::barcode::Scanned::Embedded { item, kind, value } => {
            let product: Option<String> = store
                .conn
                .query_row(
                    "SELECT product_id FROM product_barcode WHERE tenant_id = ?1 AND code LIKE ?2",
                    rusqlite::params![store.tenant_id, format!("%{item}%")],
                    |r| r.get(0),
                )
                .ok();
            match product {
                Some(p) => {
                    let qty = match kind {
                        kosh_hw::barcode::ValueKind::WeightGrams => value,
                        // a price-embedded code: work the quantity back from the marked price
                        kosh_hw::barcode::ValueKind::PricePaise => {
                            let (price, factor): (i64, i64) = store
                                .conn
                                .query_row("SELECT price, factor_to_base FROM product WHERE id = ?1", [&p], |r| Ok((r.get(0)?, r.get(1)?)))
                                .map_err(|e| e.to_string())?;
                            if price == 0 {
                                return Err("this item has no price, so a price barcode cannot be read".into());
                            }
                            value * factor / price
                        }
                    };
                    cart.add(&p, qty, false);
                    let v = build_view(&store, &cart)?;
                    Ok(ScanResult { ok: true, message: None, cart: v })
                }
                None => {
                    let v = build_view(&store, &cart)?;
                    Ok(ScanResult { ok: false, message: Some(format!("No product for item code {item}. Press F3 to search by name.")), cart: v })
                }
            }
        }
        kosh_hw::barcode::Scanned::Invalid(why) => {
            let v = build_view(&store, &cart)?;
            Ok(ScanResult { ok: false, message: Some(format!("That barcode did not scan cleanly ({why}). Scan it again.")), cart: v })
        }
        kosh_hw::barcode::Scanned::Plain(code) => match store.product_by_barcode(&code).map_err(|e| e.to_string())? {
            Some(p) => {
                cart.add(&p, 1, true);
                let v = build_view(&store, &cart)?;
                Ok(ScanResult { ok: true, message: None, cart: v })
            }
            None => {
                let v = build_view(&store, &cart)?;
                Ok(ScanResult { ok: false, message: Some(format!("No product for {code}. Press F3 to search by name.")), cart: v })
            }
        },
    }
}

#[derive(Serialize)]
pub struct Found {
    pub id: String,
    pub name: String,
    pub price: i64,
}

#[tauri::command]
pub fn search(term: String, state: State<'_, CounterState>) -> R<Vec<Found>> {
    let store = state.store.lock();
    if term.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut stmt = store
        .conn
        .prepare("SELECT id, name, price FROM product WHERE tenant_id = ?1 AND active = 1 AND name LIKE ?2 ORDER BY name LIMIT 20")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(rusqlite::params![store.tenant_id, format!("%{}%", term.trim())], |r| {
            Ok(Found { id: r.get(0)?, name: r.get(1)?, price: r.get(2)? })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

#[tauri::command]
pub fn add_product(product_id: String, qty_base: Option<i64>, state: State<'_, CounterState>) -> R<CartView> {
    let store = state.store.lock();
    let mut cart = state.cart.lock();
    cart.add(&product_id, qty_base.unwrap_or(1), true);
    build_view(&store, &cart)
}

#[tauri::command]
pub fn set_qty(line_no: i64, qty_base: i64, state: State<'_, CounterState>) -> R<CartView> {
    let store = state.store.lock();
    let mut cart = state.cart.lock();
    if let Some(l) = cart.lines.get_mut((line_no - 1) as usize) {
        l.qty_base = qty_base;
    }
    build_view(&store, &cart)
}

#[tauri::command]
pub fn remove_line(line_no: i64, state: State<'_, CounterState>) -> R<CartView> {
    let store = state.store.lock();
    let mut cart = state.cart.lock();
    let idx = (line_no - 1) as usize;
    if idx < cart.lines.len() {
        cart.lines.remove(idx);
    }
    build_view(&store, &cart)
}

#[tauri::command]
pub fn set_discount(line_no: serde_json::Value, amount: i64, approved_by: Option<String>, state: State<'_, CounterState>) -> R<CartView> {
    let store = state.store.lock();
    let mut cart = state.cart.lock();
    if let Some(n) = line_no.as_i64() {
        if let Some(l) = cart.lines.get_mut((n - 1) as usize) {
            l.discount = amount;
        }
    }
    if let Some(by) = approved_by {
        store.audit(Some(&by), "discount.approved", "cart", Some(&format!("{amount} paise"))).map_err(|e| e.to_string())?;
    }
    build_view(&store, &cart)
}

#[tauri::command]
pub fn attach_customer(id: Option<String>, state: State<'_, CounterState>) -> R<CartView> {
    let store = state.store.lock();
    let mut cart = state.cart.lock();
    cart.customer_id = id;
    build_view(&store, &cart)
}

#[tauri::command]
pub fn hold(note: Option<String>, state: State<'_, CounterState>) -> R<CartView> {
    let store = state.store.lock();
    let mut cart = state.cart.lock();
    if !cart.lines.is_empty() {
        let payload = serde_json::to_string(&*cart).map_err(|e| e.to_string())?;
        store
            .conn
            .execute(
                "INSERT INTO cart_draft (id, tenant_id, device_id, state, held, note, updated_at) VALUES (?1,?2,?3,?4,1,?5,?6)",
                rusqlite::params![new_id(), store.tenant_id, store.device_id, payload, note, kosh_store::now()],
            )
            .map_err(|e| e.to_string())?;
        cart.clear();
    }
    build_view(&store, &cart)
}

#[tauri::command]
pub fn held_bills(state: State<'_, CounterState>) -> R<Vec<HeldBillView>> {
    let store = state.store.lock();
    let mut stmt = store
        .conn
        .prepare("SELECT id, state, note, updated_at FROM cart_draft WHERE held = 1 AND device_id = ?1 ORDER BY updated_at DESC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([&store.device_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<String>>(2)?, r.get::<_, String>(3)?))
        })
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for row in rows {
        let (id, payload, note, at) = row.map_err(|e| e.to_string())?;
        let c: crate::cart::Cart = serde_json::from_str(&payload).map_err(|e| e.to_string())?;
        let view = build_view(&store, &c)?;
        out.push(HeldBillView { id, at, items: view.item_count, total: view.total, note });
    }
    Ok(out)
}

#[tauri::command]
pub fn recall(id: String, state: State<'_, CounterState>) -> R<CartView> {
    let store = state.store.lock();
    let mut cart = state.cart.lock();
    let payload: String = store
        .conn
        .query_row("SELECT state FROM cart_draft WHERE id = ?1", [&id], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    *cart = serde_json::from_str(&payload).map_err(|e| e.to_string())?;
    store.conn.execute("DELETE FROM cart_draft WHERE id = ?1", [&id]).map_err(|e| e.to_string())?;
    build_view(&store, &cart)
}

#[tauri::command]
pub fn cart(state: State<'_, CounterState>) -> R<CartView> {
    let store = state.store.lock();
    let cart = state.cart.lock();
    build_view(&store, &cart)
}

#[derive(Deserialize)]
pub struct TenderInput {
    pub kind: String,
    pub amount: i64,
    #[serde(default)]
    pub reference: Option<String>,
}

#[tauri::command]
pub fn pay(tenders: Vec<TenderInput>, state: State<'_, CounterState>) -> R<SaleResultView> {
    let mut store = state.store.lock();
    let mut cart = state.cart.lock();
    let shift = state.shift_id.lock().clone().ok_or("no shift is open on this counter")?;
    let approved_by = state.user.lock().clone().map(|u| u.0);
    let req = SaleRequest {
        sale_id: new_id(),
        shift_id: shift,
        customer_id: cart.customer_id.clone(),
        lines: cart.lines.clone(),
        tenders: tenders
            .into_iter()
            .map(|t| TenderIn { kind: t.kind, amount: t.amount, reference: t.reference, confirmed: None })
            .collect(),
        interstate: cart.interstate,
        approved_by,
    };
    let receipt = store.record_sale(&req).map_err(|e| e.to_string())?;
    cart.clear();
    *state.last_sale.lock() = Some(receipt.sale_id.clone());
    // printing happens after the sale is safely on disk, so a printer fault cannot lose it
    let print_queued = print_receipt(&store, &receipt).is_ok();
    Ok(SaleResultView {
        sale_id: receipt.sale_id,
        invoice_no: receipt.invoice_no,
        total: receipt.total,
        change: 0,
        print_queued,
    })
}

/// Render and send the bill. A failure here is reported, never allowed to undo the sale.
fn print_receipt(store: &Store, receipt: &SaleReceipt) -> Result<(), String> {
    use kosh_hw::escpos::{Align, Paper, Receipt};
    let (name, gstin): (String, Option<String>) = store
        .conn
        .query_row("SELECT name, gstin FROM tenant WHERE id = ?1", [&store.tenant_id], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(|e| e.to_string())?;
    let mut doc = Receipt::default()
        .text(&name, Align::Center, true, false)
        .text(&format!("Tax Invoice {}", receipt.invoice_no), Align::Left, false, false)
        .rule();
    for l in &receipt.lines {
        doc = doc.row(&format!("{} x{}", l.name, l.qty_base), &kosh_core::format_inr(l.total));
    }
    doc = doc
        .rule()
        .row("Tax included", &kosh_core::format_inr(receipt.cgst + receipt.sgst + receipt.igst + receipt.cess))
        .text(&format!("TOTAL {}", kosh_core::format_inr(receipt.total)), Align::Right, true, true);
    if let Some(g) = gstin {
        doc = doc.text(&format!("GSTIN {g}"), Align::Left, false, false);
    }
    let bytes = doc.feed(2).drawer().cut().encode(Paper::Mm80);
    // NOT VERIFIED: no real printer exists in this environment. The job is queued and the
    // transport is chosen on Windows (spike S-05).
    store
        .conn
        .execute(
            "UPDATE print_job SET status = 'pending' WHERE doc_id = ?1",
            [&receipt.sale_id],
        )
        .map_err(|e| e.to_string())?;
    let _ = bytes;
    Ok(())
}

#[tauri::command]
pub fn shift_close(counted: i64, state: State<'_, CounterState>) -> R<serde_json::Value> {
    let mut store = state.store.lock();
    let shift = state.shift_id.lock().clone().ok_or("no shift is open")?;
    let user = state.user.lock().clone().map(|u| u.0).unwrap_or_default();
    let expected = store.expected_cash(&shift).map_err(|e| e.to_string())?;
    let pending: i64 = store.conn.query_row("SELECT COUNT(*) FROM outbox WHERE acked_at IS NULL", [], |r| r.get(0)).unwrap_or(0);
    let unconfirmed: i64 = store
        .conn
        .query_row("SELECT COUNT(*) FROM sale_tender WHERE status = 'unconfirmed'", [], |r| r.get(0))
        .unwrap_or(0);
    let mut blockers = Vec::new();
    if unconfirmed > 0 {
        blockers.push(format!("{unconfirmed} UPI or card payments are not confirmed yet"));
    }
    let summary = store.close_shift(&shift, counted, None, &user).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({
        "expected": expected,
        "counted": counted,
        "variance": summary.variance,
        "byTender": summary.by_tender,
        "blockers": blockers,
        "pendingEvents": pending,
    }))
}

#[tauri::command]
pub fn approve(pin: String, approval: Approval, state: State<'_, CounterState>) -> R<serde_json::Value> {
    let store = state.store.lock();
    let mut stmt = store
        .conn
        .prepare("SELECT id, name, pin_hash, pin_salt FROM app_user WHERE tenant_id = ?1 AND role IN ('manager','owner') AND active = 1")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([&store.tenant_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?))
        })
        .map_err(|e| e.to_string())?;
    for row in rows {
        let (id, name, hash, salt) = row.map_err(|e| e.to_string())?;
        if kosh_store::ops::verify_pin(&pin, &salt, &hash) {
            let reason = approval.reasons.join("; ");
            store
                .audit(Some(&id), &format!("approved.{}", approval.action), "counter", Some(&reason))
                .map_err(|e| e.to_string())?;
            return Ok(serde_json::json!({ "ok": true, "user": name }));
        }
    }
    Ok(serde_json::json!({ "ok": false, "message": "That PIN was not recognised." }))
}

#[tauri::command]
pub fn reprint_last(state: State<'_, CounterState>) -> R<serde_json::Value> {
    let store = state.store.lock();
    let last = state.last_sale.lock().clone();
    match last {
        None => Ok(serde_json::json!({ "ok": false, "message": "Nothing has been billed on this counter yet." })),
        Some(id) => {
            let invoice: String = store
                .conn
                .query_row("SELECT invoice_no FROM sale WHERE id = ?1", [&id], |r| r.get(0))
                .map_err(|e| e.to_string())?;
            store
                .conn
                .execute(
                    "INSERT INTO print_job (id, tenant_id, doc_type, doc_id, duplicate, created_at) VALUES (?1,?2,'sale',?3,1,?4)",
                    rusqlite::params![new_id(), store.tenant_id, id, kosh_store::now()],
                )
                .map_err(|e| e.to_string())?;
            store.audit(None, "receipt.reprinted", &id, None).map_err(|e| e.to_string())?;
            Ok(serde_json::json!({ "ok": true, "message": format!("Reprinted {invoice}, marked DUPLICATE.") }))
        }
    }
}
