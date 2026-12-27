//! Append-only audit log with a hash chain (TRD 4.2). Each row's hash covers the previous
//! hash and the row's own content, so editing or deleting history breaks every later hash and
//! `verify_chain` finds it.

use crate::{now, Result, Store};
use sha2::{Digest, Sha256};

fn digest(prev: &str, actor: &str, action: &str, subject: &str, reason: &str, at: &str) -> String {
    let mut h = Sha256::new();
    for part in [prev, actor, action, subject, reason, at] {
        h.update(part.as_bytes());
        h.update([0u8]); // field separator: "ab|c" and "a|bc" must not hash alike
    }
    format!("{:x}", h.finalize())
}

impl Store {
    /// Record a sensitive action. Called inside the same transaction as the document it
    /// describes, so an approval can never be missing from an action that happened.
    pub fn audit(
        &self,
        actor: Option<&str>,
        action: &str,
        subject: &str,
        reason: Option<&str>,
    ) -> Result<()> {
        let prev: String = self
            .conn
            .query_row(
                "SELECT hash FROM audit_log ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap_or_else(|_| "genesis".into());
        let at = now();
        let actor = actor.unwrap_or("");
        let reason = reason.unwrap_or("");
        let hash = digest(&prev, actor, action, subject, reason, &at);
        self.conn.execute(
            "INSERT INTO audit_log (tenant_id, actor_id, action, subject, reason, device_id, created_at, prev_hash, hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            (&self.tenant_id, actor, action, subject, reason, &self.device_id, &at, &prev, &hash),
        )?;
        Ok(())
    }

    /// Recompute the chain. Returns the sequence number of the first bad row, if any.
    pub fn verify_audit_chain(&self) -> Result<Option<i64>> {
        let mut stmt = self.conn.prepare(
            "SELECT seq, actor_id, action, subject, reason, created_at, prev_hash, hash FROM audit_log ORDER BY seq",
        )?;
        let mut prev = "genesis".to_string();
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?,
            ))
        })?;
        for row in rows {
            let (seq, actor, action, subject, reason, at, stored_prev, stored_hash) = row?;
            if stored_prev != prev {
                return Ok(Some(seq));
            }
            if digest(&prev, &actor, &action, &subject, &reason, &at) != stored_hash {
                return Ok(Some(seq));
            }
            prev = stored_hash;
        }
        Ok(None)
    }
}
