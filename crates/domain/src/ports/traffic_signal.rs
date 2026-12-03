use crate::entities::TrafficSignal;
use crate::DomainError;

pub trait TrafficSignalProvider: Send + Sync {
    fn signals(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<TrafficSignal>, DomainError>;
}

pub struct NoTrafficSignals;

impl TrafficSignalProvider for NoTrafficSignals {
    fn signals(&self, _: f64, _: f64, _: f64, _: f64) -> Result<Vec<TrafficSignal>, DomainError> {
        Ok(Vec::new())
    }
}
