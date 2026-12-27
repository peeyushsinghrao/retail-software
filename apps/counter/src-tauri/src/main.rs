//! The counter's desktop shell. The UI never computes money and never touches the database:
//! it sends an intent here, and this layer runs the rules (kosh-core), writes the documents
//! (kosh-store) and drives the hardware (kosh-hw).
//!
//! NOT VERIFIED ON WINDOWS. This compiles and its logic is covered by the crate tests, but
//! the Tauri bundle, WebView2, the printer and the scale need a Windows machine (spikes
//! S-02, S-03, S-05, S-06). Nothing here claims otherwise.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cart;
mod commands;
mod state;

use state::CounterState;

fn main() {
    let state = match CounterState::load() {
        Ok(s) => s,
        Err(e) => {
            // A till that cannot open its database must say so plainly and stop, not start
            // up looking healthy and lose sales into nowhere.
            eprintln!("KoshOS cannot start: {e}");
            std::process::exit(1);
        }
    };
    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::status,
            commands::scan,
            commands::search,
            commands::add_product,
            commands::set_qty,
            commands::remove_line,
            commands::set_discount,
            commands::attach_customer,
            commands::hold,
            commands::held_bills,
            commands::recall,
            commands::pay,
            commands::cart,
            commands::shift_close,
            commands::approve,
            commands::reprint_last,
        ])
        .run(tauri::generate_context!())
        .expect("the counter window could not be created");
}
