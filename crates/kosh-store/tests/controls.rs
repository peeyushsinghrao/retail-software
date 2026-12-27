//! Control tests. Each names a way money could be misrecorded or a period quietly rewritten.

use kosh_store::model::*;
use kosh_store::{new_id, Store};

fn shop() -> (Store, String) {
    let s = Store::open_memory("T1", "D1").unwrap();
    s.create_tenant(&NewTenant {
        id: "T1".into(),
        name: "Sample Mart".into(),
        gstin: Some("08AAACT2727Q1ZW".into()),
        state_code: Some("08".into()),
        tax_mode: "regular".into(),
        round_mode: "none".into(),
    })
    .unwrap();
    s.create_store("S1", "Sample Mart").unwrap();
    s.create_location("L1", "S1", "Shop floor", "floor")
        .unwrap();
    s.register_device("D1", "S1", "Counter 1", "C1").unwrap();
    s.create_user("U1", "Ramesh", "cashier", "1234").unwrap();
    s.create_user("U2", "Owner", "owner", "999999").unwrap();
    s.create_user("U3", "Sunita", "accountant", "555555")
        .unwrap();
    s.seed_chart_of_accounts().unwrap();
    s.conn
        .execute("INSERT INTO supplier (id, tenant_id, name, created_at) VALUES ('SUP1','T1','Vendor One', datetime('now'))", [])
        .unwrap();
    for (id, name) in [("P_A", "Rice"), ("P_B", "Oil")] {
        s.upsert_product(&NewProduct {
            id: id.into(),
            name: name.into(),
            hsn: Some("1006".into()),
            category: None,
            brand: None,
            base_unit: "piece".into(),
            sell_unit: "piece".into(),
            factor_to_base: 1,
            mrp: 10000,
            price: 10000,
            price_inclusive: true,
            rate_bps: 500,
            cess_bps: 0,
            track_batch: false,
            reorder_point_base: 0,
            barcodes: vec![],
        })
        .unwrap();
    }
    (s, "T1".into())
}

fn expense(id: &str, date: &str, amount: i64, via: &str) -> ExpenseRequest {
    ExpenseRequest {
        expense_id: id.into(),
        business_date: date.into(),
        category: "Rent".into(),
        amount,
        paid_via: via.into(),
        note: None,
        approved_by: "U2".into(),
    }
}

fn account_net(s: &Store, code: &str) -> i64 {
    s.conn
        .query_row(
            "SELECT COALESCE(SUM(debit),0) - COALESCE(SUM(credit),0) FROM journal_line WHERE account = ?1",
            [code],
            |r| r.get(0),
        )
        .unwrap()
}

// ------------------------------------------------------------------ period locks

#[test]
fn a_locked_month_refuses_new_entries_and_nothing_is_half_written() {
    let (mut s, _) = shop();
    s.record_expense(&expense("E1", "2026-11-10", 100000, "cash"))
        .unwrap();
    s.lock_period("2026-11", "U3").unwrap();

    let before = account_net(&s, "operating_expense");
    let err = s
        .record_expense(&expense("E2", "2026-11-20", 50000, "cash"))
        .unwrap_err();
    assert!(
        err.to_string().contains("locked"),
        "the refusal must say why: {err}"
    );

    assert_eq!(
        account_net(&s, "operating_expense"),
        before,
        "a refused entry leaves the books untouched"
    );
    let n: i64 = s
        .conn
        .query_row("SELECT COUNT(*) FROM expense WHERE id = 'E2'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(
        n, 0,
        "and no expense row survives without its journal entry"
    );
}

#[test]
fn a_locked_month_does_not_stop_the_next_one() {
    let (mut s, _) = shop();
    s.lock_period("2026-11", "U3").unwrap();
    s.record_expense(&expense("E1", "2026-12-02", 30000, "cash"))
        .expect("December is open");
}

#[test]
fn a_single_day_can_be_locked_without_locking_the_month() {
    let (mut s, _) = shop();
    s.lock_period("2026-11-30", "U2").unwrap();
    assert!(s
        .record_expense(&expense("E1", "2026-11-30", 1000, "cash"))
        .is_err());
    s.record_expense(&expense("E2", "2026-11-29", 1000, "cash"))
        .expect("the day before is open");
}

#[test]
fn a_lock_cannot_be_reopened_or_deleted() {
    let (s, _) = shop();
    s.lock_period("2026-11", "U2").unwrap();
    let reopen = s.conn.execute(
        "UPDATE accounting_period SET status = 'open' WHERE period = '2026-11'",
        [],
    );
    assert!(
        reopen.is_err(),
        "reopening must be refused by the schema, not by good manners"
    );
    let del = s
        .conn
        .execute("DELETE FROM accounting_period WHERE period = '2026-11'", []);
    assert!(del.is_err(), "and so must deleting the record");
    let status: String = s
        .conn
        .query_row(
            "SELECT status FROM accounting_period WHERE period = '2026-11'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(status, "locked");
}

#[test]
fn a_cashier_cannot_lock_a_period() {
    let (s, _) = shop();
    let err = s.lock_period("2026-11", "U1").unwrap_err();
    assert!(err.to_string().contains("only an owner"), "{err}");
    let n: i64 = s
        .conn
        .query_row("SELECT COUNT(*) FROM accounting_period", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 0);
}

#[test]
fn a_malformed_period_is_refused() {
    let (s, _) = shop();
    for bad in ["2026", "2026-13x", "Nov 2026", "2026-1-1", ""] {
        assert!(
            s.lock_period(bad, "U2").is_err(),
            "'{bad}' should be refused"
        );
    }
}

// ------------------------------------------------------------------ expenses

#[test]
fn an_expense_posts_a_balanced_entry_and_reduces_profit() {
    let (mut s, _) = shop();
    s.record_expense(&expense("E1", "2026-12-05", 1200000, "bank"))
        .unwrap();
    assert_eq!(account_net(&s, "operating_expense"), 1200000);
    assert_eq!(account_net(&s, "bank"), -1200000, "paid from the bank");
    assert!(s.books_balance().unwrap());
    let pl = s.profit_and_loss("2026-12-01", "2026-12-31").unwrap();
    assert_eq!(pl.expenses, 1200000);
    assert_eq!(pl.net_profit, pl.gross_profit - 1200000);
}

#[test]
fn recording_the_same_expense_twice_counts_it_once() {
    let (mut s, _) = shop();
    for _ in 0..5 {
        s.record_expense(&expense("E1", "2026-12-05", 35000, "cash"))
            .unwrap();
    }
    assert_eq!(account_net(&s, "operating_expense"), 35000);
}

#[test]
fn nonsense_expenses_are_refused() {
    let (mut s, _) = shop();
    assert!(s
        .record_expense(&expense("E1", "2026-12-05", 0, "cash"))
        .is_err());
    assert!(s
        .record_expense(&expense("E2", "2026-12-05", -500, "cash"))
        .is_err());
    assert!(s
        .record_expense(&expense("E3", "2026-12-05", 500, "cheque"))
        .is_err());
    let mut blank = expense("E4", "2026-12-05", 500, "cash");
    blank.category = "  ".into();
    assert!(s.record_expense(&blank).is_err());
}

// ------------------------------------------------------------------ purchasing

fn order(s: &mut Store, qty_a: i64, qty_b: i64) -> String {
    let po = new_id();
    s.create_purchase_order(&PurchaseOrderRequest {
        po_id: po.clone(),
        supplier_id: "SUP1".into(),
        po_no: format!("PO-{}", &po[..6]),
        lines: vec![
            PoLine {
                product_id: "P_A".into(),
                qty_base: qty_a,
                unit_cost: 5000,
            },
            PoLine {
                product_id: "P_B".into(),
                qty_base: qty_b,
                unit_cost: 2000,
            },
        ],
        created_by: "U2".into(),
    })
    .unwrap();
    po
}

fn deliver(s: &mut Store, po: &str, qty_a: i64, qty_b: i64, cost_a: i64) {
    let mut lines = vec![];
    if qty_a > 0 {
        lines.push(ReceiveLine {
            product_id: "P_A".into(),
            qty_base: qty_a,
            unit_cost: cost_a,
            free_qty_base: 0,
            batch_no: None,
            expiry_day: None,
            mfg_day: None,
        });
    }
    if qty_b > 0 {
        lines.push(ReceiveLine {
            product_id: "P_B".into(),
            qty_base: qty_b,
            unit_cost: 2000,
            free_qty_base: 0,
            batch_no: None,
            expiry_day: None,
            mfg_day: None,
        });
    }
    s.receive_goods(&ReceiveRequest {
        receipt_id: new_id(),
        supplier_id: "SUP1".into(),
        location_id: "L1".into(),
        lines,
        trade_discount_bps: 0,
        reference: None,
        po_id: Some(po.into()),
    })
    .unwrap();
}

fn bill(
    s: &mut Store,
    po: &str,
    no: &str,
    goods: i64,
    cgst: i64,
    sgst: i64,
) -> kosh_store::Result<()> {
    s.record_supplier_invoice(&SupplierInvoiceRequest {
        invoice_id: new_id(),
        supplier_id: "SUP1".into(),
        invoice_no: no.into(),
        invoice_date: "2026-12-10".into(),
        goods_value: goods,
        input_cgst: cgst,
        input_sgst: sgst,
        input_igst: 0,
        po_id: Some(po.into()),
    })
}

#[test]
fn ordered_received_and_billed_in_agreement_matches() {
    let (mut s, _) = shop();
    let po = order(&mut s, 10, 20); // 10*5000 + 20*2000 = 90000
    deliver(&mut s, &po, 10, 20, 5000);
    bill(&mut s, &po, "INV-1", 90000, 2250, 2250).unwrap();
    let m = s.three_way_match(&po, 50).unwrap();
    assert_eq!(
        m.status,
        kosh_store::controls::MatchStatus::Matched,
        "{:?}",
        m.reasons
    );
    assert_eq!(
        (m.ordered_value, m.received_value, m.invoiced_value),
        (90000, 90000, 90000)
    );
}

#[test]
fn a_bill_for_more_than_arrived_is_a_mismatch() {
    let (mut s, _) = shop();
    let po = order(&mut s, 10, 20);
    deliver(&mut s, &po, 10, 20, 5000);
    bill(&mut s, &po, "INV-1", 99000, 0, 0).unwrap();
    let m = s.three_way_match(&po, 50).unwrap();
    assert_eq!(m.status, kosh_store::controls::MatchStatus::Mismatch);
    assert!(
        m.reasons
            .iter()
            .any(|r| r.contains("billed 99000") && r.contains("90000 was received")),
        "{:?}",
        m.reasons
    );
}

#[test]
fn a_short_delivery_billed_for_what_came_is_partial_not_wrong() {
    let (mut s, _) = shop();
    let po = order(&mut s, 10, 20);
    deliver(&mut s, &po, 6, 20, 5000); // 30000 + 40000 = 70000
    bill(&mut s, &po, "INV-1", 70000, 0, 0).unwrap();
    let m = s.three_way_match(&po, 50).unwrap();
    assert_eq!(
        m.status,
        kosh_store::controls::MatchStatus::Partial,
        "{:?}",
        m.reasons
    );
    let a = m.lines.iter().find(|l| l.product_id == "P_A").unwrap();
    assert_eq!(a.state, kosh_store::controls::LineState::Short);
}

#[test]
fn a_short_delivery_billed_in_full_is_caught() {
    let (mut s, _) = shop();
    let po = order(&mut s, 10, 20);
    deliver(&mut s, &po, 6, 20, 5000);
    bill(&mut s, &po, "INV-1", 90000, 0, 0).unwrap(); // billed for all 10, only 6 came
    let m = s.three_way_match(&po, 50).unwrap();
    assert_eq!(m.status, kosh_store::controls::MatchStatus::Mismatch);
}

#[test]
fn a_price_above_the_order_is_flagged() {
    let (mut s, _) = shop();
    let po = order(&mut s, 10, 20);
    deliver(&mut s, &po, 10, 20, 5500); // supplier delivered at 55.00, ordered at 50.00
    let m = s.three_way_match(&po, 50).unwrap();
    assert_eq!(m.status, kosh_store::controls::MatchStatus::Mismatch);
    assert!(
        m.reasons.iter().any(|r| r.contains("price differs")),
        "{:?}",
        m.reasons
    );
}

#[test]
fn tolerance_decides_what_counts_as_agreement() {
    let (mut s, _) = shop();
    let po = order(&mut s, 10, 20); // 90000
    deliver(&mut s, &po, 10, 20, 5000);
    bill(&mut s, &po, "INV-1", 90300, 0, 0).unwrap(); // 0.33% over
    assert_eq!(
        s.three_way_match(&po, 50).unwrap().status,
        kosh_store::controls::MatchStatus::Matched,
        "within half a percent"
    );
    assert_eq!(
        s.three_way_match(&po, 10).unwrap().status,
        kosh_store::controls::MatchStatus::Mismatch,
        "outside a tenth of a percent"
    );
}

#[test]
fn nothing_billed_yet_is_awaiting_invoice() {
    let (mut s, _) = shop();
    let po = order(&mut s, 10, 20);
    deliver(&mut s, &po, 10, 20, 5000);
    assert_eq!(
        s.three_way_match(&po, 50).unwrap().status,
        kosh_store::controls::MatchStatus::AwaitingInvoice
    );
}

#[test]
fn the_same_supplier_bill_cannot_be_recorded_twice() {
    let (mut s, _) = shop();
    let po = order(&mut s, 10, 20);
    bill(&mut s, &po, "INV-77", 90000, 2250, 2250).unwrap();
    let err = bill(&mut s, &po, "INV-77", 90000, 2250, 2250).unwrap_err();
    assert!(err.to_string().contains("pay it twice"), "{err}");
    assert_eq!(
        account_net(&s, "input_cgst"),
        2250,
        "input tax counted once"
    );
}

#[test]
fn input_tax_from_a_supplier_bill_reaches_the_books_and_they_still_balance() {
    let (mut s, _) = shop();
    let po = order(&mut s, 10, 20);
    deliver(&mut s, &po, 10, 20, 5000);
    bill(&mut s, &po, "INV-1", 90000, 2250, 2250).unwrap();
    assert_eq!(account_net(&s, "input_cgst"), 2250);
    assert_eq!(account_net(&s, "input_sgst"), 2250);
    assert_eq!(
        account_net(&s, "inventory"),
        90000,
        "goods booked once, at receipt, not again at billing"
    );
    assert_eq!(
        -account_net(&s, "supplier_payable"),
        94500,
        "owed: goods plus tax"
    );
    assert!(s.books_balance().unwrap());
}

#[test]
fn a_matched_order_with_a_goods_only_difference_does_not_change_inventory() {
    // the match reports a price difference; it must not post one
    let (mut s, _) = shop();
    let po = order(&mut s, 10, 20);
    deliver(&mut s, &po, 10, 20, 5000);
    bill(&mut s, &po, "INV-1", 99000, 0, 0).unwrap();
    let before = account_net(&s, "inventory");
    let _ = s.three_way_match(&po, 50).unwrap();
    assert_eq!(
        account_net(&s, "inventory"),
        before,
        "reporting a variance must not move the books"
    );
}

#[test]
fn an_item_that_was_never_ordered_is_reported() {
    let (mut s, _) = shop();
    let po = new_id();
    s.create_purchase_order(&PurchaseOrderRequest {
        po_id: po.clone(),
        supplier_id: "SUP1".into(),
        po_no: "PO-ONLY-A".into(),
        lines: vec![PoLine {
            product_id: "P_A".into(),
            qty_base: 10,
            unit_cost: 5000,
        }],
        created_by: "U2".into(),
    })
    .unwrap();
    deliver(&mut s, &po, 10, 5, 5000); // P_B was never ordered
    let m = s.three_way_match(&po, 50).unwrap();
    assert_eq!(m.status, kosh_store::controls::MatchStatus::Mismatch);
    assert!(
        m.reasons.iter().any(|r| r.contains("not on the order")),
        "{:?}",
        m.reasons
    );
}

#[test]
fn every_match_carries_its_caveats() {
    let (mut s, _) = shop();
    let po = order(&mut s, 1, 1);
    let m = s.three_way_match(&po, 50).unwrap();
    assert!(m.caveats.iter().any(|c| c.contains("Free goods")));
    assert!(m.caveats.iter().any(|c| c.contains("accountant")));
}

// ------------------------------------------------------------------ PINs

#[test]
fn pins_are_hashed_with_argon2id_and_only_the_right_one_verifies() {
    let (hash, salt) = kosh_store::ops::hash_pin("123456");
    assert!(
        hash.starts_with("$argon2id$"),
        "stored form must be an argon2id PHC string: {hash}"
    );
    assert!(!hash.contains("123456"), "the PIN itself is never stored");
    assert!(kosh_store::ops::verify_pin("123456", &salt, &hash));
    assert!(!kosh_store::ops::verify_pin("123457", &salt, &hash));
    assert!(!kosh_store::ops::verify_pin("", &salt, &hash));
    assert!(
        !kosh_store::ops::verify_pin("123456", &salt, "not a hash"),
        "a corrupt hash fails closed"
    );
    let (hash2, _) = kosh_store::ops::hash_pin("123456");
    assert_ne!(hash, hash2, "the same PIN must hash differently each time");
}
