//! Evaluate one kosh-core request from stdin and print the result as JSON.
//! Used by the F-2 spike and by anything that needs the rules without linking the crate:
//!   echo '{"op":"sale","input":{...}}' | kosh-eval
use std::io::Read;

fn main() {
    let mut buf = String::new();
    if std::io::stdin().read_to_string(&mut buf).is_err() {
        eprintln!("could not read stdin");
        std::process::exit(2);
    }
    let v: serde_json::Value = match serde_json::from_str(&buf) {
        Ok(v) => v,
        Err(e) => {
            println!("{}", serde_json::json!({ "error": e.to_string() }));
            std::process::exit(1);
        }
    };
    let op = v.get("op").and_then(|x| x.as_str()).unwrap_or("");
    let out = kosh_core::eval(op, v.get("input").unwrap_or(&serde_json::Value::Null));
    println!("{out}");
}
