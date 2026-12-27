//! What the counter holds while it is running: the store, the open cart, and the hardware.

use kosh_store::Store;
use parking_lot::Mutex;
use std::path::PathBuf;

use crate::cart::Cart;

pub struct CounterState {
    pub store: Mutex<Store>,
    pub cart: Mutex<Cart>,
    pub shift_id: Mutex<Option<String>>,
    pub user: Mutex<Option<(String, String)>>, // id, name
    pub last_sale: Mutex<Option<String>>,
}

/// Where the database lives. Per-user application data on Windows; a local folder elsewhere.
pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("KOSH_DATA_DIR") {
        return PathBuf::from(dir);
    }
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(appdata).join("KoshOS");
        }
    }
    dirs_fallback()
}

fn dirs_fallback() -> PathBuf {
    std::env::var("HOME").map(|h| PathBuf::from(h).join(".koshos")).unwrap_or_else(|_| PathBuf::from("."))
}

impl CounterState {
    pub fn load() -> Result<Self, String> {
        let dir = data_dir();
        std::fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        let tenant = std::env::var("KOSH_TENANT").unwrap_or_else(|_| "T1".into());
        let device = std::env::var("KOSH_DEVICE").unwrap_or_else(|_| "D1".into());
        let store = Store::open(&dir.join("kosh.db"), &tenant, &device).map_err(|e| e.to_string())?;
        if !store.integrity_check().map_err(|e| e.to_string())? {
            return Err("the local database failed its integrity check; restore the latest backup before trading".into());
        }
        Ok(CounterState {
            store: Mutex::new(store),
            cart: Mutex::new(Cart::default()),
            shift_id: Mutex::new(None),
            user: Mutex::new(None),
            last_sale: Mutex::new(None),
        })
    }
}
