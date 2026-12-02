//! Geographic primitives.

use serde::{Deserialize, Serialize};

use crate::DomainError;

/// Earth radius in metres, used by the haversine distance.
pub const EARTH_RADIUS_M: f64 = 6_371_000.0;

/// A position with an optional altitude and the moment it was observed.
///
/// Altitude is optional because browsers and some GPS providers omit it, but every energy estimate
/// must use it when present: climbing costs energy, descending gives some back.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GeoPoint {
    pub lat: f64,
    pub lon: f64,
    #[serde(default)]
    pub altitude_m: Option<f64>,
    /// Unix timestamp in milliseconds.
    pub timestamp_ms: u64,
}

impl GeoPoint {
    /// Validates latitude, longitude and altitude ranges.
    pub fn validate(&self) -> Result<(), DomainError> {
        if !(-90.0..=90.0).contains(&self.lat) {
            return Err(DomainError::Validation(format!(
                "latitude out of range: {}",
                self.lat
            )));
        }
        if !(-180.0..=180.0).contains(&self.lon) {
            return Err(DomainError::Validation(format!(
                "longitude out of range: {}",
                self.lon
            )));
        }
        if let Some(altitude) = self.altitude_m {
            if !(-500.0..=9000.0).contains(&altitude) {
                return Err(DomainError::Validation(format!(
                    "altitude out of range: {altitude}"
                )));
            }
        }
        Ok(())
    }
}

/// Great-circle distance in metres between two points (haversine).
pub fn haversine_m(a: GeoPoint, b: GeoPoint) -> f64 {
    let lat1 = a.lat.to_radians();
    let lat2 = b.lat.to_radians();
    let d_lat = lat2 - lat1;
    let d_lon = (b.lon - a.lon).to_radians();
    let h = (d_lat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (d_lon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().asin()
}

/// Distance in metres including the altitude difference (3D slope distance).
pub fn segment_distance_m(a: GeoPoint, b: GeoPoint) -> f64 {
    let horizontal = haversine_m(a, b);
    match (a.altitude_m, b.altitude_m) {
        (Some(alt_a), Some(alt_b)) => (horizontal * horizontal + (alt_b - alt_a).powi(2)).sqrt(),
        _ => horizontal,
    }
}

/// Grade of a segment as rise/run, clamped to a realistic road range.
pub fn segment_grade(a: GeoPoint, b: GeoPoint) -> f64 {
    match (a.altitude_m, b.altitude_m) {
        (Some(alt_a), Some(alt_b)) => {
            let distance = haversine_m(a, b);
            if distance < 1.0 {
                return 0.0;
            }
            ((alt_b - alt_a) / distance).clamp(-0.30, 0.30)
        }
        _ => 0.0,
    }
}

/// Returns `true` when the point is inside the bounding box.
pub fn in_bbox(point: GeoPoint, min_lat: f64, min_lon: f64, max_lat: f64, max_lon: f64) -> bool {
    (min_lat..=max_lat).contains(&point.lat) && (min_lon..=max_lon).contains(&point.lon)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(lat: f64, lon: f64, altitude_m: Option<f64>) -> GeoPoint {
        GeoPoint {
            lat,
            lon,
            altitude_m,
            timestamp_ms: 0,
        }
    }

    #[test]
    fn haversine_matches_known_distance() {
        let distance = haversine_m(point(0.0, 0.0, None), point(0.0, 1.0, None));
        assert!((110_000.0..112_000.0).contains(&distance), "got {distance}");
    }

    #[test]
    fn grade_is_clamped() {
        let grade = segment_grade(point(0.0, 0.0, Some(0.0)), point(0.0, 0.0001, Some(500.0)));
        assert_eq!(grade, 0.30);
    }

    #[test]
    fn altitude_is_optional() {
        assert_eq!(
            segment_grade(point(0.0, 0.0, None), point(0.0, 1.0, Some(10.0))),
            0.0
        );
        assert_eq!(
            segment_distance_m(point(0.0, 0.0, None), point(0.0, 1.0, None)),
            haversine_m(point(0.0, 0.0, None), point(0.0, 1.0, None))
        );
    }

    #[test]
    fn rejects_out_of_range_coordinates() {
        assert!(point(91.0, 0.0, None).validate().is_err());
        assert!(point(0.0, 181.0, None).validate().is_err());
        assert!(point(0.0, 0.0, Some(10_000.0)).validate().is_err());
        assert!(point(-23.5, -46.6, Some(760.0)).validate().is_ok());
    }
}

/// A latitude/longitude rectangle used to scope a search or a data sync.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GeoBox {
    pub min_lat: f64,
    pub min_lon: f64,
    pub max_lat: f64,
    pub max_lon: f64,
}

impl GeoBox {
    pub fn validate(&self) -> Result<(), DomainError> {
        if !(-90.0..=90.0).contains(&self.min_lat)
            || !(-90.0..=90.0).contains(&self.max_lat)
            || !(-180.0..=180.0).contains(&self.min_lon)
            || !(-180.0..=180.0).contains(&self.max_lon)
        {
            return Err(DomainError::Validation("bbox out of range".into()));
        }
        if self.min_lat > self.max_lat || self.min_lon > self.max_lon {
            return Err(DomainError::Validation("bbox min must be <= max".into()));
        }
        Ok(())
    }

    pub fn contains(&self, point: GeoPoint) -> bool {
        in_bbox(
            point,
            self.min_lat,
            self.min_lon,
            self.max_lat,
            self.max_lon,
        )
    }
}

/// Initial bearing from `from` to `to`, in degrees clockwise from north.
pub fn initial_bearing_deg(from: GeoPoint, to: GeoPoint) -> f64 {
    let lat1 = from.lat.to_radians();
    let lat2 = to.lat.to_radians();
    let d_lon = (to.lon - from.lon).to_radians();
    let y = d_lon.sin() * lat2.cos();
    let x = lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * d_lon.cos();
    (y.atan2(x).to_degrees() + 360.0) % 360.0
}

/// Smallest absolute difference between two bearings, in degrees (0..=180).
pub fn bearing_delta_deg(a: f64, b: f64) -> f64 {
    let diff = (a - b).rem_euclid(360.0);
    if diff > 180.0 {
        360.0 - diff
    } else {
        diff
    }
}

#[cfg(test)]
mod bearing_tests {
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
    fn bearing_points_north_and_east() {
        assert!((initial_bearing_deg(point(0.0, 0.0), point(1.0, 0.0)) - 0.0).abs() < 1e-6);
        assert!((initial_bearing_deg(point(0.0, 0.0), point(0.0, 1.0)) - 90.0).abs() < 1e-6);
        assert!((initial_bearing_deg(point(0.0, 0.0), point(-1.0, 0.0)) - 180.0).abs() < 1e-6);
    }

    #[test]
    fn delta_handles_the_wrap_around() {
        assert_eq!(bearing_delta_deg(350.0, 10.0), 20.0);
        assert_eq!(bearing_delta_deg(10.0, 350.0), 20.0);
        assert_eq!(bearing_delta_deg(0.0, 180.0), 180.0);
        assert_eq!(bearing_delta_deg(90.0, 90.0), 0.0);
    }
}
