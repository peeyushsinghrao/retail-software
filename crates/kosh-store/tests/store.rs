//! What this suite is for: proving the promises a shopkeeper actually depends on. Each test
//! names a failure that would cost money if it were possible.

use kosh_store::{model::*, new_id, Store};

/// A shop with one counter, one cashier, five products and stock on the shelf.
fn shop() -> Store {
    let mut s = Store::open_memory("T1", "D1").unwrap();
    s.create_tenant(&NewTenant {
        id: "T1".into(),
        name: "Sample Mart".into(),
        gstin: Some("08AAACF1234A1Z5".into()),
        state_code: Some("08".into()),
        tax_mode: "regular".into(),
        round_mode: "rupee".into(),
    })
    .unwrap();
    s.create_store("S1", "Sample Mart").unwrap();
    s.create_location("L1", "S1", "Shop floor", "floor")
        .unwrap();
    s.register_device("D1", "S1", "Counter 1", "C1").unwrap();
    s.create_user("U1", "Ramesh", "cashier", "1234").unwrap();
    s.create_user("U2", "Owner", "manager", "999999").unwrap();
    s.seed_chart_of_accounts().unwrap();
    s.conn
        .execute(
            "INSERT INTO supplier (id, tenant_id, name, created_at) VALUES ('SUP1','T1','Vendor One', datetime('now'))",
            [],
        )
        .unwrap();
    for (id, name, price, rate, factor, batch) in [
        ("P_RICE", "Rice 5kg", 52000, 500, 1, false),
        ("P_OIL", "Sunflower Oil 1L", 14800, 500, 1, false),
        ("P_DAL", "Tur Dal loose", 14200, 0, 1000, false),
        ("P_BISC", "Biscuits 800g", 8000, 1800, 1, true),
        ("P_LAST", "Last Unit Item", 10000, 1800, 1, false),
    ] {
        s.upsert_product(&NewProduct {
            id: id.into(),
            name: name.into(),
            hsn: Some("1006".into()),
            category: None,
            brand: None,
            base_unit: if factor > 1 {
                "g".into()
            } else {
                "piece".into()
            },
            sell_unit: if factor > 1 {
                "kg".into()
            } else {
                "piece".into()
            },
            factor_to_base: factor,
            mrp: price,
            price,
            price_inclusive: true,
            rate_bps: rate,
            cess_bps: 0,
            track_batch: batch,
            reorder_point_base: 0,
            barcodes: vec![format!("890{}", id)],
        })
        .unwrap();
    }
    s.receive_goods(&ReceiveRequest {
        receipt_id: "GR1".into(),
        supplier_id: "SUP1".into(),
        location_id: "L1".into(),
        trade_discount_bps: 0,
        reference: None,
        lines: vec![
            ReceiveLine {
                product_id: "P_RICE".into(),
                qty_base: 100,
                unit_cost: 40000,
                free_qty_base: 0,
                batch_no: None,
                expiry_day: None,
                mfg_day: None,
            },
            ReceiveLine {
                product_id: "P_OIL".into(),
                qty_base: 100,
                unit_cost: 11000,
                free_qty_base: 0,
                batch_no: None,
                expiry_day: None,
                mfg_day: None,
            },
            ReceiveLine {
                product_id: "P_DAL".into(),
                qty_base: 50_000,
                unit_cost: 11,
                free_qty_base: 0,
                batch_no: None,
                expiry_day: None,
                mfg_day: None,
            },
            ReceiveLine {
                product_id: "P_BISC".into(),
                qty_base: 50,
                unit_cost: 6000,
                free_qty_base: 0,
                batch_no: Some("B-LATE".into()),
                expiry_day: Some(20_500),
                mfg_day: None,
            },
            ReceiveLine {
                product_id: "P_LAST".into(),
                qty_base: 1,
                unit_cost: 7000,
                free_qty_base: 0,
                batch_no: None,
                expiry_day: None,
                mfg_day: None,
            },
        ],
        po_id: None,
    })
    .unwrap();
    s.open_shift("SH1", "U1", 100_000).unwrap();
    s
}

fn cash_sale(lines: Vec<CartLine>, total: i64) -> SaleRequest {
    SaleRequest {
        sale_id: new_id(),
        shift_id: "SH1".into(),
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
    }
}

/// Price a cart without writing it, so a test can tender the exact amount.
fn quote(s: &mut Store, lines: &[CartLine]) -> i64 {
    let probe = SaleRequest {
        sale_id: new_id(),
        shift_id: "SH1".into(),
        customer_id: None,
        lines: lines.to_vec(),
        tenders: vec![TenderIn {
            kind: "cash".into(),
            amount: 1,
            reference: None,
            confirmed: None,
        }],
        interstate: false,
        approved_by: None,
    };
    match s.record_sale(&probe) {
        Err(kosh_store::StoreError::Rejected(m)) => m
            .split("the bill is ")
            .nth(1)
            .and_then(|x| x.trim().parse::<i64>().ok())
            .expect("rejection names the bill total"),
        other => panic!("expected a tender mismatch, got {other:?}"),
    }
}

#[test]
fn a_sale_writes_everything_or_nothing() {
    let mut s = shop();
    let lines = vec![CartLine {
        product_id: "P_RICE".into(),
        qty_base: 2,
        discount: 0,
        price_override: None,
    }];
    let total = quote(&mut s, &lines);
    let r = s.record_sale(&cash_sale(lines, total)).unwrap();
    assert_eq!(r.total, total);
    // the sale, its line, its tender, its stock movement and its journal all exist
    let counts: (i64, i64, i64, i64) = s
        .conn
        .query_row(
            "SELECT (SELECT COUNT(*) FROM sale), (SELECT COUNT(*) FROM sale_line), (SELECT COUNT(*) FROM sale_tender),
                    (SELECT COUNT(*) FROM journal_entry WHERE doc_type='sale')",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(counts, (1, 1, 1, 1));
    assert!(s.books_balance().unwrap());
    assert_eq!(s.stock_on_hand("P_RICE").unwrap(), 98);
}

#[test]
fn the_same_sale_sent_twice_is_recorded_once() {
    let mut s = shop();
    let lines = vec![CartLine {
        product_id: "P_OIL".into(),
        qty_base: 3,
        discount: 0,
        price_override: None,
    }];
    let total = quote(&mut s, &lines);
    let req = cash_sale(lines, total);
    let first = s.record_sale(&req).unwrap();
    let second = s.record_sale(&req).unwrap();
    assert!(!first.idempotent_replay && second.idempotent_replay);
    assert_eq!(first.invoice_no, second.invoice_no);
    let sales: i64 = s
        .conn
        .query_row("SELECT COUNT(*) FROM sale", [], |r| r.get(0))
        .unwrap();
    assert_eq!(sales, 1, "a retry must not create a second sale");
    assert_eq!(
        s.stock_on_hand("P_OIL").unwrap(),
        97,
        "stock must fall once, not twice"
    );
}

#[test]
fn a_posted_sale_cannot_be_edited_or_deleted() {
    let mut s = shop();
    let lines = vec![CartLine {
        product_id: "P_RICE".into(),
        qty_base: 1,
        discount: 0,
        price_override: None,
    }];
    let total = quote(&mut s, &lines);
    let r = s.record_sale(&cash_sale(lines, total)).unwrap();
    assert!(s
        .conn
        .execute("UPDATE sale SET total = 1 WHERE id = ?1", [&r.sale_id])
        .is_err());
    assert!(s
        .conn
        .execute("DELETE FROM sale WHERE id = ?1", [&r.sale_id])
        .is_err());
    assert!(s
        .conn
        .execute("UPDATE sale_line SET qty_base = 99", [])
        .is_err());
    assert!(s.conn.execute("DELETE FROM stock_movement", []).is_err());
    assert!(s
        .conn
        .execute("UPDATE journal_line SET debit = 0", [])
        .is_err());
    assert!(s.conn.execute("DELETE FROM audit_log", []).is_err());
}

#[test]
fn cancelling_a_sale_reverses_it_instead_of_erasing_it() {
    let mut s = shop();
    let lines = vec![CartLine {
        product_id: "P_RICE".into(),
        qty_base: 2,
        discount: 0,
        price_override: None,
    }];
    let total = quote(&mut s, &lines);
    let r = s.record_sale(&cash_sale(lines, total)).unwrap();
    s.cancel_sale(&r.sale_id, "customer changed mind", "U2")
        .unwrap();
    assert_eq!(s.stock_on_hand("P_RICE").unwrap(), 100, "stock comes back");
    assert!(
        s.books_balance().unwrap(),
        "books still balance after the reversal"
    );
    let status: String = s
        .conn
        .query_row("SELECT status FROM sale WHERE id = ?1", [&r.sale_id], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(status, "cancelled");
    let entries: i64 = s
        .conn
        .query_row(
            "SELECT COUNT(*) FROM journal_entry WHERE doc_id = ?1",
            [&r.sale_id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        entries, 2,
        "the original entry stays and a reversal is added"
    );
}

#[test]
fn two_counters_can_both_sell_the_last_unit_and_a_case_is_opened() {
    // The scenario the owner asked about: both sales are real, stock goes negative, someone
    // is told. The system records; it does not pretend the shelf refilled itself.
    let mut s = shop();
    let lines = vec![CartLine {
        product_id: "P_LAST".into(),
        qty_base: 1,
        discount: 0,
        price_override: None,
    }];
    let total = quote(&mut s, &lines);
    let a = s.record_sale(&cash_sale(lines.clone(), total)).unwrap();
    let b = s.record_sale(&cash_sale(lines, total)).unwrap();
    assert_ne!(a.sale_id, b.sale_id);
    assert_ne!(a.invoice_no, b.invoice_no);
    assert_eq!(
        s.stock_on_hand("P_LAST").unwrap(),
        -1,
        "the shortfall is visible, not hidden"
    );
    let (cases, observed): (i64, i64) = s
        .conn
        .query_row("SELECT COUNT(*), COALESCE(SUM(observed_qty_base),0) FROM variance_case WHERE status = 'open'", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    assert_eq!(cases, 1, "exactly one case, not one per sale");
    assert_eq!(observed, -1);
    assert!(s.books_balance().unwrap());
}

#[test]
fn the_cost_of_a_sold_item_never_changes_when_stock_is_bought_cheaper_later() {
    let mut s = shop();
    let lines = vec![CartLine {
        product_id: "P_RICE".into(),
        qty_base: 5,
        discount: 0,
        price_override: None,
    }];
    let total = quote(&mut s, &lines);
    let r = s.record_sale(&cash_sale(lines, total)).unwrap();
    let cogs_before: i64 = s
        .conn
        .query_row(
            "SELECT cogs_total FROM sale WHERE id = ?1",
            [&r.sale_id],
            |r| r.get(0),
        )
        .unwrap();
    // a later, cheaper delivery
    s.receive_goods(&ReceiveRequest {
        receipt_id: "GR2".into(),
        supplier_id: "SUP1".into(),
        location_id: "L1".into(),
        trade_discount_bps: 0,
        reference: None,
        lines: vec![ReceiveLine {
            product_id: "P_RICE".into(),
            qty_base: 50,
            unit_cost: 30000,
            free_qty_base: 0,
            batch_no: None,
            expiry_day: None,
            mfg_day: None,
        }],
        po_id: None,
    })
    .unwrap();
    let cogs_after: i64 = s
        .conn
        .query_row(
            "SELECT cogs_total FROM sale WHERE id = ?1",
            [&r.sale_id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        cogs_before, cogs_after,
        "yesterday's profit must not move because of today's purchase"
    );
}

#[test]
fn a_return_puts_stock_back_at_the_cost_it_left_at() {
    let mut s = shop();
    let lines = vec![CartLine {
        product_id: "P_OIL".into(),
        qty_base: 2,
        discount: 0,
        price_override: None,
    }];
    let total = quote(&mut s, &lines);
    let sale = s.record_sale(&cash_sale(lines, total)).unwrap();
    let line_id: String = s
        .conn
        .query_row(
            "SELECT id FROM sale_line WHERE sale_id = ?1",
            [&sale.sale_id],
            |r| r.get(0),
        )
        .unwrap();
    let ret = s
        .record_return(&ReturnRequest {
            return_id: new_id(),
            original_sale_id: sale.sale_id.clone(),
            shift_id: "SH1".into(),
            reason: "customer returned one bottle".into(),
            refund_kind: "cash".into(),
            lines: vec![ReturnLineIn {
                sale_line_id: line_id,
                qty_base: 1,
                restock: true,
            }],
            approved_by: Some("U2".into()),
        })
        .unwrap();
    // a credit note is recorded as a positive amount; the ledger is what carries the direction
    assert!(ret.total > 0, "the credit note has a value");
    assert_eq!(ret.cogs_reversed, sale.cogs_total / 2);
    let returns_debit: i64 = s
        .conn
        .query_row(
            "SELECT COALESCE(SUM(debit),0) FROM journal_line WHERE account = 'sales_returns'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(returns_debit > 0, "the return reduces revenue in the books");
    assert_eq!(s.stock_on_hand("P_OIL").unwrap(), 99);
    assert!(s.books_balance().unwrap());
}

#[test]
fn you_cannot_return_more_than_was_sold() {
    let mut s = shop();
    let lines = vec![CartLine {
        product_id: "P_OIL".into(),
        qty_base: 1,
        discount: 0,
        price_override: None,
    }];
    let total = quote(&mut s, &lines);
    let sale = s.record_sale(&cash_sale(lines, total)).unwrap();
    let line_id: String = s
        .conn
        .query_row(
            "SELECT id FROM sale_line WHERE sale_id = ?1",
            [&sale.sale_id],
            |r| r.get(0),
        )
        .unwrap();
    let too_much = s.record_return(&ReturnRequest {
        return_id: new_id(),
        original_sale_id: sale.sale_id,
        shift_id: "SH1".into(),
        reason: "x".into(),
        refund_kind: "cash".into(),
        lines: vec![ReturnLineIn {
            sale_line_id: line_id,
            qty_base: 5,
            restock: true,
        }],
        approved_by: None,
    });
    assert!(matches!(too_much, Err(kosh_store::StoreError::Rejected(_))));
}

#[test]
fn credit_beyond_the_limit_needs_a_manager() {
    let mut s = shop();
    s.conn
        .execute(
            "INSERT INTO customer (id, tenant_id, name, credit_limit, created_at) VALUES ('C1','T1','Khata Customer', 10000, datetime('now'))",
            [],
        )
        .unwrap();
    let lines = vec![CartLine {
        product_id: "P_RICE".into(),
        qty_base: 1,
        discount: 0,
        price_override: None,
    }];
    let total = quote(&mut s, &lines);
    let mut req = cash_sale(lines, total);
    req.customer_id = Some("C1".into());
    req.tenders = vec![TenderIn {
        kind: "credit".into(),
        amount: total,
        reference: None,
        confirmed: None,
    }];
    let blocked = s.record_sale(&req);
    assert!(
        matches!(blocked, Err(kosh_store::StoreError::Rejected(_))),
        "over the limit without approval must be refused"
    );
    req.approved_by = Some("U2".into());
    let ok = s.record_sale(&req).unwrap();
    assert_eq!(ok.total, total);
    let owed: i64 = s
        .conn
        .query_row(
            "SELECT SUM(amount) FROM party_ledger WHERE party_id = 'C1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        owed, total,
        "the customer's balance equals what they took on credit"
    );
}

#[test]
fn tenders_must_add_up_to_the_bill() {
    let mut s = shop();
    let lines = vec![CartLine {
        product_id: "P_RICE".into(),
        qty_base: 1,
        discount: 0,
        price_override: None,
    }];
    let total = quote(&mut s, &lines);
    let mut req = cash_sale(lines, total);
    req.tenders = vec![TenderIn {
        kind: "cash".into(),
        amount: total - 100,
        reference: None,
        confirmed: None,
    }];
    assert!(matches!(
        s.record_sale(&req),
        Err(kosh_store::StoreError::Rejected(_))
    ));
}

#[test]
fn a_closed_shift_takes_no_more_sales_and_its_variance_is_posted() {
    let mut s = shop();
    let lines = vec![CartLine {
        product_id: "P_RICE".into(),
        qty_base: 1,
        discount: 0,
        price_override: None,
    }];
    let total = quote(&mut s, &lines);
    s.record_sale(&cash_sale(lines.clone(), total)).unwrap();
    let expected = s.expected_cash("SH1").unwrap();
    assert_eq!(expected, 100_000 + total, "float plus the cash taken");
    let summary = s
        .close_shift("SH1", expected - 500, Some("short by five rupees"), "U1")
        .unwrap();
    assert_eq!(summary.variance, -500);
    assert!(
        s.books_balance().unwrap(),
        "the shortage is posted and the books still balance"
    );
    let short: i64 = s
        .conn
        .query_row(
            "SELECT COALESCE(SUM(debit),0) FROM journal_line WHERE account = 'cash_short'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(short, 500);
    assert!(matches!(
        s.record_sale(&cash_sale(lines, total)),
        Err(kosh_store::StoreError::Rejected(_))
    ));
}

#[test]
fn the_oldest_batch_is_sold_first_when_a_product_tracks_expiry() {
    let mut s = shop();
    // a second batch that expires sooner than the one already on the shelf
    s.receive_goods(&ReceiveRequest {
        receipt_id: "GR_SOON".into(),
        supplier_id: "SUP1".into(),
        location_id: "L1".into(),
        trade_discount_bps: 0,
        reference: None,
        lines: vec![ReceiveLine {
            product_id: "P_BISC".into(),
            qty_base: 10,
            unit_cost: 5000,
            free_qty_base: 0,
            batch_no: Some("B-SOON".into()),
            expiry_day: Some(20_010),
            mfg_day: None,
        }],
        po_id: None,
    })
    .unwrap();
    let lines = vec![CartLine {
        product_id: "P_BISC".into(),
        qty_base: 1,
        discount: 0,
        price_override: None,
    }];
    let total = quote(&mut s, &lines);
    let r = s.record_sale(&cash_sale(lines, total)).unwrap();
    let batch: String = s
        .conn
        .query_row(
            "SELECT l.batch_no FROM sale_line sl JOIN lot l ON l.id = sl.lot_id WHERE sl.sale_id = ?1",
            [&r.sale_id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(batch, "B-SOON", "the batch that expires first leaves first");
}

#[test]
fn loose_goods_are_billed_by_weight_without_rounding_drift() {
    let mut s = shop();
    // 1.250 kg of dal at 142.00 per kg
    let lines = vec![CartLine {
        product_id: "P_DAL".into(),
        qty_base: 1250,
        discount: 0,
        price_override: None,
    }];
    let total = quote(&mut s, &lines);
    let r = s.record_sale(&cash_sale(lines, total)).unwrap();
    // the line is exactly 1.250 kg x 142.00 = 177.50; this tenant rounds the bill to the
    // rupee, so the customer pays 178.00 and the 0.50 is posted as round-off, not lost
    assert_eq!(r.lines[0].total, 17_750, "1.250 kg x 142.00 = 177.50");
    assert_eq!(r.round_off, 50);
    assert_eq!(r.total, 17_800);
    assert_eq!(r.lines[0].qty_base, 1250);
    assert_eq!(s.stock_on_hand("P_DAL").unwrap(), 48_750);
}

#[test]
fn the_audit_chain_detects_tampering() {
    let s = shop();
    s.audit(
        Some("U2"),
        "price.override",
        "P_RICE",
        Some("damaged stock"),
    )
    .unwrap();
    s.audit(
        Some("U2"),
        "discount.approved",
        "sale/1",
        Some("regular customer"),
    )
    .unwrap();
    assert_eq!(
        s.verify_audit_chain().unwrap(),
        None,
        "a clean chain verifies"
    );
    // simulate someone editing the database directly, around the triggers
    s.conn.execute("PRAGMA writable_schema = ON", []).unwrap();
    s.conn.execute("DROP TRIGGER audit_log_no_update", []).ok();
    s.conn.execute("PRAGMA writable_schema = OFF", []).unwrap();
    s.conn
        .execute(
            "UPDATE audit_log SET reason = 'nothing to see' WHERE seq = 1",
            [],
        )
        .unwrap();
    assert_eq!(
        s.verify_audit_chain().unwrap(),
        Some(1),
        "the forged row is identified"
    );
}

#[test]
fn a_backup_is_verified_before_it_is_trusted() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("kosh.db");
    let s = Store::open(&db, "T1", "D1").unwrap();
    s.create_tenant(&NewTenant {
        id: "T1".into(),
        name: "Sample".into(),
        gstin: None,
        state_code: None,
        tax_mode: "regular".into(),
        round_mode: "rupee".into(),
    })
    .unwrap();
    s.create_store("S1", "Sample").unwrap();
    s.create_location("L1", "S1", "Floor", "floor").unwrap();
    s.register_device("D1", "S1", "Counter 1", "C1").unwrap();
    s.seed_chart_of_accounts().unwrap();
    let out = dir.path().join("backup.db");
    s.backup_to(&out).unwrap();
    assert_eq!(Store::verify_backup(&out, "T1").unwrap(), 0);
    // a corrupted copy must not pass
    let bad = dir.path().join("bad.db");
    std::fs::write(&bad, b"this is not a database").unwrap();
    assert!(Store::verify_backup(&bad, "T1").is_err());
}

#[test]
fn pins_are_salted_and_verified_without_storing_them() {
    let (hash, salt) = kosh_store::ops::hash_pin("1234");
    assert!(!hash.contains("1234"));
    assert!(kosh_store::ops::verify_pin("1234", &salt, &hash));
    assert!(!kosh_store::ops::verify_pin("1235", &salt, &hash));
    let (hash2, _) = kosh_store::ops::hash_pin("1234");
    assert_ne!(
        hash, hash2,
        "the same PIN must not produce the same verifier twice"
    );
}

#[test]
fn every_sale_leaves_the_books_balanced_and_stock_equal_to_its_movements() {
    // property test: a day of random trading, then check the invariants
    let mut s = shop();
    let mut x: u64 = 12345;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let skus = ["P_RICE", "P_OIL", "P_DAL", "P_BISC"];
    for _ in 0..120 {
        let n = (next() % 3 + 1) as usize;
        let lines: Vec<CartLine> = (0..n)
            .map(|_| {
                let sku = skus[(next() % 4) as usize];
                let qty = if sku == "P_DAL" {
                    (next() % 2000 + 100) as i64
                } else {
                    (next() % 3 + 1) as i64
                };
                CartLine {
                    product_id: sku.into(),
                    qty_base: qty,
                    discount: 0,
                    price_override: None,
                }
            })
            .collect();
        let total = quote(&mut s, &lines);
        s.record_sale(&cash_sale(lines, total)).unwrap();
    }
    assert!(
        s.books_balance().unwrap(),
        "books balance after a day of trading"
    );
    for sku in skus {
        let derived: i64 = s
            .conn
            .query_row(
                "SELECT COALESCE(SUM(qty_base),0) FROM stock_movement WHERE product_id = ?1",
                [sku],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(s.stock_on_hand(sku).unwrap(), derived);
    }
    // cost of goods sold in the ledger equals the sum of what each sale recorded
    let ledger_cogs: i64 = s.conn.query_row("SELECT COALESCE(SUM(debit),0) - COALESCE(SUM(credit),0) FROM journal_line WHERE account = 'cogs'", [], |r| r.get(0)).unwrap();
    let doc_cogs: i64 = s
        .conn
        .query_row(
            "SELECT COALESCE(SUM(cogs_total),0) FROM sale WHERE status = 'completed'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        ledger_cogs, doc_cogs,
        "the ledger and the documents agree about cost"
    );
}
