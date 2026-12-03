use crate::entities::FuelStation;
use crate::DomainError;

pub trait FuelStationProvider: Send + Sync {
    fn stations_bbox(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<FuelStation>, DomainError>;
}

pub struct NoFuelStations;
impl FuelStationProvider for NoFuelStations {
    fn stations_bbox(
        &self,
        _: f64,
        _: f64,
        _: f64,
        _: f64,
    ) -> Result<Vec<FuelStation>, DomainError> {
        Ok(Vec::new())
    }
}
