use crate::entities::ChargingStation;
use crate::DomainError;

/// A source of charging stations (Open Charge Map in production, static data in tests).
pub trait ChargingStationProvider: Send + Sync {
    fn stations_bbox(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<ChargingStation>, DomainError>;
}
