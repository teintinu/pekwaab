//! A planned route between waypoints.

use serde::{Deserialize, Serialize};

use crate::entities::GeoPoint;
use crate::DomainError;

/// Maneuver at the start of a route step. Clients localize the text from this enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ManeuverKind {
    Depart,
    Turn,
    Continue,
    NewName,
    Merge,
    Fork,
    Roundabout,
    Ramp,
    Arrive,
    Unknown,
}

/// Direction qualifier of a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnModifier {
    Left,
    Right,
    SlightLeft,
    SlightRight,
    SharpLeft,
    SharpRight,
    Straight,
    UTurn,
}

/// One leg of the driving instructions.
///
/// `instruction` is the provider's English sentence, kept for debugging and accessibility; clients
/// should prefer translating `maneuver`/`modifier`/`road_name`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RouteStep {
    pub instruction: String,
    pub maneuver: ManeuverKind,
    #[serde(default)]
    pub modifier: Option<TurnModifier>,
    #[serde(default)]
    pub road_name: Option<String>,
    pub distance_m: f64,
    pub duration_s: f64,
}

impl RouteStep {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.instruction.trim().is_empty() {
            return Err(DomainError::Validation(
                "route step instruction must not be empty".into(),
            ));
        }
        if !self.distance_m.is_finite() || self.distance_m < 0.0 {
            return Err(DomainError::Validation(
                "route step distance must be >= 0".into(),
            ));
        }
        if !self.duration_s.is_finite() || self.duration_s < 0.0 {
            return Err(DomainError::Validation(
                "route step duration must be >= 0".into(),
            ));
        }
        Ok(())
    }
}

/// A drivable route returned by a routing provider.
///
/// `geometry` is the polyline that clients draw and use for offline coverage and energy estimates;
/// it may contain many points even for two waypoints.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Route {
    pub geometry: Vec<GeoPoint>,
    pub distance_m: f64,
    pub duration_s: f64,
    /// Driving instructions, in order. Empty when the provider does not return them.
    #[serde(default)]
    pub steps: Vec<RouteStep>,
}

impl Route {
    /// Validates the polyline and the reported totals.
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.geometry.len() < 2 {
            return Err(DomainError::Validation(
                "route geometry needs at least two points".into(),
            ));
        }
        if !self.distance_m.is_finite() || self.distance_m <= 0.0 {
            return Err(DomainError::Validation(
                "route distance must be positive".into(),
            ));
        }
        if !self.duration_s.is_finite() || self.duration_s <= 0.0 {
            return Err(DomainError::Validation(
                "route duration must be positive".into(),
            ));
        }
        for point in &self.geometry {
            point.validate()?;
        }
        for step in &self.steps {
            step.validate()?;
        }
        Ok(())
    }

    /// Average speed in km/h, useful to sanity-check provider answers.
    pub fn average_speed_kmh(&self) -> f64 {
        if self.duration_s <= 0.0 {
            return 0.0;
        }
        self.distance_m / self.duration_s * 3.6
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route(distance_m: f64, duration_s: f64) -> Route {
        Route {
            geometry: vec![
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
                    timestamp_ms: 0,
                },
            ],
            distance_m,
            duration_s,
            steps: Vec::new(),
        }
    }

    #[test]
    fn accepts_a_normal_route() {
        let value = route(1_100.0, 60.0);
        assert!(value.validate().is_ok());
        assert!((value.average_speed_kmh() - 66.0).abs() < 1.0);
    }

    #[test]
    fn rejects_bad_totals_and_short_geometry() {
        assert!(route(0.0, 60.0).validate().is_err());
        assert!(route(1_000.0, 0.0).validate().is_err());
        let mut short = route(1_000.0, 60.0);
        short.geometry.truncate(1);
        assert!(short.validate().is_err());
    }
}

#[cfg(test)]
mod step_tests {
    use super::*;

    fn step(instruction: &str, distance_m: f64) -> RouteStep {
        RouteStep {
            instruction: instruction.into(),
            maneuver: ManeuverKind::Turn,
            modifier: Some(TurnModifier::Right),
            road_name: Some("Rua A".into()),
            distance_m,
            duration_s: 10.0,
        }
    }

    #[test]
    fn validates_steps() {
        assert!(step("Turn right", 100.0).validate().is_ok());
        assert!(step("", 100.0).validate().is_err());
        assert!(step("Turn right", -1.0).validate().is_err());
    }

    #[test]
    fn route_carries_steps() {
        let mut route = Route {
            geometry: vec![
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
                    timestamp_ms: 0,
                },
            ],
            distance_m: 1000.0,
            duration_s: 60.0,
            steps: vec![step("Turn right", 1000.0)],
        };
        assert!(route.validate().is_ok());
        route.steps[0].instruction = " ".into();
        assert!(route.validate().is_err());
    }
}
