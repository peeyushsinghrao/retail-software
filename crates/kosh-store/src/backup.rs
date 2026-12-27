//! Backup and restore (TRD 8.5). A backup nobody has restored is not a backup, so `restore`
//! verifies integrity and that the books balance before the file is trusted.

use crate::{Result, Store, StoreError};
use rusqlite::Connection;
use std::path::Path;

impl Store {
    /// Consistent copy taken with SQLite's online backup API: safe while the till is trading.
    pub fn backup_to(&self, dest: &Path) -> Result<()> {
        let mut out = Connection::open(dest)?;
        let backup = rusqlite::backup::Backup::new(&self.conn, &mut out)?;
        backup.run_to_completion(64, std::time::Duration::from_millis(10), None)?;
        Ok(())
    }

    /// Open a backup and check it before anyone relies on it: structure intact, schema known,
    /// books balanced. Returns the number of sales found.
    pub fn verify_backup(path: &Path, tenant_id: &str) -> Result<i64> {
        let conn = Connection::open(path)?;
        let ok: String = conn.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
        if ok != "ok" {
            return Err(StoreError::Rejected(format!(
                "backup failed integrity check: {ok}"
            )));
        }
        let version = crate::schema::schema_version(&conn)?;
        if version == 0 {
            return Err(StoreError::Rejected("backup has no schema".into()));
        }
        let (d, c): (i64, i64) = conn.query_row(
            "SELECT COALESCE(SUM(debit),0), COALESCE(SUM(credit),0) FROM journal_line WHERE tenant_id = ?1",
            [tenant_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        if d != c {
            return Err(StoreError::Rejected(format!(
                "backup books do not balance: debit {d} credit {c}"
            )));
        }
        Ok(conn.query_row(
            "SELECT COUNT(*) FROM sale WHERE tenant_id = ?1",
            [tenant_id],
            |r| r.get(0),
        )?)
    }
}
