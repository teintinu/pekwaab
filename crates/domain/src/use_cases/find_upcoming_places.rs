//! Selects the next stops along a route: fuel/charging for the vehicle, sleep, food, restroom and a
//! planned stop. At most four, ordered by distance from the driver.

use crate::entities::{
    haversine_m, GeoPoint, PlaceCandidate, PlaceCategory, Route, UpcomingPlace, VehicleKind,
};
use crate::DomainError;

/// How many places the panel shows.
pub const MAX_UPCOMING_PLACES: usize = 4;
/// How far from the route a place may be.
pub const DEFAULT_CORRIDOR_M: f64 = 1_500.0;
/// Ignore places right at the origin so the panel shows useful next stops.
pub const MIN_AHEAD_M: f64 = 50.0;

#[derive(Debug, Clone, Copy)]
pub struct UpcomingRequest<'a> {
    pub route: &'a Route,
    pub candidates: &'a [PlaceCandidate],
    /// Stops the driver scheduled; always shown when one is ahead, even if farther than four places.
    pub planned_stops: &'a [PlaceCandidate],
    pub vehicle: VehicleKind,
    /// Distance already travelled along the route, in metres.
    pub travelled_m: f64,
    pub corridor_m: f64,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct FindUpcomingPlaces;

impl FindUpcomingPlaces {
    pub fn execute(&self, request: UpcomingRequest<'_>) -> Result<Vec<UpcomingPlace>, DomainError> {
        let geometry = &request.route.geometry;
        if geometry.len() < 2 {
            return Err(DomainError::Validation(
                "route geometry needs at least two points".into(),
            ));
        }
        if !request.travelled_m.is_finite() || request.travelled_m < 0.0 {
            return Err(DomainError::Validation("travelled_m must be >= 0".into()));
        }
        if !request.corridor_m.is_finite() || request.corridor_m <= 0.0 {
            return Err(DomainError::Validation("corridor_m must be > 0".into()));
        }

        let cumulative = cumulative_distances(geometry);
        let total = *cumulative.last().unwrap_or(&0.0);
        let speed_mps = if request.route.duration_s > 0.0 {
            request.route.distance_m / request.route.duration_s
        } else {
            0.0
        };
        let allowed = |category: PlaceCategory| match category {
            PlaceCategory::Lodging | PlaceCategory::Food | PlaceCategory::Restroom => true,
            PlaceCategory::Charging => request.vehicle == VehicleKind::Electric,
            PlaceCategory::Fuel => request.vehicle != VehicleKind::Electric,
            PlaceCategory::PlannedStop | PlaceCategory::Other => false,
        };

        let planned_ids: Vec<String> = request
            .planned_stops
            .iter()
            .map(|place| place.id.clone())
            .collect();
        let planned_candidates = request
            .planned_stops
            .iter()
            .filter(|place| place.validate().is_ok());

        let mut places: Vec<UpcomingPlace> = Vec::new();
        let all = request
            .candidates
            .iter()
            .filter(|place| planned_ids.iter().all(|id| id != &place.id))
            .chain(planned_candidates)
            .filter(|place| {
                planned_ids.iter().any(|id| id == &place.id) || allowed(place.category)
            });

        for place in all {
            if place.validate().is_err() {
                continue;
            }
            let Some((along, offset)) = project(geometry, &cumulative, place.lat, place.lon, total)
            else {
                continue;
            };
            if offset > request.corridor_m {
                continue;
            }
            let ahead = along - request.travelled_m;
            if ahead <= MIN_AHEAD_M || along > total + 1.0 {
                continue;
            }
            let category = if planned_ids.iter().any(|id| id == &place.id) {
                PlaceCategory::PlannedStop
            } else {
                place.category
            };
            places.push(UpcomingPlace {
                id: place.id.clone(),
                name: place.name.clone(),
                category,
                lat: place.lat,
                lon: place.lon,
                distance_m: ahead,
                eta_s: (speed_mps > 0.5).then_some(ahead / speed_mps),
            });
        }

        places.sort_by(|a, b| {
            a.distance_m
                .partial_cmp(&b.distance_m)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        places.dedup_by(|a, b| a.id == b.id);

        let planned: Vec<UpcomingPlace> = places
            .iter()
            .filter(|place| place.category == PlaceCategory::PlannedStop)
            .cloned()
            .collect();
        let energy = if request.vehicle == VehicleKind::Electric {
            PlaceCategory::Charging
        } else {
            PlaceCategory::Fuel
        };
        let required = [
            energy,
            PlaceCategory::Lodging,
            PlaceCategory::Food,
            PlaceCategory::Restroom,
        ];

        let mut selected: Vec<UpcomingPlace> = planned.clone();
        for category in required {
            if selected.len() >= MAX_UPCOMING_PLACES {
                break;
            }
            if let Some(place) = places.iter().find(|place| {
                place.category == category && !selected.iter().any(|item| item.id == place.id)
            }) {
                selected.push(place.clone());
            }
        }
        for place in &places {
            if selected.len() >= MAX_UPCOMING_PLACES {
                break;
            }
            if !selected.iter().any(|item| item.id == place.id) {
                selected.push(place.clone());
            }
        }
        selected.sort_by(|a, b| {
            a.distance_m
                .partial_cmp(&b.distance_m)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        selected.truncate(MAX_UPCOMING_PLACES);
        if !planned.is_empty()
            && !selected
                .iter()
                .any(|place| place.category == PlaceCategory::PlannedStop)
        {
            if selected.len() >= MAX_UPCOMING_PLACES {
                selected.pop();
            }
            selected.extend(planned.into_iter().take(1));
            selected.sort_by(|a, b| {
                a.distance_m
                    .partial_cmp(&b.distance_m)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        Ok(selected)
    }
}

fn cumulative_distances(geometry: &[GeoPoint]) -> Vec<f64> {
    let mut cumulative = Vec::with_capacity(geometry.len());
    cumulative.push(0.0);
    for pair in geometry.windows(2) {
        let length = haversine_m(pair[0], pair[1]);
        cumulative.push(cumulative.last().copied().unwrap_or(0.0) + length);
    }
    cumulative
}

/// Nearest point on the polyline: along-route distance and perpendicular offset.
fn project(
    geometry: &[GeoPoint],
    cumulative: &[f64],
    lat: f64,
    lon: f64,
    total: f64,
) -> Option<(f64, f64)> {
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
        let px = ax + t * dx;
        let py = ay + t * dy;
        let offset = (px * px + py * py).sqrt() * 111_000.0;
        let segment = cumulative[index + 1] - cumulative[index];
        let along = cumulative[index] + segment * t;
        if best.is_none_or(|(_, best_offset)| offset < best_offset) {
            best = Some((along.min(total), offset));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{GeoPoint, Route, VehicleKind};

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

    fn place(id: &str, category: PlaceCategory, lon: f64) -> PlaceCandidate {
        PlaceCandidate {
            id: id.into(),
            name: id.into(),
            category,
            lat: 0.0,
            lon,
        }
    }

    fn run(
        candidates: Vec<PlaceCandidate>,
        planned: Vec<PlaceCandidate>,
        vehicle: VehicleKind,
    ) -> Vec<UpcomingPlace> {
        FindUpcomingPlaces
            .execute(UpcomingRequest {
                route: &route(),
                candidates: &candidates,
                planned_stops: &planned,
                vehicle,
                travelled_m: 0.0,
                corridor_m: DEFAULT_CORRIDOR_M,
            })
            .unwrap()
    }

    #[test]
    fn electric_cars_see_chargers_and_combustion_cars_see_fuel() {
        let candidates = vec![
            place("fuel", PlaceCategory::Fuel, 0.01),
            place("charger", PlaceCategory::Charging, 0.02),
            place("hotel", PlaceCategory::Lodging, 0.03),
            place("food", PlaceCategory::Food, 0.04),
            place("toilet", PlaceCategory::Restroom, 0.05),
        ];
        let electric = run(candidates.clone(), vec![], VehicleKind::Electric);
        assert!(electric.iter().any(|p| p.id == "charger"));
        assert!(electric.iter().all(|p| p.id != "fuel"));
        let combustion = run(candidates, vec![], VehicleKind::Combustion);
        assert!(combustion.iter().any(|p| p.id == "fuel"));
        assert!(combustion.iter().all(|p| p.id != "charger"));
    }

    #[test]
    fn limits_to_four_ordered_by_distance() {
        let candidates = (1..=6)
            .map(|index| {
                place(
                    &format!("p{index}"),
                    PlaceCategory::Food,
                    0.01 * index as f64,
                )
            })
            .collect();
        let result = run(candidates, vec![], VehicleKind::Combustion);
        assert_eq!(result.len(), MAX_UPCOMING_PLACES);
        assert!(result
            .windows(2)
            .all(|pair| pair[0].distance_m <= pair[1].distance_m));
        assert_eq!(result[0].id, "p1");
    }

    #[test]
    fn skips_places_behind_the_driver_and_outside_the_corridor() {
        let behind = place("behind", PlaceCategory::Food, -0.01);
        let mut far = place("far", PlaceCategory::Food, 0.03);
        far.lat = 0.05;
        let result = FindUpcomingPlaces
            .execute(UpcomingRequest {
                route: &route(),
                candidates: &[behind, far],
                planned_stops: &[],
                vehicle: VehicleKind::Combustion,
                travelled_m: 0.0,
                corridor_m: 200.0,
            })
            .unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn a_planned_stop_always_appears() {
        let candidates: Vec<PlaceCandidate> = (1..=6)
            .map(|index| {
                place(
                    &format!("p{index}"),
                    PlaceCategory::Food,
                    0.01 * index as f64,
                )
            })
            .collect();
        let planned = vec![place("planned", PlaceCategory::PlannedStop, 0.09)];
        let result = run(candidates, planned, VehicleKind::Electric);
        assert_eq!(result.len(), MAX_UPCOMING_PLACES);
        assert!(result.iter().any(|place| place.id == "planned"));
        assert_eq!(result.last().unwrap().category, PlaceCategory::PlannedStop);
    }

    #[test]
    fn respects_travelled_distance() {
        let candidates = vec![
            place("before", PlaceCategory::Food, 0.02),
            place("after", PlaceCategory::Food, 0.06),
        ];
        let result = FindUpcomingPlaces
            .execute(UpcomingRequest {
                route: &route(),
                candidates: &candidates,
                planned_stops: &[],
                vehicle: VehicleKind::Combustion,
                travelled_m: 5_000.0,
                corridor_m: DEFAULT_CORRIDOR_M,
            })
            .unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id, "after");
    }
}
