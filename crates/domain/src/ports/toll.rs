//! Toll plaza source (self-hosted database or a paid provider adapter).

use crate::entities::{TollPlaza, TollPrice};
use crate::DomainError;

pub trait TollProvider: Send + Sync {
    fn plazas(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<TollPlaza>, DomainError>;

    /// Stores an operator/user supplied price row for one plaza.
    fn store_price(&self, _plaza_id: &str, _price: &TollPrice) -> Result<(), DomainError> {
        Err(DomainError::Validation(
            "toll price updates are not supported by this provider".into(),
        ))
    }
}

/// Used when no toll source is configured (dev/offline); the estimate is simply empty.
pub struct NoTolls;

impl TollProvider for NoTolls {
    fn plazas(&self, _: f64, _: f64, _: f64, _: f64) -> Result<Vec<TollPlaza>, DomainError> {
        Ok(Vec::new())
    }
}
