//! Crash safety (PRD SYN-005, TRD 13). A till loses power mid-sale. The promise is that the
//! shop finds either a complete sale or no sale at all: never a bill with no stock movement,
//! or money taken with no journal entry.
//!
//! This is proved two ways:
//!  1. `kill_during_commit` runs a child process that is SIGKILLed at a random instant while
//!     recording sales, then reopens the file and checks every invariant. Nothing in the child
//!     is mocked: it is the real `record_sale` writing a real file.
//!  2. `rollback_on_failure` forces a mid-transaction error and checks nothing is left behind.
//!
//! Run the long version with: KOSH_FAULT_RUNS=1000 cargo test -p kosh-store --test fault_injection

use kosh_store::{model::*, new_id, Store};
use std::path::Path;

// rusqlite is used directly here to read the child's database while it is still writing.

/// Everything the shop needs to trade, created in a file-backed store.
fn prepare(db: &Path) {
    let mut s = Store::open(db, "T1", "D1").unwrap();
    s.create_tenant(&NewTenant {
        id: "T1".into(),
        name: "Fault Mart".into(),
        gstin: None,
        state_code: Some("08".into()),
        tax_mode: "regular".into(),
        round_mode: "rupee".into(),
    })
    .unwrap();
    s.create_store("S1", "Fault Mart").unwrap();
    s.create_location("L1", "S1", "Floor", "floor").unwrap();
    s.register_device("D1", "S1", "Counter 1", "C1").unwrap();
    s.create_user("U1", "Cashier", "cashier", "1234").unwrap();
    s.seed_chart_of_accounts().unwrap();
    s.conn
        .execute("INSERT INTO supplier (id, tenant_id, name, created_at) VALUES ('SUP1','T1','V', datetime('now'))", [])
        .unwrap();
    s.upsert_product(&NewProduct {
        id: "P1".into(),
        name: "Rice 5kg".into(),
        hsn: Some("1006".into()),
        category: None,
        brand: None,
        base_unit: "piece".into(),
        sell_unit: "piece".into(),
        factor_to_base: 1,
        mrp: 52000,
        price: 52000,
        price_inclusive: true,
        rate_bps: 500,
        cess_bps: 0,
        track_batch: false,
        reorder_point_base: 0,
        barcodes: vec!["8901".into()],
    })
    .unwrap();
    s.receive_goods(&ReceiveRequest {
        receipt_id: "GR1".into(),
        supplier_id: "SUP1".into(),
        location_id: "L1".into(),
        trade_discount_bps: 0,
        reference: None,
        lines: vec![ReceiveLine {
            product_id: "P1".into(),
            qty_base: 100_000,
            unit_cost: 40000,
            free_qty_base: 0,
            batch_no: None,
            expiry_day: None,
            mfg_day: None,
        }],
        po_id: None,
    })
    .unwrap();
    s.open_shift("SH1", "U1", 0).unwrap();
}

/// Sell in a loop until killed. Used as a child process.
fn sell_forever(db: &Path) -> ! {
    let mut s = Store::open(db, "T1", "D1").unwrap();
    loop {
        let sale_id = new_id();
        let req = SaleRequest {
            sale_id,
            shift_id: "SH1".into(),
            customer_id: None,
            lines: vec![CartLine {
                product_id: "P1".into(),
                qty_base: 1,
                discount: 0,
                price_override: None,
            }],
            tenders: vec![TenderIn {
                kind: "cash".into(),
                amount: 52_000,
                reference: None,
                confirmed: None,
            }],
            interstate: false,
            approved_by: None,
        };
        let _ = s.record_sale(&req);
    }
}

/// Every invariant that must hold after an unclean shutdown.
fn check_invariants(db: &Path) -> std::result::Result<(i64, i64), String> {
    let s = Store::open(db, "T1", "D1").map_err(|e| format!("cannot reopen: {e}"))?;
    if !s.integrity_check().map_err(|e| e.to_string())? {
        return Err("integrity_check failed".into());
    }
    // no sale without its line, tender, stock movement and journal entry
    let orphan_lines: i64 = s
        .conn
        .query_row("SELECT COUNT(*) FROM sale s WHERE NOT EXISTS (SELECT 1 FROM sale_line l WHERE l.sale_id = s.id)", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let orphan_tenders: i64 = s
        .conn
        .query_row("SELECT COUNT(*) FROM sale s WHERE NOT EXISTS (SELECT 1 FROM sale_tender t WHERE t.sale_id = s.id)", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let orphan_journal: i64 = s
        .conn
        .query_row(
            "SELECT COUNT(*) FROM sale s WHERE s.status='completed' AND NOT EXISTS
             (SELECT 1 FROM journal_entry j WHERE j.doc_type='sale' AND j.doc_id = s.id)",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let orphan_stock: i64 = s
        .conn
        .query_row(
            "SELECT COUNT(*) FROM sale s WHERE s.status='completed' AND NOT EXISTS
             (SELECT 1 FROM stock_movement m WHERE m.doc_id = s.id)",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    // and no stock movement or journal entry without its sale
    let ghost_movements: i64 = s
        .conn
        .query_row(
            "SELECT COUNT(*) FROM stock_movement m WHERE m.doc_type='sale' AND NOT EXISTS (SELECT 1 FROM sale s WHERE s.id = m.doc_id)",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let ghost_journal: i64 = s
        .conn
        .query_row(
            "SELECT COUNT(*) FROM journal_entry j WHERE j.doc_type='sale' AND NOT EXISTS (SELECT 1 FROM sale s WHERE s.id = j.doc_id)",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if orphan_lines
        + orphan_tenders
        + orphan_journal
        + orphan_stock
        + ghost_movements
        + ghost_journal
        != 0
    {
        return Err(format!(
            "partial sale found: sales missing lines {orphan_lines}, tenders {orphan_tenders}, journal {orphan_journal}, stock {orphan_stock}; orphan movements {ghost_movements}, orphan entries {ghost_journal}"
        ));
    }
    if !s.books_balance().map_err(|e| e.to_string())? {
        return Err("books do not balance".into());
    }
    // every sale's own lines must add up to its stored total
    let mismatched: i64 = s
        .conn
        .query_row(
            "SELECT COUNT(*) FROM sale s WHERE s.status='completed' AND
             s.total <> (SELECT COALESCE(SUM(l.total),0) FROM sale_line l WHERE l.sale_id = s.id) + s.round_off",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if mismatched != 0 {
        return Err(format!(
            "{mismatched} sales whose lines do not add up to the bill"
        ));
    }
    let sales: i64 = s
        .conn
        .query_row("SELECT COUNT(*) FROM sale", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let sold: i64 = s
        .conn
        .query_row(
            "SELECT COALESCE(-SUM(qty_base),0) FROM stock_movement WHERE doc_type='sale'",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if sales != sold {
        return Err(format!("{sales} sales but {sold} units left stock"));
    }
    Ok((sales, sold))
}

/// The child entry point. The child is this same test binary, re-run with the test filtered to
/// this one test and `KOSH_CHILD_DB` set; an environment variable is used rather than a flag
/// because the test harness parses argv itself and would reject an unknown flag.
fn child_mode() -> bool {
    if let Ok(db) = std::env::var("KOSH_CHILD_DB") {
        sell_forever(Path::new(&db));
    }
    false
}

/// Number of sales already committed, read from the parent while the child writes.
fn committed_sales(db: &Path) -> i64 {
    rusqlite::Connection::open(db)
        .and_then(|c| c.query_row("SELECT COUNT(*) FROM sale", [], |r| r.get(0)))
        .unwrap_or(0)
}

#[test]
fn kill_during_commit_never_leaves_a_partial_sale() {
    if child_mode() {
        return;
    }
    let runs: usize = std::env::var("KOSH_FAULT_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1000);
    let exe = std::env::current_exe().expect("test binary path");
    let dir = tempfile::tempdir().unwrap();
    let mut total_sales = 0i64;
    let mut seed: u64 = 0x5EED_1234;
    for run in 0..runs {
        let db = dir.path().join(format!("fault_{run}.db"));
        prepare(&db);
        let mut child = std::process::Command::new(&exe)
            .arg("kill_during_commit_never_leaves_a_partial_sale")
            .arg("--exact")
            .env("KOSH_CHILD_DB", &db)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("spawn child");
        // wait until the child is actually committing, so the kill lands mid-trading rather
        // than during process start-up (which would prove nothing)
        let start = std::time::Instant::now();
        while committed_sales(&db) == 0 && start.elapsed() < std::time::Duration::from_secs(10) {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        // then kill at a random instant inside the commit stream
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let micros = seed % 3000;
        std::thread::sleep(std::time::Duration::from_micros(micros));
        let _ = child.kill(); // SIGKILL: no unwinding, no flush, exactly like losing power
        let _ = child.wait();
        match check_invariants(&db) {
            Ok((sales, _)) => total_sales += sales,
            Err(e) => {
                panic!("run {run} (killed after {micros}us) left the database inconsistent: {e}")
            }
        }
        let _ = std::fs::remove_file(&db);
        let _ = std::fs::remove_file(db.with_extension("db-wal"));
        let _ = std::fs::remove_file(db.with_extension("db-shm"));
    }
    println!("{runs} kill-during-commit runs; {total_sales} sales committed in total; no partial sale found");
    assert!(
        total_sales > 0,
        "the child never committed anything: the test proved nothing"
    );
}

#[test]
fn a_failure_part_way_through_leaves_no_trace() {
    // The other half of atomicity: a rule rejected mid-transaction must roll back cleanly.
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("rollback.db");
    prepare(&db);
    let mut s = Store::open(&db, "T1", "D1").unwrap();
    let before: (i64, i64, i64) = s
        .conn
        .query_row(
            "SELECT (SELECT COUNT(*) FROM sale), (SELECT COUNT(*) FROM stock_movement), (SELECT COUNT(*) FROM journal_entry)",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    // an unknown product: the failure happens after pricing has begun
    let bad = SaleRequest {
        sale_id: new_id(),
        shift_id: "SH1".into(),
        customer_id: None,
        lines: vec![
            CartLine {
                product_id: "P1".into(),
                qty_base: 1,
                discount: 0,
                price_override: None,
            },
            CartLine {
                product_id: "NO_SUCH_PRODUCT".into(),
                qty_base: 1,
                discount: 0,
                price_override: None,
            },
        ],
        tenders: vec![TenderIn {
            kind: "cash".into(),
            amount: 52_000,
            reference: None,
            confirmed: None,
        }],
        interstate: false,
        approved_by: None,
    };
    assert!(s.record_sale(&bad).is_err());
    let after: (i64, i64, i64) = s
        .conn
        .query_row(
            "SELECT (SELECT COUNT(*) FROM sale), (SELECT COUNT(*) FROM stock_movement), (SELECT COUNT(*) FROM journal_entry)",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(before, after, "a rejected sale must leave nothing behind");
    assert!(s.books_balance().unwrap());
}
