//! Feature flag persistence: one row per key, JSON payload.

use std::path::Path;
use std::sync::Mutex;

use pekwaab_domain::entities::FeatureFlag;
use pekwaab_domain::ports::FeatureFlagRepository;
use pekwaab_domain::DomainError;
use rusqlite::{params, Connection, OptionalExtension};

use crate::{decode, encode, lock, open, Result};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS feature_flags (
    key     TEXT PRIMARY KEY NOT NULL,
    payload TEXT NOT NULL
);
";

/// SQLite [`FeatureFlagRepository`].
///
/// The table starts empty: unlike [`pekwaab_storage::InMemoryFeatureFlagRepository`] this adapter
/// does not invent v0.0.1 defaults. A fresh database means no flags until an admin creates them with
/// `PUT /v1/admin/flags/{key}`; the same rows are then served after a restart.
pub struct SqliteFeatureFlagRepository {
    connection: Mutex<Connection>,
}

impl SqliteFeatureFlagRepository {
    /// Opens or creates the database at `path` and creates the schema if missing.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::from_connection(open(path)?)
    }

    /// Builds the repository around an already-open connection.
    pub fn from_connection(connection: Connection) -> Result<Self> {
        connection.execute_batch(SCHEMA)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }
}

impl FeatureFlagRepository for SqliteFeatureFlagRepository {
    fn all(&self) -> Vec<FeatureFlag> {
        let connection = lock(&self.connection);
        let mut statement =
            match connection.prepare("SELECT payload FROM feature_flags ORDER BY key") {
                Ok(statement) => statement,
                Err(_) => return Vec::new(),
            };
        let rows = statement.query_map([], |row| row.get::<_, String>(0));
        let Ok(rows) = rows else {
            return Vec::new();
        };
        rows.filter_map(|row| row.ok())
            .filter_map(|payload| decode(&payload))
            .collect()
    }

    fn get(&self, key: &str) -> Option<FeatureFlag> {
        let connection = lock(&self.connection);
        connection
            .query_row(
                "SELECT payload FROM feature_flags WHERE key = ?1",
                params![key],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .ok()
            .flatten()
            .and_then(|payload| decode(&payload))
    }

    fn save(&self, flag: &FeatureFlag) -> std::result::Result<(), DomainError> {
        flag.validate()?;
        let payload = encode(flag)?;
        let connection = lock(&self.connection);
        connection
            .execute(
                "INSERT INTO feature_flags (key, payload) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET payload = excluded.payload",
                params![flag.key, payload],
            )
            .map_err(crate::db_error)?;
        Ok(())
    }
}
