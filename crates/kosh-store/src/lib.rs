//! kosh-store: the counter's local database (TRD section 4, 5).
//!
//! Everything a shop can lose money by getting wrong is enforced by the schema, not by callers:
//! posted documents are immutable, the stock ledger is append-only, journal lines cannot be
//! negative and must balance, and the audit log is hash-chained. A sale is written in a single
//! transaction so a crash leaves either a complete sale or none at all.

pub mod audit;
pub mod backup;
pub mod controls;
pub mod keys;
pub mod model;
pub mod ops;
pub mod reports;
pub mod schema;

use rusqlite::Connection;
use std::path::Path;

pub use model::*;

#[derive(Debug)]
pub enum StoreError {
    Db(rusqlite::Error),
    Rules(kosh_core::CoreError),
    Json(serde_json::Error),
    /// A business rule the database cannot express, e.g. "shift is already closed".
    Rejected(String),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::Db(e) => write!(f, "database: {e}"),
            StoreError::Rules(e) => write!(f, "rules: {e}"),
            StoreError::Json(e) => write!(f, "json: {e}"),
            StoreError::Rejected(m) => write!(f, "rejected: {m}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> Self {
        StoreError::Db(e)
    }
}
impl From<kosh_core::CoreError> for StoreError {
    fn from(e: kosh_core::CoreError) -> Self {
        StoreError::Rules(e)
    }
}
impl From<serde_json::Error> for StoreError {
    fn from(e: serde_json::Error) -> Self {
        StoreError::Json(e)
    }
}

pub type Result<T> = std::result::Result<T, StoreError>;

/// A connection to one tenant's local database.
pub struct Store {
    pub conn: Connection,
    pub tenant_id: String,
    pub device_id: String,
}

impl Store {
    /// Open (creating if needed) the database at `path` and bring the schema up to date.
    ///
    /// `synchronous = FULL` is deliberate: a till must not lose a committed sale to a power
    /// cut, and the measured cost is a fraction of a millisecond per bill.
    pub fn open(path: &Path, tenant_id: &str, device_id: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        Self::configure(&conn)?;
        schema::migrate(&conn)?;
        Ok(Store {
            conn,
            tenant_id: tenant_id.into(),
            device_id: device_id.into(),
        })
    }

    /// In-memory store, for tests.
    pub fn open_memory(tenant_id: &str, device_id: &str) -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        Self::configure(&conn)?;
        schema::migrate(&conn)?;
        Ok(Store {
            conn,
            tenant_id: tenant_id.into(),
            device_id: device_id.into(),
        })
    }

    fn configure(conn: &Connection) -> Result<()> {
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "FULL")?;
        conn.pragma_update(None, "foreign_keys", true)?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        Ok(())
    }

    /// `PRAGMA integrity_check`, run on start and before trusting a restored backup.
    pub fn integrity_check(&self) -> Result<bool> {
        let r: String = self
            .conn
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        Ok(r == "ok")
    }

    /// Stock on hand, derived from the movement ledger. Never a stored number (audit A02).
    pub fn stock_on_hand(&self, product_id: &str) -> Result<i64> {
        let q: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(qty_base), 0) FROM stock_movement WHERE tenant_id = ?1 AND product_id = ?2",
            (&self.tenant_id, product_id),
            |row| row.get(0),
        )?;
        Ok(q)
    }

    /// Remaining quantity of one lot, derived the same way.
    pub fn lot_remaining(&self, lot_id: &str) -> Result<i64> {
        let q: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(qty_base), 0) FROM stock_movement WHERE lot_id = ?1",
            [lot_id],
            |row| row.get(0),
        )?;
        Ok(q)
    }

    /// Trial balance: every posted journal line, summed per account.
    pub fn trial_balance(&self) -> Result<Vec<(String, i64, i64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT account, SUM(debit), SUM(credit) FROM journal_line WHERE tenant_id = ?1 GROUP BY account ORDER BY account",
        )?;
        let rows = stmt
            .query_map([&self.tenant_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// The books balance when total debits equal total credits.
    pub fn books_balance(&self) -> Result<bool> {
        let (d, c): (i64, i64) = self.conn.query_row(
            "SELECT COALESCE(SUM(debit),0), COALESCE(SUM(credit),0) FROM journal_line WHERE tenant_id = ?1",
            [&self.tenant_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        Ok(d == c)
    }
}

/// Timestamp in RFC3339, the only format stored.
pub fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}

/// A fresh UUIDv7: time-ordered, so ids sort by creation and index well.
pub fn new_id() -> String {
    uuid::Uuid::now_v7().to_string()
}
