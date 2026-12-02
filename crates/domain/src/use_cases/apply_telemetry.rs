//! Applies OBD-II telemetry to the current vehicle profile.

use crate::entities::{Obd2Telemetry, VehicleKind, VehicleProfile};
use crate::DomainError;

/// Merges a telemetry sample into the profile.
///
/// Only fields the profile can represent are applied: state of charge (when the car reports it) and
/// VIN-based identity are ignored for now. Speed is transient and belongs to the trip, not the profile.
pub struct ApplyTelemetry;

impl ApplyTelemetry {
    pub fn execute(
        &self,
        profile: &mut VehicleProfile,
        telemetry: &Obd2Telemetry,
    ) -> Result<(), DomainError> {
        if let Some(soc) = telemetry.soc_percent {
            if !(0.0..=100.0).contains(&soc) {
                return Err(DomainError::Validation("telemetry SoC out of range".into()));
            }
            if matches!(profile.kind, VehicleKind::Electric | VehicleKind::Hybrid) {
                profile.soc_percent = Some(soc);
            }
        }
        profile.validate()
    }
}
