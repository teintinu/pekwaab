//! Fuel stations used by combustion/hybrid planning.
use crate::DomainError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FuelStation {
    pub id: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub price_per_liter: Option<f64>,
}

impl FuelStation {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.id.trim().is_empty() {
            return Err(DomainError::Validation(
                "fuel station id must not be empty".into(),
            ));
        }
        if !(-90.0..=90.0).contains(&self.lat) || !(-180.0..=180.0).contains(&self.lon) {
            return Err(DomainError::Validation(
                "fuel station coordinates out of range".into(),
            ));
        }
        Ok(())
    }
}
