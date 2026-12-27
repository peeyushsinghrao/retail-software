//! Report tests. Each one names a way the shop or its accountant could be misled.
//!
//! The strongest of these is the reconciliation test: the GST return and the books are
//! produced by different queries over the same documents, so if either drifts they disagree.

use kosh_store::model::*;
use kosh_store::{new_id, Store};

/// A shop with a few products and an open shift, ready to sell.
fn shop() -> (Store, String) {
    let mut s = Store::open_memory("T1", "D1").expect("the store should open");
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
    s.conn
        .execute(
            "INSERT INTO supplier (id, tenant_id, name, created_at) VALUES ('SUP1','T1','Vendor One', datetime('now'))",
            [],
        )
        .unwrap();
    s.create_user("U1", "Ramesh", "cashier", "1234").unwrap();
    s.seed_chart_of_accounts().unwrap();

    // 5% rice, 18% biscuits, 0% salt: three bands, so the return has something to group
    for (id, name, price, rate, hsn) in [
        ("P_RICE", "Basmati Rice 5 kg", 52000, 500, "1006"),
        ("P_BISC", "Biscuits 800 g", 8000, 1800, "1905"),
        ("P_SALT", "Iodised Salt 1 kg", 2800, 0, "2501"),
    ] {
        s.upsert_product(&NewProduct {
            id: id.into(),
            name: name.into(),
            hsn: Some(hsn.into()),
            category: None,
            brand: None,
            base_unit: "piece".into(),
            sell_unit: "piece".into(),
            factor_to_base: 1,
            mrp: price,
            price,
            price_inclusive: true,
            rate_bps: rate,
            cess_bps: 0,
            track_batch: false,
            reorder_point_base: 0,
            barcodes: vec![],
        })
        .unwrap();
        // stock to sell, so COGS is real rather than zero
        s.receive_goods(&ReceiveRequest {
            receipt_id: new_id(),
            supplier_id: "SUP1".into(),
            location_id: "L1".into(),
            lines: vec![ReceiveLine {
                product_id: id.into(),
                qty_base: 100,
                unit_cost: price / 2,
                free_qty_base: 0,
                batch_no: None,
                expiry_day: None,
                mfg_day: None,
            }],
            trade_discount_bps: 0,
            reference: None,
            po_id: None,
        })
        .unwrap();
    }

    let shift = new_id();
    s.open_shift(&shift, "U1", 100000).unwrap();
    (s, shift)
}

/// The id of a sale's first line, which a return has to name.
fn first_line_id(s: &Store, sale_id: &str) -> String {
    s.conn
        .query_row(
            "SELECT id FROM sale_line WHERE sale_id = ?1 ORDER BY line_no",
            [sale_id],
            |r| r.get(0),
        )
        .expect("the sale should have a line")
}

fn sell(s: &mut Store, shift: &str, product: &str, qty: i64) -> SaleReceipt {
    // The tender has to equal the bill, and only the rules engine knows the bill, so ask
    // the store what the cart comes to before paying for it.
    let lines = vec![CartLine {
        product_id: product.into(),
        qty_base: qty,
        discount: 0,
        price_override: None,
    }];
    let total = s.quote(&lines, false).expect("the cart should price").total;

    s.record_sale(&SaleRequest {
        sale_id: new_id(),
        shift_id: shift.into(),
        customer_id: None,
        lines,
        tenders: vec![TenderIn {
            kind: "cash".into(),
            amount: total,
            reference: None,
            confirmed: None,
        }],
        interstate: false,
        approved_by: None,
    })
    .expect("the sale should record")
}

#[test]
fn the_gst_return_groups_sales_by_rate_and_counts_nil_rated_separately() {
    let (mut s, shift) = shop();
    sell(&mut s, &shift, "P_RICE", 2); // 5%
    sell(&mut s, &shift, "P_BISC", 1); // 18%
    sell(&mut s, &shift, "P_SALT", 3); // 0%
    let today = kosh_store::ops::today_date();

    let g = s.gstr1(&today, &today).unwrap();
    let rates: Vec<i64> = g.b2c.iter().map(|r| r.rate_bps).collect();
    assert_eq!(
        rates,
        vec![500, 1800],
        "only the taxable bands appear as rate rows"
    );
    assert!(
        g.nil_rated_taxable > 0,
        "and nil-rated sales are reported, not dropped"
    );

    // the return must say plainly that it is not certified
    assert!(g.notice.contains("Not reviewed by a qualified accountant"));
    assert!(g.notice.contains("not filed"));
}

#[test]
fn cgst_and_sgst_are_equal_halves_on_a_local_sale() {
    let (mut s, shift) = shop();
    sell(&mut s, &shift, "P_RICE", 3);
    let today = kosh_store::ops::today_date();
    let g = s.gstr1(&today, &today).unwrap();
    let row = g
        .b2c
        .iter()
        .find(|r| r.rate_bps == 500)
        .expect("the 5% band should be present");
    assert_eq!(row.igst, 0, "a sale inside the state carries no IGST");
    // the two halves may differ by at most one paisa, and the odd paisa goes to CGST
    assert!(
        (row.cgst - row.sgst).abs() <= 1,
        "CGST {} and SGST {} should be halves",
        row.cgst,
        row.sgst
    );
    assert!(row.cgst >= row.sgst, "the odd paisa goes to CGST");
}

#[test]
fn the_gst_return_and_the_books_agree() {
    // The return and the trial balance come from different queries over the same documents.
    // If either drifts, this fails.
    let (mut s, shift) = shop();
    sell(&mut s, &shift, "P_RICE", 4);
    sell(&mut s, &shift, "P_BISC", 7);
    sell(&mut s, &shift, "P_SALT", 2);
    let today = kosh_store::ops::today_date();

    let g3b = s.gstr3b(&today, &today).unwrap();
    let tb = s.trial_balance_as_at(&today).unwrap();
    let credit_on = |code: &str| {
        tb.iter()
            .filter(|r| r.account == code)
            .map(|r| r.credit - r.debit)
            .sum::<i64>()
    };

    assert_eq!(
        g3b.cgst,
        credit_on("output_cgst"),
        "CGST in the return must equal CGST in the books"
    );
    assert_eq!(
        g3b.sgst,
        credit_on("output_sgst"),
        "SGST in the return must equal SGST in the books"
    );
    assert_eq!(
        g3b.igst,
        credit_on("output_igst"),
        "IGST in the return must equal IGST in the books"
    );

    // Sales net of tax must match the income accounts. Returns are posted to their own
    // account, so the two are netted the same way the return nets credit notes.
    let posted_sales = credit_on("sales") + credit_on("sales_returns");
    assert_eq!(
        g3b.taxable + g3b.nil_rated_exempt,
        posted_sales,
        "taxable value in the return must equal what was posted to sales"
    );
}

#[test]
fn a_return_reduces_the_tax_owed_for_the_period() {
    let (mut s, shift) = shop();
    let sale = sell(&mut s, &shift, "P_BISC", 10);
    let today = kosh_store::ops::today_date();
    let before = s.gstr3b(&today, &today).unwrap();

    let line_id = first_line_id(&s, &sale.sale_id);
    s.record_return(&ReturnRequest {
        return_id: new_id(),
        original_sale_id: sale.sale_id.clone(),
        shift_id: shift.clone(),
        reason: "damaged".into(),
        refund_kind: "cash".into(),
        lines: vec![ReturnLineIn {
            sale_line_id: line_id,
            qty_base: 4,
            restock: true,
        }],
        approved_by: Some("U1".into()),
    })
    .expect("the return should record");

    let after = s.gstr3b(&today, &today).unwrap();
    assert!(
        after.cgst < before.cgst,
        "a credit note must reduce the CGST owed: {} then {}",
        before.cgst,
        after.cgst
    );
    assert!(
        after.taxable < before.taxable,
        "and reduce the taxable value"
    );
    assert!(after.cgst > 0, "but not wipe out the rest of the period");

    let g1 = s.gstr1(&today, &today).unwrap();
    assert_eq!(
        g1.credit_notes.len(),
        1,
        "the credit note is reported on its own"
    );
    assert!(
        !g1.credit_notes[0].against_invoice.is_empty(),
        "against the bill it reverses"
    );
}

#[test]
fn a_cancelled_sale_is_left_out_of_the_return() {
    let (mut s, shift) = shop();
    let keep = sell(&mut s, &shift, "P_RICE", 1);
    let scrap = sell(&mut s, &shift, "P_RICE", 1);
    let today = kosh_store::ops::today_date();
    let before = s.gstr3b(&today, &today).unwrap();

    s.cancel_sale(&scrap.sale_id, "rung up twice", "U1")
        .expect("the sale should cancel");

    let after = s.gstr3b(&today, &today).unwrap();
    assert_eq!(
        after.taxable,
        before.taxable / 2,
        "a cancelled bill must not be declared"
    );
    assert!(after.taxable > 0, "and the sale that stands is still there");
    let _ = keep;
}

#[test]
fn a_product_without_an_hsn_is_shown_rather_than_guessed() {
    let (mut s, shift) = shop();
    s.upsert_product(&NewProduct {
        id: "P_NOHSN".into(),
        name: "Unclassified item".into(),
        hsn: None,
        category: None,
        brand: None,
        base_unit: "piece".into(),
        sell_unit: "piece".into(),
        factor_to_base: 1,
        mrp: 5000,
        price: 5000,
        price_inclusive: true,
        rate_bps: 500,
        cess_bps: 0,
        track_batch: false,
        reorder_point_base: 0,
        barcodes: vec![],
    })
    .unwrap();
    s.receive_goods(&ReceiveRequest {
        receipt_id: new_id(),
        supplier_id: "SUP1".into(),
        location_id: "L1".into(),
        lines: vec![ReceiveLine {
            product_id: "P_NOHSN".into(),
            qty_base: 10,
            unit_cost: 2000,
            free_qty_base: 0,
            batch_no: None,
            expiry_day: None,
            mfg_day: None,
        }],
        trade_discount_bps: 0,
        reference: None,
        po_id: None,
    })
    .unwrap();
    sell(&mut s, &shift, "P_NOHSN", 1);
    let today = kosh_store::ops::today_date();

    let g = s.gstr1(&today, &today).unwrap();
    let row = g.hsn.iter().find(|r| r.hsn == "(not set)");
    assert!(
        row.is_some(),
        "a missing HSN must be visible in the summary, never invented"
    );
}

#[test]
fn the_profit_figure_is_sales_net_of_tax_less_cost() {
    let (mut s, shift) = shop();
    sell(&mut s, &shift, "P_RICE", 10);
    let today = kosh_store::ops::today_date();

    let pl = s.profit_and_loss(&today, &today).unwrap();
    assert_eq!(pl.gross_profit, pl.net_sales - pl.cost_of_goods_sold);
    assert!(pl.cost_of_goods_sold > 0, "cost must be real, not zero");
    assert!(
        pl.net_sales > pl.cost_of_goods_sold,
        "the shop sells above cost in this fixture"
    );
    // gross profit must never be reported as the headline takings
    let g3b = s.gstr3b(&today, &today).unwrap();
    assert!(
        pl.gross_profit < g3b.taxable + g3b.cgst + g3b.sgst,
        "profit is smaller than turnover"
    );
}

#[test]
fn the_books_balance_after_every_kind_of_document() {
    let (mut s, shift) = shop();
    let sale = sell(&mut s, &shift, "P_RICE", 5);
    sell(&mut s, &shift, "P_BISC", 2);
    let line_id = first_line_id(&s, &sale.sale_id);
    s.record_return(&ReturnRequest {
        return_id: new_id(),
        original_sale_id: sale.sale_id.clone(),
        shift_id: shift.clone(),
        reason: "changed mind".into(),
        refund_kind: "cash".into(),
        lines: vec![ReturnLineIn {
            sale_line_id: line_id,
            qty_base: 1,
            restock: true,
        }],
        approved_by: Some("U1".into()),
    })
    .unwrap();
    s.adjust_stock(&StockAdjustment {
        adj_id: new_id(),
        product_id: "P_SALT".into(),
        lot_id: None,
        qty_base: -3,
        reason: "damage".into(),
        note: Some("damaged in storage".into()),
        approved_by: "U1".into(),
    })
    .unwrap();

    assert!(
        s.books_balance().unwrap(),
        "debits and credits must agree after every document"
    );
    let today = kosh_store::ops::today_date();
    let tb = s.trial_balance_as_at(&today).unwrap();
    let (dr, cr): (i64, i64) = tb
        .iter()
        .fold((0, 0), |(d, c), r| (d + r.debit, c + r.credit));
    assert_eq!(
        dr, cr,
        "the trial balance must sum to zero: {dr} against {cr}"
    );
}

#[test]
fn a_backwards_period_is_refused_rather_than_returning_nothing() {
    let (s, _) = shop();
    // silently returning an empty return for a reversed range would read as "no sales"
    assert!(s.gstr1("2026-12-31", "2026-12-01").is_err());
    assert!(s.gstr3b("2026-12-31", "2026-12-01").is_err());
    assert!(s.profit_and_loss("2026-12-31", "2026-12-01").is_err());
}

#[test]
fn the_exported_files_carry_the_not_certified_notice() {
    let (mut s, shift) = shop();
    sell(&mut s, &shift, "P_RICE", 2);
    let today = kosh_store::ops::today_date();
    let dir = std::env::temp_dir().join(format!("kosh-gst-{}", new_id()));
    let files = s
        .export_gstr1_csv(&today, &today, &dir)
        .expect("the export should write");
    assert_eq!(files.len(), 3, "B2C, B2B and HSN");
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap();
        assert!(
            text.contains("Not reviewed by a qualified accountant"),
            "{} must carry the notice",
            f.display()
        );
    }
    // the figures must be rupees, not raw paise, or an accountant reads them out by 100x
    let b2c = std::fs::read_to_string(dir.join("gstr1_b2c.csv")).unwrap();
    assert!(
        b2c.contains("1040.00") || b2c.contains(".00") || b2c.contains(".5"),
        "amounts are written in rupees: {b2c}"
    );
    std::fs::remove_dir_all(&dir).ok();
}
