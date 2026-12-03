//! Estimates the toll plazas and total price along a route for a vehicle category.

use serde::Serialize;

use crate::entities::{haversine_m, GeoPoint, Route, TollPlaza, TollProfile};
use crate::DomainError;

pub const DEFAULT_TOLL_CORRIDOR_M: f64 = 2_000.0;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TollOnRoute {
    pub plaza: TollPlaza,
    pub distance_m: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TollEstimate {
    pub plazas: Vec<TollOnRoute>,
    pub total_cents: u64,
    pub currency: Option<String>,
    pub unknown_count: usize,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct EstimateTolls;

impl EstimateTolls {
    pub fn execute(
        &self,
        route: &Route,
        plazas: &[TollPlaza],
        profile: TollProfile,
        corridor_m: f64,
    ) -> Result<TollEstimate, DomainError> {
        profile.validate()?;
        if route.geometry.len() < 2 {
            return Err(DomainError::Validation(
                "route geometry needs at least two points".into(),
            ));
        }
        if !corridor_m.is_finite() || corridor_m <= 0.0 {
            return Err(DomainError::Validation("corridor_m must be > 0".into()));
        }
        let cumulative = cumulative_distances(&route.geometry);
        let total = *cumulative.last().unwrap_or(&0.0);

        let mut on_route: Vec<TollOnRoute> = Vec::new();
        for plaza in plazas {
            if plaza.validate().is_err() {
                continue;
            }
            let Some((along, offset)) =
                project(&route.geometry, &cumulative, plaza.lat, plaza.lon, total)
            else {
                continue;
            };
            if offset > corridor_m || along <= 0.0 || along > total + 1.0 {
                continue;
            }
            on_route.push(TollOnRoute {
                plaza: plaza.clone(),
                distance_m: along,
            });
        }
        on_route.sort_by(|a, b| {
            a.distance_m
                .partial_cmp(&b.distance_m)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        on_route.dedup_by(|a, b| a.plaza.id == b.plaza.id);

        let mut total_cents = 0;
        let mut currency: Option<String> = None;
        let mut unknown_count = 0;
        for item in &on_route {
            let price = item.plaza.price_for(profile.class, profile.axles);
            match (price, &currency) {
                (Some(price), _)
                    if price.amount_cents.is_some() && price.currency == item.plaza.currency =>
                {
                    if currency.is_none() {
                        currency = Some(price.currency.clone());
                    }
                    if currency.as_deref() == Some(price.currency.as_str()) {
                        total_cents += price.amount_cents.unwrap_or(0);
                    } else {
                        unknown_count += 1;
                    }
                }
                _ => {
                    unknown_count += 1;
                }
            }
        }

        Ok(TollEstimate {
            plazas: on_route,
            total_cents,
            currency,
            unknown_count,
        })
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
    use crate::entities::{GeoPoint, TollClass, TollPrice};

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

    fn plaza(id: &str, lon: f64, amount: Option<u64>) -> TollPlaza {
        TollPlaza {
            id: id.into(),
            name: id.into(),
            operator: None,
            lat: 0.0,
            lon,
            country_code: "BR".into(),
            currency: "BRL".into(),
            prices: vec![TollPrice {
                class: TollClass::Car,
                axles: None,
                amount_cents: amount,
                currency: "BRL".into(),
            }],
        }
    }

    #[test]
    fn sums_known_prices_and_counts_unknown() {
        let estimate = EstimateTolls
            .execute(
                &route(),
                &[plaza("a", 0.02, Some(1200)), plaza("b", 0.05, None)],
                TollProfile {
                    class: TollClass::Car,
                    axles: None,
                },
                DEFAULT_TOLL_CORRIDOR_M,
            )
            .unwrap();
        assert_eq!(estimate.plazas.len(), 2);
        assert_eq!(estimate.total_cents, 1200);
        assert_eq!(estimate.unknown_count, 1);
        assert_eq!(estimate.currency.as_deref(), Some("BRL"));
    }

    #[test]
    fn ignores_plazas_behind_or_far_from_the_route() {
        let mut far = plaza("far", 0.05, Some(100));
        far.lat = 0.05;
        let estimate = EstimateTolls
            .execute(
                &route(),
                &[plaza("behind", -0.02, Some(100)), far],
                TollProfile::default(),
                100.0,
            )
            .unwrap();
        assert!(estimate.plazas.is_empty());
        assert_eq!(estimate.total_cents, 0);
    }

    #[test]
    fn rejects_truck_without_axles_and_short_routes() {
        assert!(EstimateTolls
            .execute(
                &route(),
                &[],
                TollProfile {
                    class: TollClass::Truck,
                    axles: None
                },
                1000.0
            )
            .is_err());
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
        assert!(EstimateTolls
            .execute(&short, &[], TollProfile::default(), 1000.0)
            .is_err());
    }
}
