//! Plans fuel stops for combustion/hybrid vehicles from a station provider.
use crate::entities::{haversine_m, FuelStation, GeoPoint, VehicleProfile};
use crate::ports::FuelStationProvider;
use crate::DomainError;
use serde::Serialize;

pub const FUEL_CORRIDOR_M: f64 = 100_000.0;
const REFUEL_MINUTES: f64 = 6.0;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FuelStop {
    pub station: FuelStation,
    pub at_distance_m: f64,
    pub arrival_percent: f64,
    pub departure_percent: f64,
    pub liters: f64,
    pub refuel_minutes: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FuelPlan {
    pub stops: Vec<FuelStop>,
    pub total_refuel_minutes: f64,
    pub total_distance_m: f64,
    pub feasible: bool,
}

pub struct PlanFuel<'a> {
    pub stations: &'a dyn FuelStationProvider,
}

impl PlanFuel<'_> {
    pub fn execute(
        &self,
        vehicle: &VehicleProfile,
        route: &[GeoPoint],
        reserve_percent: f64,
    ) -> Result<FuelPlan, DomainError> {
        let tank = vehicle.tank_liters.unwrap_or(0.0);
        let consumption = vehicle.fuel_l_per_100km.unwrap_or(0.0);
        if tank <= 0.0 || consumption <= 0.0 {
            return Err(DomainError::Validation(
                "vehicle has no usable fuel tank/consumption".into(),
            ));
        }
        if route.len() < 2 {
            return Err(DomainError::Validation(
                "route needs at least two points".into(),
            ));
        }
        let mut cumulative = vec![0.0];
        let mut total = 0.0;
        for pair in route.windows(2) {
            total += haversine_m(pair[0], pair[1]);
            cumulative.push(total);
        }
        if total < 1.0 {
            return Err(DomainError::Validation("route has no length".into()));
        }
        let (mut min_lat, mut min_lon, mut max_lat, mut max_lon): (f64, f64, f64, f64) =
            (90.0, 180.0, -90.0, -180.0);
        for p in route {
            min_lat = min_lat.min(p.lat);
            max_lat = max_lat.max(p.lat);
            min_lon = min_lon.min(p.lon);
            max_lon = max_lon.max(p.lon);
        }
        let candidates = self.stations.stations_bbox(
            min_lat - 0.3,
            min_lon - 0.3,
            max_lat + 0.3,
            max_lon + 0.3,
        )?;
        let mut projected = Vec::new();
        for station in candidates {
            if station.validate().is_err() {
                continue;
            }
            let mut best = f64::MAX;
            let mut at = 0.0;
            for (index, p) in route.iter().enumerate() {
                let d = haversine_m(
                    *p,
                    GeoPoint {
                        lat: station.lat,
                        lon: station.lon,
                        altitude_m: None,
                        timestamp_ms: 0,
                    },
                );
                if d < best {
                    best = d;
                    at = cumulative[index];
                }
            }
            if best <= FUEL_CORRIDOR_M {
                projected.push((at, station));
            }
        }
        projected.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let km_per_percent = tank * 100.0 / consumption / 100.0;
        // A flex car shares one tank: the liquid-source percentages add up to the tank level.
        let liquid_state: f64 = vehicle
            .energy_state_per_source
            .iter()
            .filter(|state| !matches!(state.source, crate::entities::EnergySource::Electric))
            .map(|state| state.percent)
            .sum();
        let mut percent = if liquid_state > 0.0 {
            liquid_state.clamp(0.0, 100.0)
        } else {
            vehicle.tank_percent.unwrap_or(100.0).clamp(0.0, 100.0)
        };
        let mut position = 0.0;
        let mut stops = Vec::new();
        for _ in 0..20 {
            let range_m = ((percent - reserve_percent).max(0.0)) * km_per_percent * 1000.0;
            if position + range_m >= total {
                break;
            }
            let reachable = position + range_m;
            let Some((at, station)) = projected
                .iter()
                .filter(|entry| entry.0 > position + 1000.0 && entry.0 <= reachable)
                .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
            else {
                let total_refuel_minutes: f64 =
                    stops.iter().map(|s: &FuelStop| s.refuel_minutes).sum();
                return Ok(FuelPlan {
                    total_refuel_minutes,
                    stops,
                    total_distance_m: total,
                    feasible: false,
                });
            };
            let arrival = percent - (at - position) / (km_per_percent * 1000.0);
            let liters = tank * (100.0 - arrival.max(0.0)) / 100.0;
            stops.push(FuelStop {
                station: station.clone(),
                at_distance_m: *at,
                arrival_percent: arrival,
                departure_percent: 100.0,
                liters,
                refuel_minutes: REFUEL_MINUTES,
            });
            percent = 100.0;
            position = *at;
        }
        Ok(FuelPlan {
            total_refuel_minutes: stops.iter().map(|s| s.refuel_minutes).sum(),
            stops,
            total_distance_m: total,
            feasible: true,
        })
    }
}
