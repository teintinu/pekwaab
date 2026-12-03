//! Charging service (port 8082): stations and charging plans.
//!
//! It owns [`ChargingStationProvider`]. The vehicle profile belongs to the trips service, so charging
//! asks for it over HTTP instead of sharing a repository across bounded contexts. A missing profile is
//! still the documented 404; a trips outage or malformed answer becomes a clear 502.

use std::sync::Arc;

use axum::{
    extract::{Query, State as AxumState},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use pekwaab_domain::entities::{GeoPoint, VehicleProfile};
use pekwaab_domain::ports::{ChargingStationProvider, FuelStationProvider, NoFuelStations};
use pekwaab_domain::use_cases::{PlanCharging, PlanFuel};
use pekwaab_domain::DomainError;
use pekwaab_http::{error_response, health, parse_bbox, to_response, upstream_client, BboxQuery};
use serde::Deserialize;

/// Collaborators of the charging HTTP adapter.
#[derive(Clone)]
pub struct State {
    pub stations: Arc<dyn ChargingStationProvider>,
    pub fuel_stations: Arc<dyn FuelStationProvider>,
    trips_url: String,
    client: reqwest::Client,
}

impl State {
    /// Creates the state with a shared HTTP client for the trips lookup.
    pub fn new(
        stations: Arc<dyn ChargingStationProvider>,
        trips_url: impl Into<String>,
    ) -> Result<Self, reqwest::Error> {
        Ok(Self {
            stations,
            fuel_stations: Arc::new(NoFuelStations),
            trips_url: trips_url.into().trim_end_matches('/').to_string(),
            client: upstream_client()?,
        })
    }

    pub fn with_fuel(mut self, fuel_stations: Arc<dyn FuelStationProvider>) -> Self {
        self.fuel_stations = fuel_stations;
        self
    }
}

/// Builds the service router; the binary supplies the provider and trips URL.
pub fn router(state: State) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/charging/stations", get(charging_stations))
        .route("/v1/charging/plan", post(plan_charging))
        .route("/v1/fuel/plan", post(plan_fuel))
        .with_state(state)
}

async fn charging_stations(
    AxumState(state): AxumState<State>,
    Query(query): Query<BboxQuery>,
) -> Response {
    let (min_lat, min_lon, max_lat, max_lon) = match parse_bbox(&query.bbox) {
        Ok(bbox) => bbox,
        Err(error) => return to_response(error),
    };
    let stations = state.stations.clone();
    match tokio::task::spawn_blocking(move || {
        stations.stations_bbox(min_lat, min_lon, max_lat, max_lon)
    })
    .await
    {
        Ok(Ok(stations)) => Json(stations).into_response(),
        Ok(Err(error)) => to_response(error),
        Err(_) => to_response(DomainError::Upstream("charging query failed".into())),
    }
}

#[derive(Debug, Deserialize)]
struct PlanRequest {
    points: Vec<GeoPoint>,
    #[serde(default = "default_reserve")]
    reserve_percent: f64,
    #[serde(default = "default_soc")]
    start_soc_percent: f64,
}

fn default_reserve() -> f64 {
    10.0
}

fn default_soc() -> f64 {
    80.0
}

async fn plan_charging(
    AxumState(state): AxumState<State>,
    Json(request): Json<PlanRequest>,
) -> Response {
    let vehicle = match fetch_vehicle(&state).await {
        Ok(Some(vehicle)) => vehicle,
        Ok(None) => return error_response(StatusCode::NOT_FOUND, "vehicle not configured"),
        Err(detail) => return to_response(DomainError::Upstream(detail)),
    };
    let stations = state.stations.clone();
    let points = request.points;
    let result = tokio::task::spawn_blocking(move || {
        PlanCharging {
            stations: stations.as_ref(),
        }
        .execute(
            &vehicle,
            &points,
            request.reserve_percent,
            request.start_soc_percent,
        )
    })
    .await;
    match result {
        Ok(Ok(plan)) => Json(plan).into_response(),
        Ok(Err(error)) => to_response(error),
        Err(_) => to_response(DomainError::Upstream("charging plan failed".into())),
    }
}

/// Reads the current profile from trips. `Ok(None)` preserves the documented "not configured" 404.
async fn fetch_vehicle(state: &State) -> Result<Option<VehicleProfile>, String> {
    let url = format!("{}/v1/vehicle", state.trips_url);
    let response = state
        .client
        .get(url)
        .send()
        .await
        .map_err(|error| format!("trips service unreachable: {error}"))?;
    let status = response.status();
    if status.as_u16() == StatusCode::NOT_FOUND.as_u16() {
        return Ok(None);
    }
    if !status.is_success() {
        return Err(format!("trips service returned {status}"));
    }
    response
        .json::<VehicleProfile>()
        .await
        .map(Some)
        .map_err(|error| format!("trips service returned an invalid profile: {error}"))
}

async fn plan_fuel(
    AxumState(state): AxumState<State>,
    Json(request): Json<PlanRequest>,
) -> Response {
    let vehicle = match fetch_vehicle(&state).await {
        Ok(Some(vehicle)) => vehicle,
        Ok(None) => return error_response(StatusCode::NOT_FOUND, "vehicle not configured"),
        Err(detail) => return to_response(DomainError::Upstream(detail)),
    };
    let provider = state.fuel_stations.clone();
    let points = request.points;
    match tokio::task::spawn_blocking(move || {
        PlanFuel {
            stations: provider.as_ref(),
        }
        .execute(&vehicle, &points, request.reserve_percent)
    })
    .await
    {
        Ok(Ok(plan)) => Json(plan).into_response(),
        Ok(Err(error)) => to_response(error),
        Err(_) => to_response(DomainError::Upstream("fuel plan failed".into())),
    }
}
