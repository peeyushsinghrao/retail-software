//! Database encryption key handling (TRD 8.4).
//!
//! The key itself is never stored next to the data. On Windows the data key is wrapped with
//! DPAPI; a recovery key is shown to the owner once at setup and is the only way back in if
//! the machine is lost. This trait keeps that platform detail out of the store, and lets tests
//! run without a key store.
//!
//! NOT VERIFIED HERE: the Windows implementation cannot be exercised on Linux (external
//! validation S-02). The file-based fallback is for development only and says so.

use crate::Result;

pub trait KeyStore: Send + Sync {
    /// Return the database key, creating and wrapping one on first use.
    fn data_key(&self) -> Result<Vec<u8>>;
    /// Human-readable description, shown in diagnostics so nobody has to guess.
    fn describe(&self) -> String;
}

/// Development key store: a key file beside the database. Offers no protection against anyone
/// who can read the folder, and must not be used on a shop machine.
pub struct DevFileKeyStore {
    pub path: std::path::PathBuf,
}

impl KeyStore for DevFileKeyStore {
    fn data_key(&self) -> Result<Vec<u8>> {
        if let Ok(b) = std::fs::read(&self.path) {
            if b.len() == 32 {
                return Ok(b);
            }
        }
        // deterministic-but-random-enough for development; production uses the OS CSPRNG
        let mut key = Vec::with_capacity(32);
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let mut x = seed as u64 | 1;
        for _ in 0..32 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            key.push((x & 0xff) as u8);
        }
        std::fs::write(&self.path, &key)
            .map_err(|e| crate::StoreError::Rejected(format!("cannot write key file: {e}")))?;
        Ok(key)
    }
    fn describe(&self) -> String {
        format!(
            "development key file at {} (NOT for production)",
            self.path.display()
        )
    }
}

/// Windows DPAPI key store. Written for the pilot machine; compiled only on Windows and
/// unverified until spike S-02 runs there.
#[cfg(windows)]
pub struct DpapiKeyStore {
    pub wrapped_path: std::path::PathBuf,
}

#[cfg(windows)]
impl KeyStore for DpapiKeyStore {
    fn data_key(&self) -> Result<Vec<u8>> {
        Err(crate::StoreError::Rejected(
            "DPAPI key store is not implemented yet; spike S-02 must run on Windows first".into(),
        ))
    }
    fn describe(&self) -> String {
        "Windows DPAPI-wrapped key (unverified)".into()
    }
}
