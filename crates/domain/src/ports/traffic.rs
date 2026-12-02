use crate::entities::TrafficIncident;
use crate::DomainError;

/// A traffic data source (TomTom, HERE, a self-hosted aggregator or static demo data).
pub trait TrafficProvider: Send + Sync {
    fn incidents_bbox(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<TrafficIncident>, DomainError>;
}
