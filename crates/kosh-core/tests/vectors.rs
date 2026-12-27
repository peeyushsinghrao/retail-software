//! Runs every golden vector through `kosh_core::eval` and compares with the independent
//! oracle's recorded output (`tools/gen_vectors.py`). A mismatch means one of the two
//! implementations is wrong; neither is allowed to be "fixed" by editing the vectors.

use serde_json::Value;
use std::fs;

/// Files and the op each one exercises.
const FILES: &[(&str, &str)] = &[
    ("line_and_sale.json", "sale"),
    ("cogs.json", "cogs"),
    ("post_cash_sale.json", "post"),
    ("units.json", "units"),
    ("lots.json", "lots"),
    ("returns.json", "return_line"),
    ("promotions.json", "promotions"),
    ("loyalty.json", "loyalty"),
    ("posting.json", "post"),
    ("series.json", "series"),
    ("free_qty.json", "free_qty"),
];

fn normalise(v: &mut Value) {
    // journal line order is not part of the contract
    if let Some(j) = v.get_mut("journal").and_then(|j| j.as_array_mut()) {
        j.sort_by_key(|x| {
            (
                x["account"].as_str().unwrap_or("").to_string(),
                x["debit"].as_i64().unwrap_or(0),
                x["credit"].as_i64().unwrap_or(0),
            )
        });
    }
    // the oracle omits keys it does not model; drop nulls so the shapes line up
    if let Some(o) = v.as_object_mut() {
        o.retain(|_, val| !val.is_null());
    }
}

#[test]
fn golden_vectors() {
    let mut total = 0usize;
    let mut failures = Vec::new();
    for (file, op) in FILES {
        let path = format!("{}/../../vectors/{}", env!("CARGO_MANIFEST_DIR"), file);
        let doc: Value = serde_json::from_str(
            &fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}")),
        )
        .unwrap();
        for case in doc["cases"].as_array().expect("cases array") {
            let mut got = kosh_core::eval(op, &case["input"]);
            let mut want = case["expected"].clone();
            normalise(&mut got);
            normalise(&mut want);
            if got != want {
                failures.push(format!(
                    "{file} :: {} :: got {got} want {want}",
                    case["name"]
                ));
            }
            total += 1;
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {total} vectors failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert!(total >= 450, "expected at least 450 vectors, ran {total}");
    println!("ran {total} vectors against the oracle");
}
