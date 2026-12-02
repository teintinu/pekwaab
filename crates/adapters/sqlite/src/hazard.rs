//! Hazard persistence with SQL columns for the queries and JSON for the entity.

use std::path::Path;
use std::sync::Mutex;

use pekwaab_domain::entities::{GeoPoint, Hazard, HazardKind};
use pekwaab_domain::ports::HazardRepository;
use pekwaab_domain::DomainError;
use rusqlite::{params, Connection, OptionalExtension};

use crate::{decode, encode, lock, open, Result};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS hazards (
    id              TEXT PRIMARY KEY NOT NULL,
    lat             REAL NOT NULL,
    lon             REAL NOT NULL,
    kind            TEXT NOT NULL,
    idempotency_key TEXT,
    expires_at_ms   INTEGER NOT NULL,
    payload         TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS hazards_bbox ON hazards (lat, lon);
CREATE INDEX IF NOT EXISTS hazards_kind ON hazards (kind);
CREATE INDEX IF NOT EXISTS hazards_idempotency_key ON hazards (idempotency_key);
";

const LIST_BBOX: &str = "
SELECT payload FROM hazards
WHERE lat >= ?1 AND lat <= ?2 AND lon >= ?3 AND lon <= ?4
ORDER BY rowid
";

const FIND_BY_KIND: &str = "
SELECT payload FROM hazards
WHERE kind = ?1 AND expires_at_ms > ?2
ORDER BY rowid
";

/// SQLite [`HazardRepository`].
///
/// `lat`, `lon`, `kind` and `idempotency_key` are copied out of the payload for the bbox and replay
/// lookups; the complete entity lives in `payload`. Saving an existing id replaces the row, so a
/// confirmation written by `ReportHazard` is durable.
pub struct SqliteHazardRepository {
    connection: Mutex<Connection>,
}

impl SqliteHazardRepository {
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

impl HazardRepository for SqliteHazardRepository {
    fn list_bbox(&self, min_lat: f64, min_lon: f64, max_lat: f64, max_lon: f64) -> Vec<Hazard> {
        let connection = lock(&self.connection);
        let mut statement = match connection.prepare(LIST_BBOX) {
            Ok(statement) => statement,
            Err(_) => return Vec::new(),
        };
        let rows = statement.query_map(params![min_lat, max_lat, min_lon, max_lon], |row| {
            row.get::<_, String>(0)
        });
        collect_payloads(rows)
    }

    fn get(&self, id: uuid::Uuid) -> Option<Hazard> {
        let connection = lock(&self.connection);
        connection
            .query_row(
                "SELECT payload FROM hazards WHERE id = ?1",
                params![id.to_string()],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .ok()
            .flatten()
            .and_then(|payload| decode(&payload))
    }

    fn save(&self, hazard: &Hazard) -> std::result::Result<(), DomainError> {
        let payload = encode(hazard)?;
        let connection = lock(&self.connection);
        connection
            .execute(
                "INSERT INTO hazards
                    (id, lat, lon, kind, idempotency_key, expires_at_ms, payload)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(id) DO UPDATE SET
                    lat = excluded.lat,
                    lon = excluded.lon,
                    kind = excluded.kind,
                    idempotency_key = excluded.idempotency_key,
                    expires_at_ms = excluded.expires_at_ms,
                    payload = excluded.payload",
                params![
                    hazard.id.to_string(),
                    hazard.lat,
                    hazard.lon,
                    kind_key(hazard.kind),
                    hazard.idempotency_key,
                    hazard.expires_at_ms as i64,
                    payload,
                ],
            )
            .map_err(crate::db_error)?;
        Ok(())
    }

    fn find_idempotent(&self, idempotency_key: &str) -> Option<Hazard> {
        let connection = lock(&self.connection);
        connection
            .query_row(
                "SELECT payload FROM hazards
                 WHERE idempotency_key = ?1
                 ORDER BY rowid
                 LIMIT 1",
                params![idempotency_key],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .ok()
            .flatten()
            .and_then(|payload| decode(&payload))
    }

    fn find_duplicate(&self, kind: HazardKind, point: GeoPoint, now_ms: u64) -> Option<Hazard> {
        let connection = lock(&self.connection);
        let mut statement = match connection.prepare(FIND_BY_KIND) {
            Ok(statement) => statement,
            Err(_) => return None,
        };
        let rows = statement.query_map(params![kind_key(kind), now_ms as i64], |row| {
            row.get::<_, String>(0)
        });
        // The dedupe radius and visibility rules stay in the domain; SQL only narrows the rows.
        collect_payloads(rows)
            .into_iter()
            .find(|hazard| hazard.is_duplicate(kind, point, now_ms))
    }
}

/// The `snake_case` discriminator of a hazard kind, as used in JSON.
fn kind_key(kind: HazardKind) -> String {
    serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn collect_payloads<F>(rows: rusqlite::Result<rusqlite::MappedRows<'_, F>>) -> Vec<Hazard>
where
    F: FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<String>,
{
    let Ok(rows) = rows else {
        return Vec::new();
    };
    rows.filter_map(|row| row.ok())
        .filter_map(|payload| decode(&payload))
        .collect()
}
