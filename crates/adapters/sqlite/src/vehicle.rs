//! Vehicle profile persistence: one row, one JSON payload.

use std::path::Path;
use std::sync::Mutex;

use pekwaab_domain::entities::VehicleProfile;
use pekwaab_domain::ports::VehicleRepository;
use pekwaab_domain::DomainError;
use rusqlite::{params, Connection, OptionalExtension};

use crate::{decode, encode, lock, open, Result};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS vehicle (
    id      INTEGER PRIMARY KEY CHECK (id = 1),
    payload TEXT NOT NULL
);
";

/// SQLite [`VehicleRepository`] for the single profile of v0.0.1.
///
/// The table holds at most one row (`id = 1`); saving again replaces the payload, so a restart reads
/// the profile that was last written.
pub struct SqliteVehicleRepository {
    connection: Mutex<Connection>,
}

impl SqliteVehicleRepository {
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

impl VehicleRepository for SqliteVehicleRepository {
    fn get(&self) -> Option<VehicleProfile> {
        let connection = lock(&self.connection);
        connection
            .query_row("SELECT payload FROM vehicle WHERE id = 1", [], |row| {
                row.get::<_, String>(0)
            })
            .optional()
            .ok()
            .flatten()
            .and_then(|payload| decode(&payload))
    }

    fn save(&self, profile: &VehicleProfile) -> std::result::Result<(), DomainError> {
        profile.validate()?;
        let payload = encode(profile)?;
        let connection = lock(&self.connection);
        connection
            .execute(
                "INSERT INTO vehicle (id, payload) VALUES (1, ?1)
                 ON CONFLICT(id) DO UPDATE SET payload = excluded.payload",
                params![payload],
            )
            .map_err(crate::db_error)?;
        Ok(())
    }
}
