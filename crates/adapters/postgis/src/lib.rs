//! PostGIS amenity adapter.
//!
//! The import job writes an `amenities` table (osm_id, name, category, geom in EPSG:4326). This
//! adapter reads it by bounding box; the domain still filters by corridor and distance.

use std::mem::ManuallyDrop;
use std::sync::Mutex;

use pekwaab_domain::entities::{
    ChargingStation, ConnectorType, FuelStation, PlaceCandidate, PlaceCategory, SignalState,
    TollClass, TollPlaza, TollPrice, TrafficSignal, TrafficSignalStatus,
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

impl PostgisTolls {
    pub fn ensure_schema(&self) -> Result<(), DomainError> {
        let mut client = self
            .client
            .lock()
            .map_err(|_| DomainError::Upstream("postgis connection lock poisoned".into()))?;
        client
            .batch_execute(
                "CREATE TABLE IF NOT EXISTS toll_prices (
               osm_id bigint NOT NULL,
               class text NOT NULL,
               axles integer,
               amount_cents bigint NOT NULL,
               currency text NOT NULL,
               updated_ms bigint NOT NULL,
               PRIMARY KEY (osm_id, class, axles)
             );",
            )
            .map_err(|error| DomainError::Upstream(format!("toll schema failed: {error}")))?;
        Ok(())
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
                "SELECT t.osm_id, t.name, t.operator, t.country_code, t.currency, ST_Y(t.geom), ST_X(t.geom),
                        p.class, p.axles, p.amount_cents, p.currency
                 FROM toll_plazas t
                 LEFT JOIN toll_prices p ON p.osm_id = t.osm_id
                 WHERE t.geom && ST_MakeEnvelope($1, $2, $3, $4, 4326)
                 LIMIT 2000",
                &[&min_lon, &min_lat, &max_lon, &max_lat],
            )
            .map_err(|error| DomainError::Upstream(format!("tolls query failed: {error}")))?;
        let mut plazas: std::collections::HashMap<String, TollPlaza> =
            std::collections::HashMap::new();
        for row in rows {
            let osm_id: i64 = row.get(0);
            let id = format!("osm/{osm_id}");
            let plaza = plazas.entry(id.clone()).or_insert_with(|| TollPlaza {
                id,
                name: row
                    .get::<_, Option<String>>(1)
                    .unwrap_or_else(|| "Toll plaza".into()),
                operator: row.get(2),
                lat: row.get(5),
                lon: row.get(6),
                country_code: row
                    .get::<_, Option<String>>(3)
                    .unwrap_or_else(|| "BR".into()),
                currency: row
                    .get::<_, Option<String>>(4)
                    .unwrap_or_else(|| "BRL".into()),
                prices: Vec::new(),
            });
            if let (Some(class), Some(amount), Some(currency)) = (
                row.get::<_, Option<String>>(7),
                row.get::<_, Option<i64>>(9),
                row.get::<_, Option<String>>(10),
            ) {
                let class = match class.as_str() {
                    "motorcycle" => TollClass::Motorcycle,
                    "truck" => TollClass::Truck,
                    "bus" => TollClass::Bus,
                    _ => TollClass::Car,
                };
                plaza.prices.push(TollPrice {
                    class,
                    axles: row.get::<_, Option<i32>>(8).and_then(|value| {
                        if value == 0 {
                            None
                        } else {
                            Some(value as u8)
                        }
                    }),
                    amount_cents: Some(amount as u64),
                    currency,
                });
            }
        }
        Ok(plazas.into_values().collect())
    }

    fn store_price(&self, plaza_id: &str, price: &TollPrice) -> Result<(), DomainError> {
        let osm_id: i64 = plaza_id
            .strip_prefix("osm/")
            .ok_or_else(|| DomainError::Validation("plaza id must be osm/<id>".into()))?
            .parse()
            .map_err(|_| DomainError::Validation("invalid plaza id".into()))?;
        let amount = price
            .amount_cents
            .ok_or_else(|| DomainError::Validation("amount_cents is required".into()))?
            as i64;
        let class = match price.class {
            TollClass::Motorcycle => "motorcycle",
            TollClass::Car => "car",
            TollClass::Truck => "truck",
            TollClass::Bus => "bus",
        };
        let axles = Some(i32::from(price.axles.unwrap_or(0)));
        let mut client = self
            .client
            .lock()
            .map_err(|_| DomainError::Upstream("postgis connection lock poisoned".into()))?;
        client
            .execute(
                "INSERT INTO toll_prices (osm_id, class, axles, amount_cents, currency, updated_ms)
             VALUES ($1,$2,$3,$4,$5,$6)
             ON CONFLICT (osm_id, class, axles) DO UPDATE SET amount_cents = EXCLUDED.amount_cents,
               currency = EXCLUDED.currency, updated_ms = EXCLUDED.updated_ms",
                &[
                    &osm_id,
                    &class,
                    &axles,
                    &amount,
                    &price.currency,
                    &(now_ms() as i64),
                ],
            )
            .map_err(|error| DomainError::Upstream(format!("toll price write failed: {error}")))?;
        Ok(())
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
                "SELECT osm_id, name, power_kw, connectors, ST_Y(geom), ST_X(geom), price_per_unit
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
                    price_per_kwh: row.get::<_, Option<f32>>(6).map(|value| value as f64),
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
                "SELECT osm_id, name, ST_Y(geom), ST_X(geom), price_per_unit FROM amenities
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
                    price_per_liter: row.get::<_, Option<f32>>(4).map(|value| value as f64),
                }
            })
            .collect())
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

pub struct PostgisEnergyPrices {
    client: Mutex<ManuallyDrop<Client>>,
}

impl PostgisEnergyPrices {
    pub fn new(database_url: &str) -> Result<Self, DomainError> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        Ok(Self {
            client: Mutex::new(ManuallyDrop::new(client)),
        })
    }

    pub fn ensure_schema(&self) -> Result<(), DomainError> {
        let mut client = self
            .client
            .lock()
            .map_err(|_| DomainError::Upstream("postgis connection lock poisoned".into()))?;
        client.batch_execute(
            "CREATE TABLE IF NOT EXISTS region_energy_prices (
               region_code text NOT NULL,
               source text NOT NULL,
               price_per_unit double precision NOT NULL,
               currency text NOT NULL,
               updated_ms bigint NOT NULL,
               PRIMARY KEY (region_code, source, currency)
             );
             INSERT INTO region_energy_prices (region_code, source, price_per_unit, currency, updated_ms)
             VALUES
               ('BR','electric',0.75,'BRL',0),
               ('BR','gasoline',5.89,'BRL',0),
               ('BR','ethanol',4.09,'BRL',0),
               ('BR','diesel',6.19,'BRL',0),
               ('BR','cng',4.50,'BRL',0)
             ON CONFLICT DO NOTHING;",
        ).map_err(|error| DomainError::Upstream(format!("energy price schema failed: {error}")))?;
        Ok(())
    }
}

impl pekwaab_domain::ports::EnergyPriceProvider for PostgisEnergyPrices {
    fn prices(
        &self,
        region: &str,
        point: Option<(f64, f64)>,
    ) -> Result<Vec<pekwaab_domain::use_cases::EnergyPrice>, DomainError> {
        use pekwaab_domain::entities::EnergySource;
        let mut client = self
            .client
            .lock()
            .map_err(|_| DomainError::Upstream("postgis connection lock poisoned".into()))?;
        let mut prices: Vec<pekwaab_domain::use_cases::EnergyPrice> = Vec::new();
        if let Some((lat, lon)) = point {
            for (category, sources) in [
                ("charging", vec![EnergySource::Electric]),
                (
                    "fuel",
                    vec![
                        EnergySource::Gasoline,
                        EnergySource::Ethanol,
                        EnergySource::Diesel,
                        EnergySource::Cng,
                    ],
                ),
            ] {
                let row = client
                    .query_opt(
                        "SELECT price_per_unit::double precision, COALESCE(price_currency, 'BRL') FROM amenities
                     WHERE category = $1 AND price_per_unit IS NOT NULL
                     ORDER BY geom <-> ST_SetSRID(ST_MakePoint($2,$3),4326) LIMIT 1",
                        &[&category, &lon, &lat],
                    )
                    .map_err(|error| {
                        DomainError::Upstream(format!("station price query failed: {error}"))
                    })?;
                if let Some(row) = row {
                    let value: f64 = row.get(0);
                    let currency: String = row.get(1);
                    for source in sources {
                        prices.push(pekwaab_domain::use_cases::EnergyPrice {
                            source,
                            price_per_unit: value,
                            currency: currency.clone(),
                            origin: "station".into(),
                        });
                    }
                }
            }
        }
        let rows = client.query(
            "SELECT source, price_per_unit, currency FROM region_energy_prices WHERE region_code = $1",
            &[&region],
        ).map_err(|error| DomainError::Upstream(format!("energy price query failed: {error}")))?;
        for row in rows {
            let source = match row.get::<_, String>(0).as_str() {
                "electric" => EnergySource::Electric,
                "gasoline" => EnergySource::Gasoline,
                "ethanol" => EnergySource::Ethanol,
                "diesel" => EnergySource::Diesel,
                "cng" => EnergySource::Cng,
                _ => continue,
            };
            if !prices.iter().any(|price| price.source == source) {
                prices.push(pekwaab_domain::use_cases::EnergyPrice {
                    source,
                    price_per_unit: row.get(1),
                    currency: row.get(2),
                    origin: "region".into(),
                });
            }
        }
        Ok(prices)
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
