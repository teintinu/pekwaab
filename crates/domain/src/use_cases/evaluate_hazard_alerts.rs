//! Decides which reported hazards are worth announcing while driving.

use crate::entities::{
    bearing_delta_deg, haversine_m, initial_bearing_deg, GeoPoint, Hazard, HazardAlert,
};
use crate::DomainError;

/// Default look-ahead distance on urban roads.
pub const DEFAULT_LOOKAHEAD_M: f64 = 800.0;
/// Maximum look-ahead accepted by the use case.
pub const MAX_LOOKAHEAD_M: f64 = 5_000.0;
/// Half-angle of the cone ahead of the driver.
pub const AHEAD_CONE_DEG: f64 = 60.0;
/// At most this many alerts per evaluation.
pub const MAX_ALERTS: usize = 5;

/// Where the driver is and where they are going.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DrivingContext {
    pub position: GeoPoint,
    /// Degrees clockwise from north; `None` when the device reports no heading.
    pub heading_deg: Option<f64>,
    /// Metres per second; `None` when unknown.
    pub speed_mps: Option<f64>,
}

/// Filters hazards to the ones ahead within the look-ahead distance, nearest first.
#[derive(Debug, Default, Clone, Copy)]
pub struct EvaluateHazardAlerts;

impl EvaluateHazardAlerts {
    pub fn execute(
        &self,
        context: DrivingContext,
        now_ms: u64,
        hazards: &[Hazard],
        lookahead_m: f64,
    ) -> Result<Vec<HazardAlert>, DomainError> {
        context.position.validate()?;
        if let Some(heading) = context.heading_deg {
            if !heading.is_finite() || !(0.0..360.0).contains(&heading) {
                return Err(DomainError::Validation(
                    "heading_deg must be in [0, 360)".into(),
                ));
            }
        }
        if !lookahead_m.is_finite() || !(1.0..=MAX_LOOKAHEAD_M).contains(&lookahead_m) {
            return Err(DomainError::Validation(format!(
                "lookahead_m must be in [1, {MAX_LOOKAHEAD_M}]"
            )));
        }
        if let Some(speed) = context.speed_mps {
            if !speed.is_finite() || speed < 0.0 {
                return Err(DomainError::Validation("speed_mps must be >= 0".into()));
            }
        }

        let mut alerts: Vec<HazardAlert> = hazards
            .iter()
            .filter(|hazard| hazard.is_visible(now_ms))
            .filter_map(|hazard| {
                let target = GeoPoint {
                    lat: hazard.lat,
                    lon: hazard.lon,
                    altitude_m: None,
                    timestamp_ms: 0,
                };
                let distance = haversine_m(context.position, target);
                if distance > lookahead_m {
                    return None;
                }
                let bearing = initial_bearing_deg(context.position, target);
                if let Some(heading) = context.heading_deg {
                    if bearing_delta_deg(heading, bearing) > AHEAD_CONE_DEG {
                        return None;
                    }
                }
                let eta_s = context
                    .speed_mps
                    .filter(|speed| *speed > 0.5)
                    .map(|speed| distance / speed);
                Some(HazardAlert {
                    hazard_id: hazard.id.to_string(),
                    kind: hazard.kind,
                    distance_m: distance,
                    bearing_deg: bearing,
                    eta_s,
                })
            })
            .collect();

        alerts.sort_by(|a, b| {
            a.distance_m
                .partial_cmp(&b.distance_m)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        alerts.truncate(MAX_ALERTS);
        Ok(alerts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{Hazard, HazardKind};

    fn point(lat: f64, lon: f64) -> GeoPoint {
        GeoPoint {
            lat,
            lon,
            altitude_m: None,
            timestamp_ms: 0,
        }
    }

    fn hazard(kind: HazardKind, lat: f64, lon: f64, now_ms: u64) -> Hazard {
        Hazard::new(kind, point(lat, lon), now_ms).unwrap()
    }

    fn context(heading: Option<f64>) -> DrivingContext {
        DrivingContext {
            position: point(0.0, 0.0),
            heading_deg: heading,
            speed_mps: Some(10.0),
        }
    }

    #[test]
    fn keeps_hazards_ahead_within_the_lookahead() {
        let now = 1_000;
        let hazards = vec![
            hazard(HazardKind::Pothole, 0.0, 0.002, now), // ~222 m east
            hazard(HazardKind::Accident, 0.0, 0.02, now), // ~2.2 km east, too far
        ];
        let alerts = EvaluateHazardAlerts
            .execute(context(Some(90.0)), now, &hazards, DEFAULT_LOOKAHEAD_M)
            .unwrap();
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].kind, HazardKind::Pothole);
        assert!(alerts[0].eta_s.unwrap() > 20.0);
    }

    #[test]
    fn ignores_hazards_behind_the_driver() {
        let now = 1_000;
        let behind = hazard(HazardKind::Flooding, 0.0, -0.002, now);
        let alerts = EvaluateHazardAlerts
            .execute(context(Some(90.0)), now, &[behind], DEFAULT_LOOKAHEAD_M)
            .unwrap();
        assert!(alerts.is_empty());
    }

    #[test]
    fn without_a_heading_everything_in_range_is_kept_and_sorted() {
        let now = 1_000;
        let hazards = vec![
            hazard(HazardKind::Debris, 0.0, 0.005, now),
            hazard(HazardKind::Pothole, 0.0, 0.001, now),
        ];
        let alerts = EvaluateHazardAlerts
            .execute(context(None), now, &hazards, DEFAULT_LOOKAHEAD_M)
            .unwrap();
        assert_eq!(alerts.len(), 2);
        assert!(alerts[0].distance_m < alerts[1].distance_m);
    }

    #[test]
    fn skips_expired_hazards_and_limits_results() {
        let now = 1_000;
        let mut expired = hazard(HazardKind::Accident, 0.0, 0.001, 0);
        expired.expires_at_ms = 500;
        let many: Vec<Hazard> = (1..=8)
            .map(|index| hazard(HazardKind::Pothole, 0.0, 0.0001 * index as f64, now))
            .collect();
        let mut all = many;
        all.push(expired);
        let alerts = EvaluateHazardAlerts
            .execute(context(None), now, &all, DEFAULT_LOOKAHEAD_M)
            .unwrap();
        assert_eq!(alerts.len(), MAX_ALERTS);
        assert!(alerts.iter().all(|alert| alert.kind == HazardKind::Pothole));
    }

    #[test]
    fn rejects_invalid_inputs() {
        let now = 1_000;
        let hazard = hazard(HazardKind::Pothole, 0.0, 0.001, now);
        let bad_heading = DrivingContext {
            heading_deg: Some(400.0),
            ..context(None)
        };
        assert!(EvaluateHazardAlerts
            .execute(bad_heading, now, std::slice::from_ref(&hazard), 800.0)
            .is_err());
        assert!(EvaluateHazardAlerts
            .execute(context(None), now, &[hazard], 0.0)
            .is_err());
    }

    #[test]
    fn bearing_wraps_across_north() {
        let now = 1_000;
        // Hazard to the north-west, driver heading 350 degrees: within the 60 degree cone.
        let hazard = hazard(HazardKind::Animal, 0.001, -0.0002, now);
        let alerts = EvaluateHazardAlerts
            .execute(context(Some(350.0)), now, &[hazard], DEFAULT_LOOKAHEAD_M)
            .unwrap();
        assert_eq!(alerts.len(), 1);
    }
}
