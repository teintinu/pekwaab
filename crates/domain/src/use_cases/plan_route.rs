//! Plans a route between waypoints.

use crate::entities::{GeoPoint, Route};
use crate::ports::RoutingProvider;
use crate::DomainError;

/// Maximum number of waypoints accepted by the v0.0.1 planner.
pub const MAX_WAYPOINTS: usize = 25;

pub struct PlanRoute<'a> {
    pub routing: &'a dyn RoutingProvider,
}

impl PlanRoute<'_> {
    /// Validates the request, delegates to the provider and validates the answer.
    ///
    /// The domain owns the invariants (waypoint count, coordinates, positive totals); the provider owns
    /// the graph and the road network.
    pub fn execute(&self, waypoints: &[GeoPoint]) -> Result<Route, DomainError> {
        if waypoints.len() < 2 {
            return Err(DomainError::Validation(
                "at least two waypoints are required".into(),
            ));
        }
        if waypoints.len() > MAX_WAYPOINTS {
            return Err(DomainError::Validation(format!(
                "at most {MAX_WAYPOINTS} waypoints are supported"
            )));
        }
        for waypoint in waypoints {
            waypoint.validate()?;
        }
        let route = self.routing.route(waypoints)?;
        route.validate()?;
        Ok(route)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake;

    impl RoutingProvider for Fake {
        fn route(&self, _waypoints: &[GeoPoint]) -> Result<Route, DomainError> {
            Ok(Route {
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
                distance_m: 1_100.0,
                duration_s: 60.0,
                steps: Vec::new(),
            })
        }
    }

    struct Broken;

    impl RoutingProvider for Broken {
        fn route(&self, _waypoints: &[GeoPoint]) -> Result<Route, DomainError> {
            Ok(Route {
                geometry: vec![],
                distance_m: 0.0,
                duration_s: 0.0,
                steps: Vec::new(),
            })
        }
    }

    fn point(lat: f64) -> GeoPoint {
        GeoPoint {
            lat,
            lon: 0.0,
            altitude_m: None,
            timestamp_ms: 0,
        }
    }

    #[test]
    fn plans_between_waypoints() {
        let provider = Fake;
        let route = PlanRoute { routing: &provider }
            .execute(&[point(0.0), point(0.01)])
            .unwrap();
        assert!(route.distance_m > 0.0);
    }

    #[test]
    fn rejects_short_requests() {
        let provider = Fake;
        assert!(PlanRoute { routing: &provider }
            .execute(&[point(0.0)])
            .is_err());
    }

    #[test]
    fn rejects_too_many_waypoints() {
        let provider = Fake;
        let waypoints: Vec<GeoPoint> = (0..=MAX_WAYPOINTS)
            .map(|i| point(i as f64 * 0.001))
            .collect();
        assert!(PlanRoute { routing: &provider }
            .execute(&waypoints)
            .is_err());
    }

    #[test]
    fn rejects_broken_provider_answers() {
        let provider = Broken;
        assert!(PlanRoute { routing: &provider }
            .execute(&[point(0.0), point(0.01)])
            .is_err());
    }
}
