//! Estimates battery energy and fuel for a sequence of positions.

use crate::entities::{
    segment_distance_m, segment_grade, EnergyBreakdown, EnergyEstimate, GeoPoint, TripTracker,
    VehicleKind, VehicleProfile,
};
use crate::DomainError;

/// Physical constants used by the model. They are deliberately explicit: the specification is the
/// formula, not a magic number.
pub const AIR_DENSITY_KG_M3: f64 = 1.225;
pub const GRAVITY_M_S2: f64 = 9.81;
pub const ROLLING_RESISTANCE: f64 = 0.010;
pub const DRIVETRAIN_EFFICIENCY: f64 = 0.88;
pub const AUX_POWER_W: f64 = 300.0;
pub const PETROL_KWH_PER_LITER: f64 = 8.9;
pub const ENGINE_EFFICIENCY: f64 = 0.28;
pub const RECUPERATION_EFFICIENCY: f64 = 0.60;
const MIN_SPEED_MPS: f64 = 0.5;
const MAX_SPEED_MPS: f64 = 60.0;

/// Computes energy for the current vehicle over the given points.
///
/// The estimate uses a longitudinal road-load model:
///
/// ```text
/// F_roll  = m * g * Crr * cos(grade)
/// F_grade = m * g * sin(grade)
/// F_aero  = 0.5 * rho * CdA * v^2
/// E_wheel = (F_roll + F_grade + F_aero) * distance
/// E_batt  = E_wheel / eta_drivetrain + aux * dt        (E_wheel >= 0)
/// E_batt  = E_wheel * eta_recuperation + aux * dt      (E_wheel < 0, electric only)
/// fuel_l  = E_wheel / (eta_engine * kWh_per_liter) + aux energy
/// ```
///
/// `grade` comes from consecutive altitudes, which is why altitude is not optional for correctness:
/// when it is missing the grade term is zero and the estimate is flat-road only.
#[derive(Debug, Default, Clone, Copy)]
pub struct EstimateEnergy;

impl EstimateEnergy {
    pub fn execute(
        &self,
        vehicle: &VehicleProfile,
        points: &[GeoPoint],
    ) -> Result<EnergyEstimate, DomainError> {
        vehicle.validate()?;
        if points.len() < 2 {
            return Err(DomainError::Validation(
                "at least two points are required".into(),
            ));
        }

        let mut tracker = TripTracker::new();
        for point in points {
            tracker.add(*point)?;
        }

        let mut breakdown = EnergyBreakdown::default();
        let mut wheel_j_total = 0.0;
        let mut aux_wh_total = 0.0;
        let mut duration_s = 0.0;

        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let distance_m = segment_distance_m(a, b);
            if distance_m < 0.5 {
                continue;
            }
            let dt_s = (b.timestamp_ms.saturating_sub(a.timestamp_ms)) as f64 / 1000.0;
            if dt_s <= 0.0 {
                continue;
            }
            duration_s += dt_s;
            let speed = (distance_m / dt_s).clamp(MIN_SPEED_MPS, MAX_SPEED_MPS);
            let grade = segment_grade(a, b);
            let angle = grade.atan();

            let f_roll = vehicle.mass_kg * GRAVITY_M_S2 * ROLLING_RESISTANCE * angle.cos();
            let f_grade = vehicle.mass_kg * GRAVITY_M_S2 * angle.sin();
            let f_aero = 0.5 * AIR_DENSITY_KG_M3 * vehicle.drag_area * speed * speed;

            breakdown.rolling_wh += f_roll * distance_m / 3600.0;
            breakdown.grade_wh += f_grade * distance_m / 3600.0;
            breakdown.aero_wh += f_aero * distance_m / 3600.0;
            wheel_j_total += (f_roll + f_grade + f_aero) * distance_m;
            aux_wh_total += AUX_POWER_W * dt_s / 3600.0;
        }

        breakdown.aux_wh = aux_wh_total;
        let summary = tracker.summary();

        let (energy_wh, fuel_liters) = match vehicle.kind {
            VehicleKind::Electric => {
                let wheel_wh = wheel_j_total / 3600.0;
                let battery_wh = if wheel_wh >= 0.0 {
                    wheel_wh / DRIVETRAIN_EFFICIENCY
                } else {
                    wheel_wh * RECUPERATION_EFFICIENCY
                };
                (Some(battery_wh + aux_wh_total), None)
            }
            VehicleKind::Combustion => {
                let wheel_kwh = wheel_j_total.max(0.0) / 3_600_000.0;
                let traction_liters = wheel_kwh / (ENGINE_EFFICIENCY * PETROL_KWH_PER_LITER);
                let aux_liters =
                    (aux_wh_total / 1000.0) / (ENGINE_EFFICIENCY * PETROL_KWH_PER_LITER);
                (None, Some(traction_liters + aux_liters))
            }
            // v0.0.1 treats a hybrid as a combustion car (fuel is what the driver buys).
            VehicleKind::Hybrid => {
                let wheel_kwh = wheel_j_total.max(0.0) / 3_600_000.0;
                let traction_liters = wheel_kwh / (ENGINE_EFFICIENCY * PETROL_KWH_PER_LITER);
                let aux_liters =
                    (aux_wh_total / 1000.0) / (ENGINE_EFFICIENCY * PETROL_KWH_PER_LITER);
                (None, Some(traction_liters + aux_liters))
            }
        };

        let soc_after_percent = match (vehicle.remaining_kwh(), energy_wh) {
            (Some(remaining_kwh), Some(used_wh)) => {
                let after = remaining_kwh * 1000.0 - used_wh;
                Some((after / vehicle.battery_kwh_usable.unwrap_or(1.0) / 10.0).clamp(0.0, 100.0))
            }
            _ => None,
        };

        Ok(EnergyEstimate {
            distance_m: summary.distance_m,
            duration_s,
            average_speed_kmh: if duration_s > 0.0 {
                summary.distance_m / duration_s * 3.6
            } else {
                0.0
            },
            energy_wh,
            fuel_liters,
            breakdown,
            altitude_gain_m: summary.altitude_gain_m,
            soc_after_percent,
            trip: summary,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(lat: f64, altitude_m: f64, timestamp_ms: u64) -> GeoPoint {
        GeoPoint {
            lat,
            lon: 0.0,
            altitude_m: Some(altitude_m),
            timestamp_ms,
        }
    }

    fn flat_route(climb_m: f64) -> Vec<GeoPoint> {
        // ~1.1 km per 0.01 degree of latitude, 60 s per segment (about 66 km/h).
        vec![
            point(0.00, 100.0, 0),
            point(0.005, 100.0 + climb_m / 2.0, 30_000),
            point(0.010, 100.0 + climb_m, 60_000),
        ]
    }

    #[test]
    fn electric_energy_is_positive_and_soc_drops() {
        let vehicle = VehicleProfile {
            soc_percent: Some(80.0),
            ..Default::default()
        };
        let estimate = EstimateEnergy.execute(&vehicle, &flat_route(0.0)).unwrap();
        let energy = estimate.energy_wh.expect("electric energy");
        assert!(energy > 50.0, "got {energy}");
        assert!(estimate.soc_after_percent.unwrap() < 80.0);
        assert!(estimate.fuel_liters.is_none());
    }

    #[test]
    fn climbing_costs_more_than_flat() {
        let vehicle = VehicleProfile::default();
        let flat = EstimateEnergy.execute(&vehicle, &flat_route(0.0)).unwrap();
        let climb = EstimateEnergy
            .execute(&vehicle, &flat_route(100.0))
            .unwrap();
        let flat_energy = flat.energy_wh.unwrap();
        let climb_energy = climb.energy_wh.unwrap();
        assert!(
            climb_energy > flat_energy,
            "climb {climb_energy} vs flat {flat_energy}"
        );
        // 100 m of climb for 1900 kg is ~518 Wh of potential energy before drivetrain losses.
        assert!(climb_energy - flat_energy > 400.0);
        assert_eq!(climb.altitude_gain_m, 100.0);
    }

    #[test]
    fn combustion_reports_liters() {
        let vehicle = VehicleProfile {
            kind: VehicleKind::Combustion,
            fuel_l_per_100km: Some(7.0),
            tank_liters: Some(50.0),
            battery_kwh_usable: None,
            reference_consumption_wh_per_km: None,
            ..Default::default()
        };
        let estimate = EstimateEnergy.execute(&vehicle, &flat_route(0.0)).unwrap();
        let liters = estimate.fuel_liters.expect("fuel");
        assert!(liters > 0.0);
        assert!(estimate.energy_wh.is_none());
    }

    #[test]
    fn missing_altitude_means_flat_grade() {
        let vehicle = VehicleProfile::default();
        let route: Vec<GeoPoint> = vec![
            GeoPoint {
                lat: 0.0,
                lon: 0.0,
                altitude_m: None,
                timestamp_ms: 0,
            },
            GeoPoint {
                lat: 0.01,
                lon: 0.0,
                altitude_m: None,
                timestamp_ms: 60_000,
            },
        ];
        let estimate = EstimateEnergy.execute(&vehicle, &route).unwrap();
        assert_eq!(estimate.altitude_gain_m, 0.0);
        assert_eq!(estimate.breakdown.grade_wh, 0.0);
    }

    #[test]
    fn requires_two_points() {
        assert!(EstimateEnergy
            .execute(&VehicleProfile::default(), &[])
            .is_err());
    }
}
