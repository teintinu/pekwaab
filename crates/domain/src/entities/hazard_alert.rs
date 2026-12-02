//! Alerts for hazards ahead of the driver.

use serde::{Deserialize, Serialize};

use crate::entities::HazardKind;

/// A hazard worth announcing to the driver, already filtered by direction and distance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HazardAlert {
    pub hazard_id: String,
    pub kind: HazardKind,
    pub distance_m: f64,
    /// Bearing from the driver to the hazard, degrees clockwise from north.
    pub bearing_deg: f64,
    /// Estimated seconds to reach the hazard at the current speed, when known.
    #[serde(default)]
    pub eta_s: Option<f64>,
}
