//! Places worth stopping at next to the route (fuel/charging, sleep, food, restroom).

use serde::{Deserialize, Serialize};

use crate::DomainError;

/// What kind of stop an upcoming place is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaceCategory {
    Fuel,
    Charging,
    Lodging,
    Food,
    Restroom,
    PlannedStop,
    Other,
}

/// A candidate returned by a places provider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlaceCandidate {
    pub id: String,
    pub name: String,
    pub category: PlaceCategory,
    pub lat: f64,
    pub lon: f64,
}

impl PlaceCandidate {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.id.trim().is_empty() || self.name.trim().is_empty() {
            return Err(DomainError::Validation(
                "place id and name must not be empty".into(),
            ));
        }
        if !(-90.0..=90.0).contains(&self.lat) || !(-180.0..=180.0).contains(&self.lon) {
            return Err(DomainError::Validation(
                "place coordinates out of range".into(),
            ));
        }
        Ok(())
    }
}

/// A place selected for the driver's next stops, already ordered by distance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpcomingPlace {
    pub id: String,
    pub name: String,
    pub category: PlaceCategory,
    pub lat: f64,
    pub lon: f64,
    /// Distance from the driver along the route, in metres.
    pub distance_m: f64,
    #[serde(default)]
    pub eta_s: Option<f64>,
}
