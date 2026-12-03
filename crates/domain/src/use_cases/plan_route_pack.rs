//! Estimates a graded-detail offline pack for a route corridor (ADR 0003).
//!
//! The estimate is deliberately provider-independent: it models the corridor area, the tile size at
//! each zoom and a conservative vector-tile byte cost. A downloader can use the bands as its plan.

use serde::{Deserialize, Serialize};

use crate::DomainError;

pub const NEAR_BAND_M: f64 = 200_000.0;
pub const MID_BAND_M: f64 = 800_000.0;
const TILE_OVERLAP: f64 = 1.35;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RoutePackRequest {
    pub route_distance_m: f64,
    pub corridor_width_km: f64,
    pub max_bytes: u64,
    #[serde(default = "default_latitude")]
    pub latitude_deg: f64,
}

fn default_latitude() -> f64 {
    -15.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoutePackBand {
    pub from_m: f64,
    pub to_m: f64,
    pub zoom: u8,
    pub estimated_tiles: u64,
    pub estimated_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoutePackPlan {
    pub bands: Vec<RoutePackBand>,
    pub total_tiles: u64,
    pub total_bytes: u64,
    pub within_limit: bool,
    pub max_bytes: u64,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct PlanRoutePack;

impl PlanRoutePack {
    pub fn execute(&self, request: RoutePackRequest) -> Result<RoutePackPlan, DomainError> {
        if !request.route_distance_m.is_finite() || request.route_distance_m <= 0.0 {
            return Err(DomainError::Validation(
                "route_distance_m must be > 0".into(),
            ));
        }
        if !request.corridor_width_km.is_finite() || request.corridor_width_km < 0.0 {
            return Err(DomainError::Validation(
                "corridor_width_km must be >= 0".into(),
            ));
        }
        if !(-85.0..=85.0).contains(&request.latitude_deg) {
            return Err(DomainError::Validation("latitude_deg out of range".into()));
        }
        if request.corridor_width_km == 0.0 {
            return Ok(RoutePackPlan {
                bands: Vec::new(),
                total_tiles: 0,
                total_bytes: 0,
                within_limit: true,
                max_bytes: request.max_bytes,
            });
        }

        let width_m = request.corridor_width_km * 1000.0;
        let bands = [
            (
                0.0,
                NEAR_BAND_M.min(request.route_distance_m),
                15u8,
                14_000u64,
            ),
            (
                NEAR_BAND_M,
                MID_BAND_M.min(request.route_distance_m),
                13,
                9_000,
            ),
            (MID_BAND_M, request.route_distance_m, 11, 6_000),
        ];
        let mut result = Vec::new();
        let mut total_tiles = 0u64;
        let mut total_bytes = 0u64;
        for (from, to, zoom, bytes_per_tile) in bands {
            let length = (to - from).max(0.0);
            if length <= 0.0 {
                continue;
            }
            let tile_m = 156_543.033_92 * request.latitude_deg.to_radians().cos().abs()
                / 2f64.powi(i32::from(zoom));
            let area = length * width_m;
            let tiles = ((area / (tile_m * tile_m)) * TILE_OVERLAP).ceil() as u64;
            let bytes = tiles.saturating_mul(bytes_per_tile);
            total_tiles = total_tiles.saturating_add(tiles);
            total_bytes = total_bytes.saturating_add(bytes);
            result.push(RoutePackBand {
                from_m: from,
                to_m: to,
                zoom,
                estimated_tiles: tiles,
                estimated_bytes: bytes,
            });
        }
        Ok(RoutePackPlan {
            bands: result,
            total_tiles,
            total_bytes,
            within_limit: total_bytes <= request.max_bytes,
            max_bytes: request.max_bytes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(distance_m: f64, width_km: f64) -> RoutePackRequest {
        RoutePackRequest {
            route_distance_m: distance_m,
            corridor_width_km: width_km,
            max_bytes: 10 * 1024 * 1024 * 1024,
            latitude_deg: -23.5,
        }
    }

    #[test]
    fn short_route_stays_in_the_near_band() {
        let plan = PlanRoutePack.execute(request(100_000.0, 10.0)).unwrap();
        assert_eq!(plan.bands.len(), 1);
        assert_eq!(plan.bands[0].zoom, 15);
        assert!(plan.total_bytes > 0);
        assert!(plan.within_limit);
    }

    #[test]
    fn long_route_is_graded_and_can_exceed_the_cap() {
        let mut plan = PlanRoutePack.execute(request(2_000_000.0, 30.0)).unwrap();
        assert_eq!(plan.bands.len(), 3);
        assert_eq!(plan.bands[2].zoom, 11);
        plan = PlanRoutePack
            .execute(RoutePackRequest {
                max_bytes: 1,
                ..request(2_000_000.0, 30.0)
            })
            .unwrap();
        assert!(!plan.within_limit);
    }

    #[test]
    fn zero_width_means_online_only() {
        let plan = PlanRoutePack.execute(request(100_000.0, 0.0)).unwrap();
        assert!(plan.bands.is_empty());
        assert_eq!(plan.total_bytes, 0);
    }
}
