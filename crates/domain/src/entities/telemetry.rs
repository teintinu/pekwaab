//! Vehicle telemetry as delivered by OBD-II or a car API.

use serde::{Deserialize, Serialize};

/// One decoded telemetry sample.
///
/// Electric state of charge is **not** a standard OBD-II PID; when `soc_percent` is present it came
/// from a manufacturer-specific PID, a telematics API or the user.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Obd2Telemetry {
    pub speed_kmh: Option<f64>,
    pub rpm: Option<f64>,
    pub coolant_c: Option<f64>,
    pub fuel_percent: Option<f64>,
    pub soc_percent: Option<f64>,
    pub voltage: Option<f64>,
    pub vin: Option<String>,
    #[serde(default)]
    pub dtcs: Vec<String>,
}
