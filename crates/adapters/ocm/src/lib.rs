//! Mobility data adapters: charging stations and traffic incidents.
//!
//! v0.0.1 ships a small static dataset so the whole stack works offline. The Open Charge Map HTTP
//! client is the next adapter in this crate; the domain only knows the
//! [`pekwaab_domain::ports::ChargingStationProvider`] port, so no business rule changes.

use pekwaab_domain::entities::{ChargingStation, ConnectorType};
use pekwaab_domain::ports::ChargingStationProvider;
use pekwaab_domain::DomainError;

mod traffic;
pub use traffic::StaticTraffic;

/// Static stations around São Paulo and Rio for demos and tests.
pub struct StaticStations {
    stations: Vec<ChargingStation>,
}

impl Default for StaticStations {
    fn default() -> Self {
        Self::new()
    }
}

impl StaticStations {
    pub fn new() -> Self {
        let station =
            |id: &str, name: &str, lat: f64, lon: f64, power_kw: f64, price: f64| ChargingStation {
                id: id.into(),
                name: name.into(),
                lat,
                lon,
                power_kw,
                connectors: vec![ConnectorType::Ccs2, ConnectorType::Type2],
                price_per_kwh: Some(price),
                available: Some(2),
                total: Some(4),
            };
        Self {
            stations: vec![
                station(
                    "sp-1",
                    "Recarga Paulista 150 kW",
                    -23.5614,
                    -46.6559,
                    150.0,
                    1.39,
                ),
                station(
                    "sp-2",
                    "Rodovia Anhanguera 50 kW",
                    -23.4355,
                    -46.8345,
                    50.0,
                    1.29,
                ),
                station("sp-3", "Interior 100 kW", -22.9056, -47.0608, 100.0, 1.49),
                station("rj-1", "Rio Centro 150 kW", -22.9068, -43.1729, 150.0, 1.59),
            ],
        }
    }

    /// Adds a station at runtime (used by tests and, later, by the OCM sync).
    pub fn push(&mut self, station: ChargingStation) {
        self.stations.push(station);
    }
}

impl ChargingStationProvider for StaticStations {
    fn stations_bbox(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<ChargingStation>, DomainError> {
        Ok(self
            .stations
            .iter()
            .filter(|station| {
                (min_lat..=max_lat).contains(&station.lat)
                    && (min_lon..=max_lon).contains(&station.lon)
            })
            .cloned()
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_by_bbox() {
        let provider = StaticStations::new();
        let sao_paulo = provider.stations_bbox(-24.0, -47.2, -22.5, -46.0).unwrap();
        assert_eq!(sao_paulo.len(), 3);
        let empty = provider.stations_bbox(0.0, 0.0, 1.0, 1.0).unwrap();
        assert!(empty.is_empty());
    }
}
