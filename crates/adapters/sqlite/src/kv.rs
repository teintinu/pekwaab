//! Personal key-value persistence.

use std::path::Path;
use std::sync::Mutex;

use pekwaab_domain::entities::{
    KvEntry, KvMeta, KvUsage, MAX_KEYS_PER_OWNER, MAX_TOTAL_BYTES, MAX_VALUE_BYTES,
};
use pekwaab_domain::ports::KvStore;
use pekwaab_domain::{DomainError, DomainResult};
use rusqlite::{params, Connection};

use crate::{lock, open, Result};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS kv (
    owner         TEXT NOT NULL,
    namespace     TEXT NOT NULL,
    key           TEXT NOT NULL,
    value         TEXT NOT NULL,
    updated_at_ms INTEGER NOT NULL,
    PRIMARY KEY (owner, namespace, key)
);
CREATE INDEX IF NOT EXISTS kv_owner_namespace ON kv (owner, namespace);
";

/// SQLite [`KvStore`] used by the kv service in production.
pub struct SqliteKvStore {
    connection: Mutex<Connection>,
}

impl SqliteKvStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::from_connection(open(path)?)
    }

    pub fn from_connection(connection: Connection) -> Result<Self> {
        connection.execute_batch(SCHEMA)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }
}

fn upstream(error: rusqlite::Error) -> DomainError {
    DomainError::Upstream(error.to_string())
}

impl KvStore for SqliteKvStore {
    fn get(&self, owner: &str, namespace: &str, key: &str) -> DomainResult<Option<KvEntry>> {
        let connection = lock(&self.connection);
        connection
            .query_row(
                "SELECT owner, namespace, key, value, updated_at_ms FROM kv
                 WHERE owner = ?1 AND namespace = ?2 AND key = ?3",
                params![owner, namespace, key],
                |row| {
                    Ok(KvEntry {
                        owner: row.get(0)?,
                        namespace: row.get(1)?,
                        key: row.get(2)?,
                        value: row.get(3)?,
                        updated_at_ms: row.get::<_, i64>(4)? as u64,
                    })
                },
            )
            .map(Some)
            .or_else(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => Ok(None),
                other => Err(upstream(other)),
            })
    }

    fn put(&self, entry: &KvEntry) -> DomainResult<()> {
        let connection = lock(&self.connection);
        connection
            .execute(
                "INSERT INTO kv (owner, namespace, key, value, updated_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(owner, namespace, key) DO UPDATE SET
                   value = excluded.value,
                   updated_at_ms = excluded.updated_at_ms",
                params![
                    entry.owner,
                    entry.namespace,
                    entry.key,
                    entry.value,
                    (entry.updated_at_ms as i64)
                ],
            )
            .map_err(upstream)?;
        Ok(())
    }

    fn delete(&self, owner: &str, namespace: &str, key: &str) -> DomainResult<bool> {
        let connection = lock(&self.connection);
        let changed = connection
            .execute(
                "DELETE FROM kv WHERE owner = ?1 AND namespace = ?2 AND key = ?3",
                params![owner, namespace, key],
            )
            .map_err(upstream)?;
        Ok(changed > 0)
    }

    fn list(&self, owner: &str, namespace: &str) -> DomainResult<Vec<KvMeta>> {
        let connection = lock(&self.connection);
        let mut statement = connection
            .prepare(
                "SELECT key, length(value), updated_at_ms FROM kv
                 WHERE owner = ?1 AND namespace = ?2 ORDER BY updated_at_ms DESC",
            )
            .map_err(upstream)?;
        let rows = statement
            .query_map(params![owner, namespace], |row| {
                Ok(KvMeta {
                    key: row.get(0)?,
                    size_bytes: row.get::<_, i64>(1)? as usize,
                    updated_at_ms: row.get::<_, i64>(2)? as u64,
                })
            })
            .map_err(upstream)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(upstream)
    }

    fn usage(&self, owner: &str) -> DomainResult<KvUsage> {
        let connection = lock(&self.connection);
        let (keys, total): (i64, i64) = connection
            .query_row(
                "SELECT COUNT(*), COALESCE(SUM(length(value)), 0) FROM kv WHERE owner = ?1",
                params![owner],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(upstream)?;
        Ok(KvUsage {
            keys: keys as usize,
            total_bytes: total as usize,
            max_keys: MAX_KEYS_PER_OWNER,
            max_total_bytes: MAX_TOTAL_BYTES,
            max_value_bytes: MAX_VALUE_BYTES,
        })
    }
}
