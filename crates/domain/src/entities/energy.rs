//! Results of an energy estimate.

use serde::{Deserialize, Serialize};

use crate::entities::TripSummary;

/// Per-phenomenon energy split, in watt-hours. `grade_wh` is negative on descents.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EnergyBreakdown {
    pub rolling_wh: f64,
    pub aero_wh: f64,
    pub grade_wh: f64,
    pub aux_wh: f64,
}

/// Energy needed for a sequence of points, for the current vehicle profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnergyEstimate {
    pub distance_m: f64,
    pub duration_s: f64,
    pub average_speed_kmh: f64,
    /// Battery energy drawn, Wh (electric and hybrid).
    pub energy_wh: Option<f64>,
    /// Fuel burned, litres (combustion and hybrid).
    pub fuel_liters: Option<f64>,
    pub breakdown: EnergyBreakdown,
    pub altitude_gain_m: f64,
    /// Estimated state of charge after the trip, 0..=100 (electric and hybrid).
    pub soc_after_percent: Option<f64>,
    pub trip: TripSummary,
}
