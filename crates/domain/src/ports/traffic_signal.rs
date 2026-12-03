use crate::entities::{TrafficSignal, TrafficSignalStatus};
use crate::DomainError;

pub trait TrafficSignalProvider: Send + Sync {
    fn signals(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<TrafficSignal>, DomainError>;

    fn statuses(&self, _ids: &[String]) -> Result<Vec<TrafficSignalStatus>, DomainError> {
        Ok(Vec::new())
    }

    fn update_status(&self, _status: &TrafficSignalStatus) -> Result<(), DomainError> {
        Err(DomainError::Validation(
            "traffic signal status is read-only".into(),
        ))
    }
}

pub struct NoTrafficSignals;

impl TrafficSignalProvider for NoTrafficSignals {
    fn signals(&self, _: f64, _: f64, _: f64, _: f64) -> Result<Vec<TrafficSignal>, DomainError> {
        Ok(Vec::new())
    }
}
