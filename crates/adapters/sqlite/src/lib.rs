//! SQLite persistence adapters for the v0.0.1 backend.
//!
//! Each repository implements one domain port. The domain entity is stored as JSON in a `payload`
//! column and the fields the port queries with are copied into real columns, so a bbox lookup or an
//! idempotency lookup never parses the whole table. Business rules stay in `pekwaab-domain`: these
//! adapters only call [`VehicleProfile::validate`](pekwaab_domain::entities::VehicleProfile::validate)
//! and [`FeatureFlag::validate`](pekwaab_domain::entities::FeatureFlag::validate) before writing, and
//! use the entity methods (`Hazard::is_duplicate`) for reads that need them.
//!
//! Databases are opened with `PRAGMA journal_mode=WAL` and a five-second busy timeout. One process
//! owns one connection per database; every call takes the same [`Mutex`] because
//! `rusqlite::Connection` is `Send` but not `Sync`. The schema is created when the repository opens;
//! v0.0.1 has no migrations beyond `CREATE TABLE IF NOT EXISTS`. There is no authentication layer
//! and no backup job here: protect the files with the platform (PVC snapshots, filesystem backups).

mod feature_flag;
mod hazard;
mod kv;
mod vehicle;

pub use feature_flag::SqliteFeatureFlagRepository;
pub use hazard::SqliteHazardRepository;
pub use kv::SqliteKvStore;
pub use vehicle::SqliteVehicleRepository;

use std::fs;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use pekwaab_domain::DomainError;
use rusqlite::Connection;
use serde::de::DeserializeOwned;
use serde::Serialize;

/// How long a writer waits for the database lock before returning `SQLITE_BUSY`.
pub const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Errors returned while opening a database or creating its schema.
#[derive(Debug, thiserror::Error)]
pub enum SqliteError {
    #[error("cannot prepare the SQLite directory: {0}")]
    Io(#[from] std::io::Error),
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("sqlite: journal_mode is {0:?}, expected \"wal\"")]
    JournalMode(String),
}

pub type Result<T> = std::result::Result<T, SqliteError>;

/// Opens (creating when missing) the database at `path`, with WAL and a busy timeout.
///
/// Missing parent directories are created, which lets `SQLITE_DIR` point at a fresh `/data` mount.
/// The database is not configured for multi-process access: keep one process per file.
pub fn open(path: impl AsRef<Path>) -> Result<Connection> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let connection = Connection::open(path)?;
    connection.busy_timeout(BUSY_TIMEOUT)?;
    let journal_mode: String =
        connection.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    if !journal_mode.eq_ignore_ascii_case("wal") {
        return Err(SqliteError::JournalMode(journal_mode));
    }
    Ok(connection)
}

/// Takes the connection lock, recovering from a panic in another caller.
pub(crate) fn lock(connection: &Mutex<Connection>) -> MutexGuard<'_, Connection> {
    connection.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Serializes an entity for the `payload` column.
pub(crate) fn encode<T: Serialize>(value: &T) -> std::result::Result<String, DomainError> {
    serde_json::to_string(value)
        .map_err(|error| DomainError::Upstream(format!("sqlite: cannot encode row: {error}")))
}

/// Deserializes a `payload` value; unreadable rows are skipped by the read-only port methods.
pub(crate) fn decode<T: DeserializeOwned>(payload: &str) -> Option<T> {
    serde_json::from_str(payload).ok()
}

/// Maps a database failure to the only infrastructure error the domain exposes.
pub(crate) fn db_error(error: rusqlite::Error) -> DomainError {
    DomainError::Upstream(format!("sqlite: {error}"))
}
