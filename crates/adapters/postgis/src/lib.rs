//! PostGIS amenity adapter.
//!
//! The import job writes an `amenities` table (osm_id, name, category, geom in EPSG:4326). This
//! adapter reads it by bounding box; the domain still filters by corridor and distance.

use std::mem::ManuallyDrop;
use std::sync::Mutex;

use pekwaab_domain::entities::{
    ChargingStation, ConnectorType, FuelStation, PlaceCandidate, PlaceCategory, SignalState,
    TollPlaza, TrafficSignal, TrafficSignalStatus,
};
use pekwaab_domain::ports::{
    AmenityProvider, ChargingStationProvider, FuelStationProvider, TollProvider,
    TrafficSignalProvider,
};
use pekwaab_domain::DomainError;
use postgres::{Client, NoTls};

pub struct PostgisAmenities {
    client: Mutex<ManuallyDrop<Client>>,
}

impl PostgisAmenities {
    pub fn new(database_url: &str) -> Result<Self, DomainError> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        Ok(Self {
            client: Mutex::new(ManuallyDrop::new(client)),
        })
    }
}

pub fn category_of(value: &str) -> Option<PlaceCategory> {
    match value {
        "fuel" => Some(PlaceCategory::Fuel),
        "charging" => Some(PlaceCategory::Charging),
        "lodging" => Some(PlaceCategory::Lodging),
        "food" => Some(PlaceCategory::Food),
        "restroom" => Some(PlaceCategory::Restroom),
        _ => None,
    }
}

impl AmenityProvider for PostgisAmenities {
    fn candidates(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<PlaceCandidate>, DomainError> {
        let mut client = self
            .client
            .lock()
            .map_err(|_| DomainError::Upstream("postgis connection lock poisoned".into()))?;
        let rows = client
            .query(
                "SELECT osm_id, name, category, ST_Y(geom), ST_X(geom)
         FROM amenities
         WHERE geom && ST_MakeEnvelope($1, $2, $3, $4, 4326)
         LIMIT 2000",
                &[&min_lon, &min_lat, &max_lon, &max_lat],
            )
            .map_err(|error| DomainError::Upstream(format!("amenities query failed: {error}")))?;
        let mut places = Vec::with_capacity(rows.len());
        for row in rows {
            let osm_id: i64 = row.get(0);
            let name: Option<String> = row.get(1);
            let category: String = row.get(2);
            let lat: f64 = row.get(3);
            let lon: f64 = row.get(4);
            let Some(category) = category_of(&category) else {
                continue;
            };
            let name = name
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| default_name(category).to_string());
            places.push(PlaceCandidate {
                id: format!("osm/{osm_id}"),
                name,
                category,
                lat,
                lon,
            });
        }
        Ok(places)
    }
}

fn default_name(category: PlaceCategory) -> &'static str {
    match category {
        PlaceCategory::Fuel => "Fuel station",
        PlaceCategory::Charging => "Charging station",
        PlaceCategory::Lodging => "Lodging",
        PlaceCategory::Food => "Food",
        PlaceCategory::Restroom => "Restroom",
        PlaceCategory::PlannedStop => "Planned stop",
        PlaceCategory::Other => "Place",
    }
}

/// Reads `toll_plazas` (osm_id, name, operator, country_code, currency, geom in EPSG:4326).
pub struct PostgisTolls {
    client: Mutex<ManuallyDrop<Client>>,
}

impl PostgisTolls {
    pub fn new(database_url: &str) -> Result<Self, DomainError> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        Ok(Self {
            client: Mutex::new(ManuallyDrop::new(client)),
        })
    }
}

impl TollProvider for PostgisTolls {
    fn plazas(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<TollPlaza>, DomainError> {
        let mut client = self
            .client
            .lock()
            .map_err(|_| DomainError::Upstream("postgis connection lock poisoned".into()))?;
        let rows = client
            .query(
                "SELECT osm_id, name, operator, country_code, currency, ST_Y(geom), ST_X(geom)
                 FROM toll_plazas
                 WHERE geom && ST_MakeEnvelope($1, $2, $3, $4, 4326)
                 LIMIT 500",
                &[&min_lon, &min_lat, &max_lon, &max_lat],
            )
            .map_err(|error| DomainError::Upstream(format!("tolls query failed: {error}")))?;
        let mut plazas = Vec::with_capacity(rows.len());
        for row in rows {
            let osm_id: i64 = row.get(0);
            let name: Option<String> = row.get(1);
            let operator: Option<String> = row.get(2);
            let country_code: Option<String> = row.get(3);
            let currency: Option<String> = row.get(4);
            let lat: f64 = row.get(5);
            let lon: f64 = row.get(6);
            plazas.push(TollPlaza {
                id: format!("osm/{osm_id}"),
                name: name.unwrap_or_else(|| "Toll plaza".into()),
                operator,
                lat,
                lon,
                country_code: country_code.unwrap_or_else(|| "BR".into()),
                currency: currency.unwrap_or_else(|| "BRL".into()),
                prices: Vec::new(),
            });
        }
        Ok(plazas)
    }
}

pub struct PostgisTrafficSignals {
    // The blocking postgres client cannot close inside the async runtime; keep the connection
    // until process exit instead of panicking in Drop.
    client: Mutex<ManuallyDrop<Client>>,
}

impl PostgisTrafficSignals {
    pub fn new(database_url: &str) -> Result<Self, DomainError> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        Ok(Self {
            client: Mutex::new(ManuallyDrop::new(client)),
        })
    }
}

impl PostgisTrafficSignals {
    pub fn ensure_schema(&self) -> Result<(), DomainError> {
        let mut client = self
            .client
            .lock()
            .map_err(|_| DomainError::Upstream("postgis connection lock poisoned".into()))?;
        client
            .batch_execute(
                "CREATE TABLE IF NOT EXISTS traffic_signal_status (
                   signal_id TEXT PRIMARY KEY,
                   state TEXT NOT NULL,
                   updated_at_ms BIGINT NOT NULL,
                   source TEXT NOT NULL
                 )",
            )
            .map_err(|error| DomainError::Upstream(error.to_string()))
    }
}

impl TrafficSignalProvider for PostgisTrafficSignals {
    fn signals(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<TrafficSignal>, DomainError> {
        let mut client = self
            .client
            .lock()
            .map_err(|_| DomainError::Upstream("postgis connection lock poisoned".into()))?;
        let rows = client
            .query(
                "SELECT osm_id, name, ST_Y(geom), ST_X(geom) FROM traffic_signals
                 WHERE geom && ST_MakeEnvelope($1, $2, $3, $4, 4326) LIMIT 2000",
                &[&min_lon, &min_lat, &max_lon, &max_lat],
            )
            .map_err(|error| {
                DomainError::Upstream(format!("traffic signals query failed: {error}"))
            })?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let osm_id: i64 = row.get(0);
                TrafficSignal {
                    id: format!("osm/{osm_id}"),
                    name: row.get(1),
                    lat: row.get(2),
                    lon: row.get(3),
                }
            })
            .collect())
    }

    fn statuses(&self, ids: &[String]) -> Result<Vec<TrafficSignalStatus>, DomainError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut client = self
            .client
            .lock()
            .map_err(|_| DomainError::Upstream("postgis connection lock poisoned".into()))?;
        let rows = client
            .query(
                "SELECT signal_id, state, updated_at_ms, source FROM traffic_signal_status WHERE signal_id = ANY($1)",
                &[&ids],
            )
            .map_err(|error| DomainError::Upstream(format!("signal status query failed: {error}")))?;
        Ok(rows
            .into_iter()
            .map(|row| TrafficSignalStatus {
                signal_id: row.get(0),
                state: match row.get::<_, String>(1).as_str() {
                    "red" => SignalState::Red,
                    "yellow" => SignalState::Yellow,
                    "green" => SignalState::Green,
                    _ => SignalState::Unknown,
                },
                updated_at_ms: row.get::<_, i64>(2) as u64,
                source: row.get(3),
            })
            .collect())
    }

    fn update_status(&self, status: &TrafficSignalStatus) -> Result<(), DomainError> {
        let mut client = self
            .client
            .lock()
            .map_err(|_| DomainError::Upstream("postgis connection lock poisoned".into()))?;
        let state = match status.state {
            SignalState::Red => "red",
            SignalState::Yellow => "yellow",
            SignalState::Green => "green",
            SignalState::Unknown => "unknown",
        };
        client
            .execute(
                "INSERT INTO traffic_signal_status (signal_id, state, updated_at_ms, source)
                 VALUES ($1,$2,$3,$4)
                 ON CONFLICT (signal_id) DO UPDATE SET state=excluded.state,
                   updated_at_ms=excluded.updated_at_ms, source=excluded.source",
                &[
                    &status.signal_id,
                    &state,
                    &(status.updated_at_ms as i64),
                    &status.source,
                ],
            )
            .map_err(|error| {
                DomainError::Upstream(format!("signal status update failed: {error}"))
            })?;
        Ok(())
    }
}

pub struct PostgisChargingStations {
    client: Mutex<ManuallyDrop<Client>>,
}

impl PostgisChargingStations {
    pub fn new(database_url: &str) -> Result<Self, DomainError> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        Ok(Self {
            client: Mutex::new(ManuallyDrop::new(client)),
        })
    }
}

impl ChargingStationProvider for PostgisChargingStations {
    fn stations_bbox(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<ChargingStation>, DomainError> {
        let mut client = self
            .client
            .lock()
            .map_err(|_| DomainError::Upstream("postgis connection lock poisoned".into()))?;
        let rows = client
            .query(
                "SELECT osm_id, name, power_kw, connectors, ST_Y(geom), ST_X(geom)
                 FROM amenities
                 WHERE category = 'charging' AND geom && ST_MakeEnvelope($1,$2,$3,$4,4326)
                 LIMIT 500",
                &[&min_lon, &min_lat, &max_lon, &max_lat],
            )
            .map_err(|error| DomainError::Upstream(format!("charging query failed: {error}")))?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let osm_id: i64 = row.get(0);
                let name: Option<String> = row.get(1);
                let power: Option<f32> = row.get(2);
                let connectors: Option<String> = row.get(3);
                let connectors = connectors
                    .unwrap_or_default()
                    .split(',')
                    .filter_map(|value| match value {
                        "type2" => Some(ConnectorType::Type2),
                        "ccs2" => Some(ConnectorType::Ccs2),
                        "chademo" => Some(ConnectorType::Chademo),
                        "nacs" => Some(ConnectorType::Nacs),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                ChargingStation {
                    id: format!("osm/{osm_id}"),
                    name: name.unwrap_or_else(|| "Charging station".into()),
                    lat: row.get(4),
                    lon: row.get(5),
                    power_kw: power.unwrap_or(50.0) as f64,
                    connectors: if connectors.is_empty() {
                        vec![ConnectorType::Ccs2, ConnectorType::Type2]
                    } else {
                        connectors
                    },
                    price_per_kwh: None,
                    available: None,
                    total: None,
                }
            })
            .collect())
    }
}

pub struct PostgisFuelStations {
    client: Mutex<ManuallyDrop<Client>>,
}

impl PostgisFuelStations {
    pub fn new(database_url: &str) -> Result<Self, DomainError> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        Ok(Self {
            client: Mutex::new(ManuallyDrop::new(client)),
        })
    }
}

impl FuelStationProvider for PostgisFuelStations {
    fn stations_bbox(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<FuelStation>, DomainError> {
        let mut client = self
            .client
            .lock()
            .map_err(|_| DomainError::Upstream("postgis connection lock poisoned".into()))?;
        let rows = client
            .query(
                "SELECT osm_id, name, ST_Y(geom), ST_X(geom) FROM amenities
             WHERE category = 'fuel' AND geom && ST_MakeEnvelope($1,$2,$3,$4,4326) LIMIT 1000",
                &[&min_lon, &min_lat, &max_lon, &max_lat],
            )
            .map_err(|error| DomainError::Upstream(format!("fuel query failed: {error}")))?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let osm_id: i64 = row.get(0);
                FuelStation {
                    id: format!("osm/{osm_id}"),
                    name: row
                        .get::<_, Option<String>>(1)
                        .unwrap_or_else(|| "Fuel station".into()),
                    lat: row.get(2),
                    lon: row.get(3),
                    price_per_liter: None,
                }
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::category_of;
    use pekwaab_domain::entities::PlaceCategory;

    #[test]
    fn maps_imported_categories() {
        assert_eq!(category_of("fuel"), Some(PlaceCategory::Fuel));
        assert_eq!(category_of("charging"), Some(PlaceCategory::Charging));
        assert_eq!(category_of("lodging"), Some(PlaceCategory::Lodging));
        assert_eq!(category_of("food"), Some(PlaceCategory::Food));
        assert_eq!(category_of("restroom"), Some(PlaceCategory::Restroom));
        assert_eq!(category_of("bank"), None);
    }
}
