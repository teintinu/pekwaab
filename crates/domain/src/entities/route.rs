//! A planned route between waypoints.

use serde::{Deserialize, Serialize};

use crate::entities::GeoPoint;
use crate::DomainError;

/// A drivable route returned by a routing provider.
///
/// `geometry` is the polyline that clients draw and use for offline coverage and energy estimates;
/// it may contain many points even for two waypoints.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Route {
    pub geometry: Vec<GeoPoint>,
    pub distance_m: f64,
    pub duration_s: f64,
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
