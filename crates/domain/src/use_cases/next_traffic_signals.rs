//! Next traffic signals along a route, with their latest known status.

use serde::Serialize;

use crate::entities::{haversine_m, GeoPoint, Route, TrafficSignal, TrafficSignalStatus};
use crate::DomainError;

pub const SIGNAL_CORRIDOR_M: f64 = 80.0;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UpcomingSignal {
    pub signal: TrafficSignal,
    pub distance_m: f64,
    pub status: TrafficSignalStatus,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NextTrafficSignals;

impl NextTrafficSignals {
    pub fn execute(
        &self,
        route: &Route,
        signals: &[TrafficSignal],
        statuses: &[TrafficSignalStatus],
        max_count: usize,
    ) -> Result<Vec<UpcomingSignal>, DomainError> {
        if route.geometry.len() < 2 {
            return Err(DomainError::Validation(
                "route geometry needs at least two points".into(),
            ));
        }
        let cumulative = cumulative_distances(&route.geometry);
        let total = *cumulative.last().unwrap_or(&0.0);
        let mut upcoming = Vec::new();
        for signal in signals {
            if signal.validate().is_err() {
                continue;
            }
            let Some((along, offset)) =
                project(&route.geometry, &cumulative, signal.lat, signal.lon)
            else {
                continue;
            };
            if offset > SIGNAL_CORRIDOR_M || along <= 0.0 || along > total + 1.0 {
                continue;
            }
            let status = statuses
                .iter()
                .find(|status| status.signal_id == signal.id)
                .cloned()
                .unwrap_or_else(|| TrafficSignalStatus::unknown(&signal.id));
            upcoming.push(UpcomingSignal {
                signal: signal.clone(),
                distance_m: along,
                status,
            });
        }
        upcoming.sort_by(|a, b| {
            a.distance_m
                .partial_cmp(&b.distance_m)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        upcoming.truncate(max_count.clamp(1, 50));
        Ok(upcoming)
    }
}

fn cumulative_distances(geometry: &[GeoPoint]) -> Vec<f64> {
    let mut cumulative = Vec::with_capacity(geometry.len());
    cumulative.push(0.0);
    for pair in geometry.windows(2) {
        cumulative.push(cumulative.last().copied().unwrap_or(0.0) + haversine_m(pair[0], pair[1]));
    }
    cumulative
}

fn project(geometry: &[GeoPoint], cumulative: &[f64], lat: f64, lon: f64) -> Option<(f64, f64)> {
    let cos_lat = lat.to_radians().cos().abs().max(0.01);
    let mut best: Option<(f64, f64)> = None;
    for (index, pair) in geometry.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let ax = (a.lon - lon) * cos_lat;
        let ay = a.lat - lat;
        let bx = (b.lon - lon) * cos_lat;
        let by = b.lat - lat;
        let dx = bx - ax;
        let dy = by - ay;
        let length_sq = dx * dx + dy * dy;
        let t = if length_sq <= f64::EPSILON {
            0.0
        } else {
            (-(ax * dx + ay * dy) / length_sq).clamp(0.0, 1.0)
        };
        let offset = ((ax + t * dx).powi(2) + (ay + t * dy).powi(2)).sqrt() * 111_000.0;
        let along = cumulative[index] + (cumulative[index + 1] - cumulative[index]) * t;
        if best.is_none_or(|(_, best_offset)| offset < best_offset) {
            best = Some((along, offset));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::SignalState;

    fn route() -> Route {
        Route {
            geometry: vec![
                GeoPoint {
                    lat: 0.0,
                    lon: 0.0,
                    altitude_m: None,
                    timestamp_ms: 0,
                },
                GeoPoint {
                    lat: 0.0,
                    lon: 0.1,
                    altitude_m: None,
                    timestamp_ms: 0,
                },
            ],
            distance_m: 11_100.0,
            duration_s: 600.0,
            steps: vec![],
        }
    }

    fn signal(id: &str, lon: f64) -> TrafficSignal {
        TrafficSignal {
            id: id.into(),
            name: None,
            lat: 0.0,
            lon,
        }
    }

    #[test]
    fn returns_signals_in_order_with_unknown_status() {
        let signals = vec![signal("a", 0.02), signal("b", 0.08)];
        let result = NextTrafficSignals
            .execute(&route(), &signals, &[], 10)
            .unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].signal.id, "a");
        assert_eq!(result[0].status.state, SignalState::Unknown);
    }

    #[test]
    fn respects_max_count_and_short_routes() {
        let signals = vec![signal("a", 0.02), signal("b", 0.04), signal("c", 0.06)];
        assert_eq!(
            NextTrafficSignals
                .execute(&route(), &signals, &[], 2)
                .unwrap()
                .len(),
            2
        );
        let short = Route {
            geometry: vec![GeoPoint {
                lat: 0.0,
                lon: 0.0,
                altitude_m: None,
                timestamp_ms: 0,
            }],
            distance_m: 0.0,
            duration_s: 0.0,
            steps: vec![],
        };
        assert!(NextTrafficSignals
            .execute(&short, &signals, &[], 2)
            .is_err());
    }
}
