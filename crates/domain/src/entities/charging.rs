//! Charging infrastructure.

use serde::{Deserialize, Serialize};

use crate::entities::GeoPoint;

/// Connector standards we understand today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectorType {
    Type2,
    Ccs2,
    Chademo,
    Nacs,
    Schuko,
}

/// A charging station relevant for planning.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChargingStation {
    pub id: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    /// Maximum power of the fastest connector, kW.
    pub power_kw: f64,
    pub connectors: Vec<ConnectorType>,
    #[serde(default)]
    pub price_per_kwh: Option<f64>,
    #[serde(default)]
    pub available: Option<u32>,
    #[serde(default)]
    pub total: Option<u32>,
}

impl ChargingStation {
    pub fn point(&self) -> GeoPoint {
        GeoPoint {
            lat: self.lat,
            lon: self.lon,
            altitude_m: None,
            timestamp_ms: 0,
        }
    }

    /// Estimated minutes to add `energy_kwh` at this station, assuming 85% of the peak power on
    /// average (a conservative approximation of the charging curve for v0.0.1).
    pub fn minutes_for_with_limit(&self, energy_kwh: f64, max_power_kw: f64) -> Option<f64> {
        let power = self.power_kw.min(max_power_kw);
        if power <= 0.0 || energy_kwh <= 0.0 {
            return None;
        }
        Some(energy_kwh / (power * 0.85) * 60.0)
    }

    pub fn minutes_for(&self, energy_kwh: f64) -> Option<f64> {
        if self.power_kw <= 0.0 || energy_kwh <= 0.0 {
            return None;
        }
        let average_kw = self.power_kw * 0.85;
        Some(energy_kwh / average_kw * 60.0)
    }
}
