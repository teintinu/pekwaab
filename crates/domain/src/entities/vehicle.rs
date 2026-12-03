//! The vehicle profile and its physical parameters.

use serde::{Deserialize, Serialize};

use crate::entities::ConnectorType;
use crate::DomainError;

/// Powertrain family. Hybrids are planned as combustion with an electric assist for v0.0.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VehicleKind {
    Electric,
    Combustion,
    Hybrid,
}

/// Energy source fitted to the vehicle; several may coexist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnergySource {
    Electric,
    Gasoline,
    Ethanol,
    Diesel,
    Cng,
}

/// Current level of one energy source, in percent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnergyState {
    pub source: EnergySource,
    pub percent: f64,
}

/// Average consumption for one energy source, in its natural unit per 100 km.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnergyConsumption {
    pub source: EnergySource,
    pub value_per_100km: f64,
}

/// What the planner needs to know about the car.
///
/// Defaults follow a mid-size car; every field is validated by [`VehicleProfile::validate`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VehicleProfile {
    pub kind: VehicleKind,
    /// Usable battery capacity in kWh (electric and hybrid).
    #[serde(default)]
    pub battery_kwh_usable: Option<f64>,
    /// Reference consumption at mixed speed, Wh/km (electric and hybrid).
    #[serde(default)]
    pub reference_consumption_wh_per_km: Option<f64>,
    /// Reference fuel consumption, litres per 100 km (combustion and hybrid).
    #[serde(default)]
    pub fuel_l_per_100km: Option<f64>,
    /// Tank capacity in litres (combustion and hybrid).
    #[serde(default)]
    pub tank_liters: Option<f64>,
    /// Kerb mass in kg.
    #[serde(default = "default_mass")]
    pub mass_kg: f64,
    /// Drag area (Cd * A) in m².
    #[serde(default = "default_drag_area")]
    pub drag_area: f64,
    /// Current state of charge, 0..=100 (electric and hybrid).
    #[serde(default)]
    pub soc_percent: Option<f64>,
    #[serde(default)]
    pub energy_sources: Vec<EnergySource>,
    #[serde(default)]
    pub tank_percent: Option<f64>,
    /// Fastest connector the car can use.
    #[serde(default)]
    pub connector: Option<ConnectorType>,
    /// All connectors the car can use; preferred over the legacy single `connector`.
    #[serde(default)]
    pub connectors: Vec<ConnectorType>,
    #[serde(default)]
    pub consumption_per_source: Vec<EnergyConsumption>,
    #[serde(default)]
    pub energy_state_per_source: Vec<EnergyState>,
    /// Maximum power accepted by the car, kW.
    #[serde(default)]
    pub max_charge_power_kw: Option<f64>,
}

fn default_mass() -> f64 {
    1900.0
}

fn default_drag_area() -> f64 {
    0.62
}

impl Default for VehicleProfile {
    fn default() -> Self {
        Self {
            kind: VehicleKind::Electric,
            battery_kwh_usable: Some(60.0),
            reference_consumption_wh_per_km: Some(160.0),
            fuel_l_per_100km: None,
            tank_liters: None,
            mass_kg: default_mass(),
            drag_area: default_drag_area(),
            soc_percent: Some(80.0),
            energy_sources: vec![EnergySource::Electric],
            tank_percent: None,
            connector: None,
            connectors: Vec::new(),
            consumption_per_source: Vec::new(),
            energy_state_per_source: Vec::new(),
            max_charge_power_kw: None,
        }
    }
}

impl VehicleProfile {
    /// Validates the profile and the parameters required by its powertrain.
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.mass_kg <= 0.0 || self.mass_kg > 10_000.0 {
            return Err(DomainError::Validation(
                "mass_kg must be in (0, 10000]".into(),
            ));
        }
        if self.drag_area <= 0.0 || self.drag_area > 10.0 {
            return Err(DomainError::Validation(
                "drag_area must be in (0, 10]".into(),
            ));
        }
        for state in &self.energy_state_per_source {
            if !state.percent.is_finite() || !(0.0..=100.0).contains(&state.percent) {
                return Err(DomainError::Validation(
                    "energy state must be between 0 and 100".into(),
                ));
            }
        }
        for consumption in &self.consumption_per_source {
            if !consumption.value_per_100km.is_finite() || consumption.value_per_100km <= 0.0 {
                return Err(DomainError::Validation(
                    "energy consumption must be positive".into(),
                ));
            }
        }
        if let Some(power) = self.max_charge_power_kw {
            if !(0.0..=1000.0).contains(&power) {
                return Err(DomainError::Validation(
                    "max_charge_power_kw must be in (0, 1000]".into(),
                ));
            }
        }
        if let Some(tank) = self.tank_percent {
            if !(0.0..=100.0).contains(&tank) {
                return Err(DomainError::Validation(
                    "tank_percent must be in [0, 100]".into(),
                ));
            }
        }
        if let Some(soc) = self.soc_percent {
            if !(0.0..=100.0).contains(&soc) {
                return Err(DomainError::Validation(
                    "soc_percent must be in [0, 100]".into(),
                ));
            }
        }
        match self.kind {
            VehicleKind::Electric => {
                require_positive(self.battery_kwh_usable, "battery_kwh_usable")?;
                require_positive(
                    self.reference_consumption_wh_per_km,
                    "reference_consumption_wh_per_km",
                )?;
            }
            VehicleKind::Combustion => {
                require_positive(self.fuel_l_per_100km, "fuel_l_per_100km")?;
                require_positive(self.tank_liters, "tank_liters")?;
            }
            VehicleKind::Hybrid => {
                require_positive(self.fuel_l_per_100km, "fuel_l_per_100km")?;
            }
        }
        Ok(())
    }

    /// Remaining battery energy in kWh for the current state of charge.
    pub fn remaining_kwh(&self) -> Option<f64> {
        Some(self.battery_kwh_usable? * self.soc_percent? / 100.0)
    }
}

fn require_positive(value: Option<f64>, name: &str) -> Result<(), DomainError> {
    match value {
        Some(v) if v > 0.0 => Ok(()),
        _ => Err(DomainError::Validation(format!(
            "{name} must be > 0 for this powertrain"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_profile_is_valid() {
        assert!(VehicleProfile::default().validate().is_ok());
    }

    #[test]
    fn electric_requires_battery() {
        let profile = VehicleProfile {
            battery_kwh_usable: None,
            ..Default::default()
        };
        assert!(profile.validate().is_err());
    }

    #[test]
    fn combustion_requires_tank() {
        let profile = VehicleProfile {
            kind: VehicleKind::Combustion,
            fuel_l_per_100km: Some(7.0),
            tank_liters: None,
            ..Default::default()
        };
        assert!(profile.validate().is_err());
    }

    #[test]
    fn remaining_energy_uses_state_of_charge() {
        let profile = VehicleProfile {
            soc_percent: Some(50.0),
            ..Default::default()
        };
        assert_eq!(profile.remaining_kwh(), Some(30.0));
    }
}
