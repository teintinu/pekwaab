//! Toll plaza source (self-hosted database or a paid provider adapter).

use crate::entities::TollPlaza;
use crate::DomainError;

pub trait TollProvider: Send + Sync {
    fn plazas(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<TollPlaza>, DomainError>;
}

/// Used when no toll source is configured (dev/offline); the estimate is simply empty.
pub struct NoTolls;

impl TollProvider for NoTolls {
    fn plazas(&self, _: f64, _: f64, _: f64, _: f64) -> Result<Vec<TollPlaza>, DomainError> {
        Ok(Vec::new())
    }
}
