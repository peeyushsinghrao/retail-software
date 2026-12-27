//! Runs every golden vector through `eval` and compares with the independent oracle's output.
use serde_json::Value;
use std::fs;

fn run(file: &str, op: &str) -> usize {
    let path = format!("{}/../../vectors/{}", env!("CARGO_MANIFEST_DIR"), file);
    let doc: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let cases = doc["cases"].as_array().unwrap();
    for c in cases {
        let mut got = kosh_core::eval(op, &c["input"]);
        let mut want = c["expected"].clone();
        if op == "post" {
            // order of journal lines is not part of the contract: compare sorted
            for v in [&mut got, &mut want] {
                if let Some(a) = v["journal"].as_array_mut() {
                    a.sort_by_key(|x| {
                        (
                            x["account"].as_str().unwrap().to_string(),
                            x["debit"].as_i64().unwrap(),
                            x["credit"].as_i64().unwrap(),
                        )
                    });
                }
            }
        }
        assert_eq!(got, want, "vector failed: {}", c["name"]);
    }
    cases.len()
}

#[test]
fn golden_vectors() {
    let n = run("line_and_sale.json", "sale")
        + run("cogs.json", "cogs")
        + run("post_cash_sale.json", "post");
    assert!(n >= 300, "expected at least 300 vectors, ran {n}");
    println!("ran {n} vectors");
}
