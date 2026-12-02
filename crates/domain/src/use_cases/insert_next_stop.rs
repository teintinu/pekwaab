//! Inserts a place as the next stop of an existing route without discarding the rest.

use crate::entities::{haversine_m, GeoPoint};
use crate::DomainError;

pub const MIN_ROUTE_WAYPOINTS: usize = 2;
pub const MAX_ROUTE_WAYPOINTS: usize = 25;
const DUPLICATE_M: f64 = 5.0;

#[derive(Debug, Default, Clone, Copy)]
pub struct InsertNextStop;

impl InsertNextStop {
    /// Returns a new waypoint list with `stop` placed right after the origin.
    ///
    /// A stop already on the route (within 5 m) is not inserted twice, so tapping the same place is
    /// idempotent. The original waypoints are preserved, which is what "add a stop without removing
    /// the route" means for the routing provider.
    pub fn execute(
        &self,
        waypoints: &[GeoPoint],
        stop: GeoPoint,
    ) -> Result<Vec<GeoPoint>, DomainError> {
        if !(MIN_ROUTE_WAYPOINTS..=MAX_ROUTE_WAYPOINTS).contains(&waypoints.len()) {
            return Err(DomainError::Validation(format!(
                "route needs {MIN_ROUTE_WAYPOINTS}..={MAX_ROUTE_WAYPOINTS} waypoints"
            )));
        }
        stop.validate()?;
        if waypoints
            .iter()
            .any(|point| haversine_m(*point, stop) <= DUPLICATE_M)
        {
            return Ok(waypoints.to_vec());
        }
        if waypoints.len() >= MAX_ROUTE_WAYPOINTS {
            return Err(DomainError::Validation(format!(
                "route already has the maximum of {MAX_ROUTE_WAYPOINTS} waypoints"
            )));
        }
        let mut updated = waypoints.to_vec();
        updated.insert(1, stop);
        Ok(updated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(lat: f64, lon: f64) -> GeoPoint {
        GeoPoint {
            lat,
            lon,
            altitude_m: None,
            timestamp_ms: 0,
        }
    }

    #[test]
    fn inserts_after_the_origin() {
        let waypoints = vec![point(0.0, 0.0), point(0.0, 0.1)];
        let updated = InsertNextStop
            .execute(&waypoints, point(0.0, 0.02))
            .unwrap();
        assert_eq!(updated.len(), 3);
        assert_eq!(updated[1].lon, 0.02);
        assert_eq!(updated[2].lon, 0.1);
    }

    #[test]
    fn ignores_a_stop_already_on_the_route() {
        let waypoints = vec![point(0.0, 0.0), point(0.0, 0.1)];
        let updated = InsertNextStop.execute(&waypoints, point(0.0, 0.1)).unwrap();
        assert_eq!(updated.len(), 2);
    }

    #[test]
    fn rejects_invalid_routes() {
        let waypoints = vec![point(0.0, 0.0), point(0.0, 0.1)];
        assert!(InsertNextStop
            .execute(&waypoints, point(91.0, 0.0))
            .is_err());
        assert!(InsertNextStop
            .execute(&[point(0.0, 0.0)], point(0.0, 0.01))
            .is_err());
        let full: Vec<GeoPoint> = (0..MAX_ROUTE_WAYPOINTS)
            .map(|index| point(0.0, index as f64 * 0.01))
            .collect();
        assert!(InsertNextStop.execute(&full, point(1.0, 1.0)).is_err());
    }
}
