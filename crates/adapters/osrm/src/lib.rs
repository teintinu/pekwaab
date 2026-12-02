//! Routing adapters.
//!
//! [`StraightLineRouting`] keeps the whole stack usable offline and in tests.
//! [`OsrmRouting`] talks to an OSRM server (`/route/v1/driving`) and is selected by configuration.

use pekwaab_domain::entities::{haversine_m, GeoPoint, Route};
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
        Ok(Route {
            geometry,
            distance_m,
            duration_s,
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
            "{}/route/v1/driving/{coordinates}?overview=full&geometries=geojson",
            self.base_url
        )
    }
}

impl RoutingProvider for OsrmRouting {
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
}

#[derive(Debug, Deserialize)]
struct OsrmGeometry {
    coordinates: Vec<[f64; 2]>,
}

/// Parses an OSRM `/route/v1` answer into a [`Route`].
pub fn parse_osrm_json(body: &str) -> Result<Route, DomainError> {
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
    let parsed = Route {
        geometry,
        distance_m: route.distance,
        duration_s: route.duration,
    };
    parsed.validate()?;
    Ok(parsed)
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
    fn rejects_no_route() {
        let body = r#"{"code": "NoRoute", "routes": []}"#;
        assert!(parse_osrm_json(body).is_err());
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_osrm_json("not json").is_err());
    }
}
