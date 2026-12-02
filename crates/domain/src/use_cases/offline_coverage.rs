//! Computes the area that must be downloaded before a route can be driven offline.

use crate::entities::{GeoPoint, OfflineCoverage};
use crate::DomainError;

/// Builds the bounding box of a route padded by a corridor.
///
/// The corridor covers detours, tunnels' map tiles and the road width; 3 km is the default used by the
/// apps. Longitude padding is scaled by latitude so the corridor is roughly constant in metres.
pub const DEFAULT_CORRIDOR_KM: f64 = 3.0;

#[derive(Debug, Default, Clone, Copy)]
pub struct PlanOfflineCoverage;

impl PlanOfflineCoverage {
    pub fn execute(
        &self,
        route: &[GeoPoint],
        corridor_km: f64,
    ) -> Result<OfflineCoverage, DomainError> {
        if route.len() < 2 {
            return Err(DomainError::Validation(
                "route needs at least two points".into(),
            ));
        }
        if !(0.0..=50.0).contains(&corridor_km) {
            return Err(DomainError::Validation(
                "corridor_km must be in [0, 50]".into(),
            ));
        }
        let mut min_lat = f64::MAX;
        let mut min_lon = f64::MAX;
        let mut max_lat = f64::MIN;
        let mut max_lon = f64::MIN;
        for point in route {
            point.validate()?;
            min_lat = min_lat.min(point.lat);
            max_lat = max_lat.max(point.lat);
            min_lon = min_lon.min(point.lon);
            max_lon = max_lon.max(point.lon);
        }
        let lat_pad = corridor_km / 111.0;
        let mid_lat = (min_lat + max_lat) / 2.0;
        let lon_pad = corridor_km / (111.0 * mid_lat.to_radians().cos().abs().max(0.1));
        Ok(OfflineCoverage {
            min_lat: (min_lat - lat_pad).max(-90.0),
            max_lat: (max_lat + lat_pad).min(90.0),
            min_lon: (min_lon - lon_pad).max(-180.0),
            max_lon: (max_lon + lon_pad).min(180.0),
            corridor_km,
        })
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
    fn covers_route_with_corridor() {
        let route = vec![point(-23.6, -46.7), point(-23.4, -46.5)];
        let coverage = PlanOfflineCoverage.execute(&route, 3.0).unwrap();
        assert!(coverage.min_lat < -23.6);
        assert!(coverage.max_lat > -23.4);
        assert!(coverage.contains(point(-23.5, -46.6)));
    }

    #[test]
    fn rejects_short_routes_and_bad_corridor() {
        assert!(PlanOfflineCoverage
            .execute(&[point(0.0, 0.0)], 3.0)
            .is_err());
        assert!(PlanOfflineCoverage
            .execute(&[point(0.0, 0.0), point(1.0, 1.0)], 100.0)
            .is_err());
    }
}
