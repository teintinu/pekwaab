//! Routing adapters.
//!
//! [`StraightLineRouting`] keeps the whole stack usable offline and in tests.
//! [`OsrmRouting`] talks to an OSRM server (`/route/v1/driving`) and is selected by configuration.

use pekwaab_domain::entities::{
    haversine_m, GeoPoint, ManeuverKind, Route, RouteStep, TurnModifier,
};
use pekwaab_domain::ports::RoutingProvider;
use pekwaab_domain::DomainError;
use serde::Deserialize;

/// Demo provider: straight lines between waypoints, 70 km/h average.
///
/// It is not a road network; it exists so the trip planner, the API and the clients can be built and
/// tested without a routing server.
#[derive(Debug, Clone, Copy)]
pub struct StraightLineRouting {
    pub speed_kmh: f64,
}

impl Default for StraightLineRouting {
    fn default() -> Self {
        Self { speed_kmh: 70.0 }
    }
}

impl StraightLineRouting {
    pub fn new(speed_kmh: f64) -> Self {
        Self {
            speed_kmh: speed_kmh.max(1.0),
        }
    }
}

impl RoutingProvider for StraightLineRouting {
    fn route(&self, waypoints: &[GeoPoint]) -> Result<Route, DomainError> {
        if waypoints.len() < 2 {
            return Err(DomainError::Validation(
                "at least two waypoints are required".into(),
            ));
        }
        let mut geometry = Vec::new();
        let mut distance_m = 0.0;
        for pair in waypoints.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let segment = haversine_m(from, to);
            distance_m += segment;
            let steps = ((segment / 20_000.0).ceil() as usize).clamp(1, 100);
            for step in 0..steps {
                let ratio = step as f64 / steps as f64;
                geometry.push(GeoPoint {
                    lat: from.lat + (to.lat - from.lat) * ratio,
                    lon: from.lon + (to.lon - from.lon) * ratio,
                    altitude_m: None,
                    timestamp_ms: 0,
                });
            }
        }
        if let Some(last) = waypoints.last() {
            geometry.push(*last);
        }
        let duration_s = distance_m / (self.speed_kmh / 3.6);
        let mut steps = Vec::new();
        for (index, pair) in waypoints.windows(2).enumerate() {
            let segment = haversine_m(pair[0], pair[1]);
            steps.push(RouteStep {
                instruction: format!("Head to waypoint {}", index + 2),
                maneuver: if index == 0 {
                    ManeuverKind::Depart
                } else {
                    ManeuverKind::Continue
                },
                modifier: None,
                road_name: None,
                distance_m: segment,
                duration_s: segment / (self.speed_kmh / 3.6),
            });
        }
        steps.push(RouteStep {
            instruction: "Arrive at destination".into(),
            maneuver: ManeuverKind::Arrive,
            modifier: None,
            road_name: None,
            distance_m: 0.0,
            duration_s: 0.0,
        });
        Ok(Route {
            geometry,
            distance_m,
            duration_s,
            steps,
        })
    }
}

/// OSRM client (blocking; call it from a blocking context).
pub struct OsrmRouting {
    base_url: String,
    client: reqwest::blocking::Client,
}

impl OsrmRouting {
    pub fn new(base_url: impl Into<String>) -> Result<Self, DomainError> {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .user_agent(concat!("pekwaab/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        Ok(Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            client,
        })
    }

    fn request_url(&self, waypoints: &[GeoPoint]) -> String {
        let coordinates = waypoints
            .iter()
            .map(|point| format!("{:.6},{:.6}", point.lon, point.lat))
            .collect::<Vec<_>>()
            .join(";");
        format!(
            "{}/route/v1/driving/{coordinates}?overview=full&geometries=geojson&steps=true",
            self.base_url
        )
    }
}

impl RoutingProvider for OsrmRouting {
    fn alternatives(&self, waypoints: &[GeoPoint]) -> Result<Vec<Route>, DomainError> {
        if waypoints.len() < 2 {
            return Err(DomainError::Validation(
                "at least two waypoints are required".into(),
            ));
        }
        let url = format!("{}&alternatives=3", self.request_url(waypoints));
        let response = self
            .client
            .get(url)
            .send()
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        let status = response.status();
        let body = response
            .text()
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        if !status.is_success() {
            return Err(DomainError::Upstream(format!("OSRM returned {status}")));
        }
        parse_osrm_routes(&body)
    }

    fn route(&self, waypoints: &[GeoPoint]) -> Result<Route, DomainError> {
        if waypoints.len() < 2 {
            return Err(DomainError::Validation(
                "at least two waypoints are required".into(),
            ));
        }
        let response = self
            .client
            .get(self.request_url(waypoints))
            .send()
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        let status = response.status();
        let body = response
            .text()
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        if !status.is_success() {
            return Err(DomainError::Upstream(format!("OSRM returned {status}")));
        }
        parse_osrm_json(&body)
    }
}

#[derive(Debug, Deserialize)]
struct OsrmResponse {
    code: String,
    #[serde(default)]
    routes: Vec<OsrmRoute>,
}

#[derive(Debug, Deserialize)]
struct OsrmRoute {
    distance: f64,
    duration: f64,
    geometry: OsrmGeometry,
    #[serde(default)]
    legs: Vec<OsrmLeg>,
}

#[derive(Debug, Deserialize)]
struct OsrmLeg {
    #[serde(default)]
    steps: Vec<OsrmStep>,
}

#[derive(Debug, Deserialize)]
struct OsrmStep {
    #[serde(default)]
    distance: f64,
    #[serde(default)]
    duration: f64,
    #[serde(default)]
    name: Option<String>,
    maneuver: OsrmManeuver,
}

#[derive(Debug, Deserialize)]
struct OsrmManeuver {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    modifier: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OsrmGeometry {
    coordinates: Vec<[f64; 2]>,
}

/// Parses an OSRM `/route/v1` answer into a [`Route`].
pub fn parse_osrm_routes(body: &str) -> Result<Vec<Route>, DomainError> {
    let parsed: OsrmResponse =
        serde_json::from_str(body).map_err(|error| DomainError::Upstream(error.to_string()))?;
    if parsed.code != "Ok" {
        return Err(DomainError::Upstream(format!(
            "OSRM error: {}",
            parsed.code
        )));
    }
    if parsed.routes.is_empty() {
        return Err(DomainError::Upstream("OSRM returned no routes".into()));
    }
    let mut routes = Vec::new();
    for route in parsed.routes {
        routes.push(convert_route(route)?);
    }
    Ok(routes)
}

fn convert_route(route: OsrmRoute) -> Result<Route, DomainError> {
    let coordinates = route.geometry.coordinates;
    if coordinates.len() < 2 {
        return Err(DomainError::Upstream(
            "OSRM route has fewer than two points".into(),
        ));
    }
    let geometry = coordinates
        .into_iter()
        .map(|pair| GeoPoint {
            lat: pair.get(1).copied().unwrap_or(0.0),
            lon: pair.first().copied().unwrap_or(0.0),
            altitude_m: None,
            timestamp_ms: 0,
        })
        .collect();
    Ok(Route {
        geometry,
        distance_m: route.distance,
        duration_s: route.duration,
        steps: Vec::new(),
    })
}

fn parse_osrm_json(body: &str) -> Result<Route, DomainError> {
    let response: OsrmResponse = serde_json::from_str(body)
        .map_err(|error| DomainError::Upstream(format!("invalid OSRM answer: {error}")))?;
    if response.code != "Ok" {
        return Err(DomainError::Upstream(format!(
            "OSRM code {}",
            response.code
        )));
    }
    let route = response
        .routes
        .into_iter()
        .next()
        .ok_or_else(|| DomainError::Upstream("OSRM returned no route".into()))?;
    let geometry = route
        .geometry
        .coordinates
        .into_iter()
        .map(|[lon, lat]| GeoPoint {
            lat,
            lon,
            altitude_m: None,
            timestamp_ms: 0,
        })
        .collect();
    let steps = route
        .legs
        .into_iter()
        .flat_map(|leg| leg.steps)
        .map(|step| {
            let (maneuver, modifier) = maneuver_of(&step.maneuver);
            let instruction = instruction_of(maneuver, modifier, step.name.as_deref());
            RouteStep {
                instruction,
                maneuver,
                modifier,
                road_name: step.name.filter(|name| !name.trim().is_empty()),
                distance_m: step.distance,
                duration_s: step.duration,
            }
        })
        .collect();
    let parsed = Route {
        geometry,
        distance_m: route.distance,
        duration_s: route.duration,
        steps,
    };
    parsed.validate()?;
    Ok(parsed)
}

fn maneuver_of(maneuver: &OsrmManeuver) -> (ManeuverKind, Option<TurnModifier>) {
    let modifier = maneuver
        .modifier
        .as_deref()
        .and_then(|modifier| match modifier {
            "left" => Some(TurnModifier::Left),
            "right" => Some(TurnModifier::Right),
            "slight left" => Some(TurnModifier::SlightLeft),
            "slight right" => Some(TurnModifier::SlightRight),
            "sharp left" => Some(TurnModifier::SharpLeft),
            "sharp right" => Some(TurnModifier::SharpRight),
            "straight" => Some(TurnModifier::Straight),
            "uturn" => Some(TurnModifier::UTurn),
            _ => None,
        });
    let kind = match maneuver.kind.as_str() {
        "depart" => ManeuverKind::Depart,
        "turn" => ManeuverKind::Turn,
        "continue" | "new name" => ManeuverKind::Continue,
        "merge" => ManeuverKind::Merge,
        "fork" => ManeuverKind::Fork,
        "roundabout" | "rotary" => ManeuverKind::Roundabout,
        "on ramp" | "off ramp" | "ramp" => ManeuverKind::Ramp,
        "arrive" => ManeuverKind::Arrive,
        _ => ManeuverKind::Unknown,
    };
    (kind, modifier)
}

fn instruction_of(
    maneuver: ManeuverKind,
    modifier: Option<TurnModifier>,
    road: Option<&str>,
) -> String {
    let base = match maneuver {
        ManeuverKind::Depart => "Depart",
        ManeuverKind::Turn => match modifier {
            Some(TurnModifier::Left) => "Turn left",
            Some(TurnModifier::Right) => "Turn right",
            Some(TurnModifier::SlightLeft) => "Turn slightly left",
            Some(TurnModifier::SlightRight) => "Turn slightly right",
            Some(TurnModifier::SharpLeft) => "Turn sharply left",
            Some(TurnModifier::SharpRight) => "Turn sharply right",
            Some(TurnModifier::UTurn) => "Make a U-turn",
            _ => "Turn",
        },
        ManeuverKind::Continue => "Continue",
        ManeuverKind::NewName => "Continue",
        ManeuverKind::Merge => "Merge",
        ManeuverKind::Fork => "Keep at the fork",
        ManeuverKind::Roundabout => "Take the roundabout",
        ManeuverKind::Ramp => "Take the ramp",
        ManeuverKind::Arrive => "Arrive at destination",
        ManeuverKind::Unknown => "Continue",
    };
    match (maneuver, road) {
        (ManeuverKind::Arrive | ManeuverKind::Depart, _) => base.to_string(),
        (_, Some(name)) if !name.trim().is_empty() => format!("{base} onto {name}"),
        _ => base.to_string(),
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
    fn straight_line_interpolates_and_measures() {
        let route = StraightLineRouting::default()
            .route(&[point(-23.5, -46.6), point(-23.4, -46.5)])
            .unwrap();
        assert!(route.geometry.len() >= 2);
        assert!(route.distance_m > 10_000.0);
        assert!(route.duration_s > 0.0);
        assert!(route.validate().is_ok());
    }

    #[test]
    fn straight_line_rejects_one_waypoint() {
        assert!(StraightLineRouting::default()
            .route(&[point(0.0, 0.0)])
            .is_err());
    }

    #[test]
    fn parses_osrm_geojson() {
        let body = r#"{
      "code": "Ok",
      "routes": [{
        "distance": 1234.5,
        "duration": 120.0,
        "geometry": {"type": "LineString", "coordinates": [[-46.6, -23.5], [-46.5, -23.4]]}
      }]
    }"#;
        let route = parse_osrm_json(body).unwrap();
        assert_eq!(route.distance_m, 1234.5);
        assert_eq!(route.geometry.len(), 2);
        assert!((route.geometry[0].lon + 46.6).abs() < 1e-9);
    }

    #[test]
    fn parses_steps_with_maneuvers() {
        let body = r#"{
          "code": "Ok",
          "routes": [{
            "distance": 1234.5,
            "duration": 120.0,
            "geometry": {"type": "LineString", "coordinates": [[-46.6, -23.5], [-46.5, -23.4]]},
            "legs": [{"steps": [
              {"distance": 500.0, "duration": 60.0, "name": "Rua A",
               "maneuver": {"type": "depart", "modifier": "right"}},
              {"distance": 700.0, "duration": 60.0, "name": "Rua B",
               "maneuver": {"type": "turn", "modifier": "left"}},
              {"distance": 0.0, "duration": 0.0, "name": "",
               "maneuver": {"type": "arrive"}}
            ]}]
          }]
        }"#;
        let route = parse_osrm_json(body).unwrap();
        assert_eq!(route.steps.len(), 3);
        assert_eq!(route.steps[0].maneuver, ManeuverKind::Depart);
        assert_eq!(route.steps[1].maneuver, ManeuverKind::Turn);
        assert_eq!(route.steps[1].modifier, Some(TurnModifier::Left));
        assert!(route.steps[1].instruction.contains("Rua B"));
        assert_eq!(route.steps[2].maneuver, ManeuverKind::Arrive);
    }

    #[test]
    fn demo_route_has_steps() {
        let route = StraightLineRouting::default()
            .route(&[point(-23.5, -46.6), point(-23.4, -46.5)])
            .unwrap();
        assert!(!route.steps.is_empty());
        assert_eq!(route.steps.last().unwrap().maneuver, ManeuverKind::Arrive);
        assert!(route.validate().is_ok());
    }

    #[test]
    fn rejects_no_route() {
        let body = r#"{"code": "NoRoute", "routes": []}"#;
        assert!(parse_osrm_json(body).is_err());
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_osrm_json("not json").is_err());
    }
}
