//! Trip tracking: accumulating positions into a journey.

use serde::{Deserialize, Serialize};

use crate::entities::GeoPoint;
use crate::DomainError;

/// Incremental accumulator for a journey.
///
/// Points must arrive in chronological order. The tracker tolerates GPS noise by ignoring jumps that
/// imply more than [`TripTracker::MAX_SPEED_MPS`], which is common in tunnels and urban canyons.
#[derive(Debug, Clone, Default)]
pub struct TripTracker {
    points: Vec<GeoPoint>,
    distance_m: f64,
    altitude_gain_m: f64,
    max_speed_kmh: f64,
}

impl TripTracker {
    pub const MAX_SPEED_MPS: f64 = 90.0;

    pub fn new() -> Self {
        Self::default()
    }

    pub fn points(&self) -> &[GeoPoint] {
        &self.points
    }

    /// Adds a point, ignoring out-of-order GPS fixes and jumps above `MAX_SPEED_MPS`.
    pub fn add(&mut self, point: GeoPoint) -> Result<(), DomainError> {
        point.validate()?;
        if let Some(previous) = self.points.last().copied() {
            if point.timestamp_ms <= previous.timestamp_ms {
                return Err(DomainError::Validation(
                    "points must be chronological".into(),
                ));
            }
            let distance = crate::entities::segment_distance_m(previous, point);
            let seconds = (point.timestamp_ms - previous.timestamp_ms) as f64 / 1000.0;
            if seconds > 0.0 {
                let speed = distance / seconds;
                if speed > Self::MAX_SPEED_MPS {
                    return Err(DomainError::Validation(
                        "point implies an impossible speed".into(),
                    ));
                }
                self.max_speed_kmh = self.max_speed_kmh.max(speed * 3.6);
            }
            self.distance_m += distance;
            if let (Some(a), Some(b)) = (previous.altitude_m, point.altitude_m) {
                if b > a {
                    self.altitude_gain_m += b - a;
                }
            }
        }
        self.points.push(point);
        Ok(())
    }

    pub fn summary(&self) -> TripSummary {
        let duration_s = match (self.points.first(), self.points.last()) {
            (Some(first), Some(last)) => (last.timestamp_ms - first.timestamp_ms) as f64 / 1000.0,
            _ => 0.0,
        };
        let average_speed_kmh = if duration_s > 0.0 {
            self.distance_m / duration_s * 3.6
        } else {
            0.0
        };
        TripSummary {
            distance_m: self.distance_m,
            duration_s,
            average_speed_kmh,
            altitude_gain_m: self.altitude_gain_m,
            max_speed_kmh: self.max_speed_kmh,
            points: self.points.len(),
        }
    }
}

/// Derived numbers for a journey.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TripSummary {
    pub distance_m: f64,
    pub duration_s: f64,
    pub average_speed_kmh: f64,
    pub altitude_gain_m: f64,
    pub max_speed_kmh: f64,
    pub points: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(lat: f64, lon: f64, altitude_m: f64, timestamp_ms: u64) -> GeoPoint {
        GeoPoint {
            lat,
            lon,
            altitude_m: Some(altitude_m),
            timestamp_ms,
        }
    }

    #[test]
    fn accumulates_distance_and_climb() {
        let mut tracker = TripTracker::new();
        tracker.add(point(0.0, 0.0, 100.0, 0)).unwrap();
        tracker.add(point(0.0, 0.001, 150.0, 60_000)).unwrap();
        tracker.add(point(0.0, 0.002, 120.0, 120_000)).unwrap();
        let summary = tracker.summary();
        assert!(summary.distance_m > 200.0);
        assert_eq!(summary.altitude_gain_m, 50.0);
        assert_eq!(summary.points, 3);
    }

    #[test]
    fn rejects_out_of_order_points() {
        let mut tracker = TripTracker::new();
        tracker.add(point(0.0, 0.0, 0.0, 1_000)).unwrap();
        assert!(tracker.add(point(0.0, 0.001, 0.0, 500)).is_err());
    }

    #[test]
    fn ignores_impossible_jumps() {
        let mut tracker = TripTracker::new();
        tracker.add(point(0.0, 0.0, 0.0, 0)).unwrap();
        // ~111 km in one second.
        assert!(tracker.add(point(0.0, 1.0, 0.0, 1_000)).is_err());
    }
}
