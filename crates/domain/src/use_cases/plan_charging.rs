//! Plans charging stops along a route (v0.0.1: greedy, farthest reachable station).

use serde::{Deserialize, Serialize};

use crate::entities::{haversine_m, ChargingStation, GeoPoint, VehicleKind, VehicleProfile};
use crate::ports::ChargingStationProvider;
use crate::DomainError;

/// Stations farther than this from the route are ignored.
pub const CORRIDOR_M: f64 = 100_000.0;
/// Never charge above this on a trip unless it is the only way to arrive.
pub const DEFAULT_MAX_CHARGE_PERCENT: f64 = 80.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChargingStop {
    pub station: ChargingStation,
    /// Distance from the route start, in metres.
    pub at_distance_m: f64,
    pub arrival_soc_percent: f64,
    pub departure_soc_percent: f64,
    pub charge_minutes: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChargingPlan {
    pub stops: Vec<ChargingStop>,
    pub total_charge_minutes: f64,
    pub total_distance_m: f64,
    pub feasible: bool,
}

pub struct PlanCharging<'a> {
    pub stations: &'a dyn ChargingStationProvider,
}

impl PlanCharging<'_> {
    /// Greedy planning: drive until the reserve is reached, then charge at the farthest reachable
    /// station ahead. It is intentionally simple and deterministic; a DP/RCSP planner replaces it
    /// once the domain spec is approved.
    pub fn execute(
        &self,
        vehicle: &VehicleProfile,
        route: &[GeoPoint],
        reserve_percent: f64,
        start_soc_percent: f64,
    ) -> Result<ChargingPlan, DomainError> {
        vehicle.validate()?;
        if !matches!(vehicle.kind, VehicleKind::Electric) {
            return Err(DomainError::Validation(
                "charging planning requires an electric vehicle".into(),
            ));
        }
        if route.len() < 2 {
            return Err(DomainError::Validation(
                "route needs at least two points".into(),
            ));
        }
        if !(0.0..50.0).contains(&reserve_percent) {
            return Err(DomainError::Validation(
                "reserve_percent must be in [0, 50)".into(),
            ));
        }
        let battery_kwh = vehicle
            .battery_kwh_usable
            .ok_or_else(|| DomainError::Validation("battery_kwh_usable is required".into()))?;
        let consumption_wh_km = vehicle.reference_consumption_wh_per_km.ok_or_else(|| {
            DomainError::Validation("reference_consumption_wh_per_km is required".into())
        })?;

        let mut cumulative = Vec::with_capacity(route.len());
        let mut total = 0.0;
        cumulative.push(0.0);
        for pair in route.windows(2) {
            total += haversine_m(pair[0], pair[1]);
            cumulative.push(total);
        }
        if total < 1.0 {
            return Err(DomainError::Validation("route has no length".into()));
        }

        // Fetch stations over the route's bounding box plus the corridor.
        let (mut min_lat, mut min_lon, mut max_lat, mut max_lon): (f64, f64, f64, f64) =
            (90.0, 180.0, -90.0, -180.0);
        for point in route {
            min_lat = min_lat.min(point.lat);
            max_lat = max_lat.max(point.lat);
            min_lon = min_lon.min(point.lon);
            max_lon = max_lon.max(point.lon);
        }
        let pad = 0.05;
        let candidates = self.stations.stations_bbox(
            min_lat - pad,
            min_lon - pad,
            max_lat + pad,
            max_lon + pad,
        )?;

        // Project each station onto the route by nearest point.
        let mut projected: Vec<(f64, ChargingStation)> = Vec::new();
        for station in candidates {
            let mut best = f64::MAX;
            let mut best_distance = 0.0;
            for (index, point) in route.iter().enumerate() {
                let distance = haversine_m(*point, station.point());
                if distance < best {
                    best = distance;
                    best_distance = cumulative[index];
                }
            }
            if best <= CORRIDOR_M {
                projected.push((best_distance, station));
            }
        }
        projected.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        let wh_per_percent = consumption_wh_km * 10.0; // one percent of a 100 kWh battery? scaled below
        let _ = wh_per_percent;
        let km_per_percent = battery_kwh * 10.0 / consumption_wh_km; // km per 1% of SoC

        let mut soc = start_soc_percent.clamp(0.0, 100.0);
        let mut position_m = 0.0;
        let mut stops = Vec::new();

        for _ in 0..20 {
            let usable_km = ((soc - reserve_percent).max(0.0)) * km_per_percent;
            let reachable_m = position_m + usable_km * 1000.0;
            if reachable_m >= total {
                return Ok(ChargingPlan {
                    total_charge_minutes: stops
                        .iter()
                        .map(|s: &ChargingStop| s.charge_minutes)
                        .sum(),
                    stops,
                    total_distance_m: total,
                    feasible: true,
                });
            }

            let max_power = vehicle.max_charge_power_kw.unwrap_or(1_000.0);
            let candidate = projected
                .iter()
                .filter(|(at, station)| {
                    *at > position_m + 1_000.0
                        && *at <= reachable_m
                        && station.power_kw > 0.0
                        && if vehicle.connectors.is_empty() {
                            vehicle
                                .connector
                                .is_none_or(|connector| station.connectors.contains(&connector))
                        } else {
                            vehicle
                                .connectors
                                .iter()
                                .any(|connector| station.connectors.contains(connector))
                        }
                })
                .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

            let Some((at, station)) = candidate else {
                return Ok(ChargingPlan {
                    total_charge_minutes: stops
                        .iter()
                        .map(|s: &ChargingStop| s.charge_minutes)
                        .sum(),
                    stops,
                    total_distance_m: total,
                    feasible: false,
                });
            };

            let arrival_soc = soc - (at - position_m) / 1000.0 / km_per_percent;
            let remaining_km = (total - at) / 1000.0;
            let needed_soc = remaining_km / km_per_percent + reserve_percent;
            let target_soc = if needed_soc >= 90.0 {
                100.0
            } else {
                DEFAULT_MAX_CHARGE_PERCENT.max(needed_soc).min(95.0)
            };
            let added_kwh = battery_kwh * (target_soc - arrival_soc).max(0.0) / 100.0;
            let minutes = station
                .minutes_for_with_limit(added_kwh, max_power)
                .unwrap_or(0.0);

            stops.push(ChargingStop {
                station: station.clone(),
                at_distance_m: *at,
                arrival_soc_percent: arrival_soc.clamp(0.0, 100.0),
                departure_soc_percent: target_soc.clamp(0.0, 100.0),
                charge_minutes: minutes,
            });
            soc = target_soc;
            position_m = *at;
        }

        Ok(ChargingPlan {
            total_charge_minutes: stops.iter().map(|s| s.charge_minutes).sum(),
            stops,
            total_distance_m: total,
            feasible: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::ConnectorType;
    use crate::DomainResult;

    struct Stations(Vec<ChargingStation>);

    impl ChargingStationProvider for Stations {
        fn stations_bbox(
            &self,
            _min_lat: f64,
            _min_lon: f64,
            _max_lat: f64,
            _max_lon: f64,
        ) -> DomainResult<Vec<ChargingStation>> {
            Ok(self.0.clone())
        }
    }

    fn station(at_lat: f64) -> ChargingStation {
        ChargingStation {
            id: format!("s-{at_lat}"),
            name: format!("Station {at_lat}"),
            lat: at_lat,
            lon: 0.0,
            power_kw: 150.0,
            connectors: vec![ConnectorType::Ccs2],
            price_per_kwh: Some(0.6),
            available: Some(2),
            total: Some(4),
        }
    }

    fn route(total_km: f64) -> Vec<GeoPoint> {
        // Dense enough to project stations within the 3 km corridor.
        let steps = 120;
        (0..=steps)
            .map(|i| {
                let km = total_km * i as f64 / steps as f64;
                GeoPoint {
                    lat: km / 111.0,
                    lon: 0.0,
                    altitude_m: Some(0.0),
                    timestamp_ms: (i as u64) * 60_000,
                }
            })
            .collect()
    }

    fn electric() -> VehicleProfile {
        VehicleProfile {
            battery_kwh_usable: Some(60.0),
            soc_percent: Some(80.0),
            ..Default::default()
        }
    }

    #[test]
    fn plans_one_stop_for_a_long_trip() {
        // 60 kWh, 160 Wh/km => 375 km at 100%, about 262 km usable from 80% to 10%.
        let stations = Stations(vec![station(200.0 / 111.0)]);
        let plan = PlanCharging {
            stations: &stations,
        }
        .execute(&electric(), &route(300.0), 10.0, 80.0)
        .unwrap();
        assert!(plan.feasible);
        assert_eq!(plan.stops.len(), 1);
        assert!(plan.stops[0].charge_minutes > 0.0);
    }

    #[test]
    fn reports_infeasible_without_stations() {
        let stations = Stations(vec![]);
        let plan = PlanCharging {
            stations: &stations,
        }
        .execute(&electric(), &route(600.0), 10.0, 80.0)
        .unwrap();
        assert!(!plan.feasible);
        assert!(plan.stops.is_empty());
    }

    #[test]
    fn short_trip_needs_no_stops() {
        let stations = Stations(vec![station(50.0 / 111.0)]);
        let plan = PlanCharging {
            stations: &stations,
        }
        .execute(&electric(), &route(100.0), 10.0, 80.0)
        .unwrap();
        assert!(plan.feasible);
        assert!(plan.stops.is_empty());
    }

    #[test]
    fn combustion_cannot_plan_charging() {
        let stations = Stations(vec![]);
        let vehicle = VehicleProfile {
            kind: VehicleKind::Combustion,
            fuel_l_per_100km: Some(7.0),
            tank_liters: Some(50.0),
            ..Default::default()
        };
        assert!(PlanCharging {
            stations: &stations
        }
        .execute(&vehicle, &route(10.0), 10.0, 50.0)
        .is_err());
    }
}
