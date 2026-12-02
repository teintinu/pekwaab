//! HTTP adapter: maps the API contract to domain use cases. No business rules live here.

use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use pekwaab_domain::entities::{GeoPoint, Hazard, HazardKind, VehicleProfile};
use pekwaab_domain::ports::{
    ChargingStationProvider, Clock, HazardRepository, TrafficProvider, VehicleRepository,
};
use pekwaab_domain::use_cases::{
    EstimateEnergy, HazardVote, ListHazards, ListTraffic, PlanCharging, ReportHazard, VoteHazard,
};
use pekwaab_domain::{DomainError, DomainResult};
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;

/// Everything the HTTP layer needs; the binary wires concrete adapters.
#[derive(Clone)]
pub struct AppState {
    pub vehicles: Arc<dyn VehicleRepository>,
    pub hazards: Arc<dyn HazardRepository>,
    pub stations: Arc<dyn ChargingStationProvider>,
    pub traffic: Arc<dyn TrafficProvider>,
    pub clock: Arc<dyn Clock>,
}

impl AppState {
    pub fn new(
        vehicles: Arc<dyn VehicleRepository>,
        hazards: Arc<dyn HazardRepository>,
        stations: Arc<dyn ChargingStationProvider>,
        traffic: Arc<dyn TrafficProvider>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            vehicles,
            hazards,
            stations,
            traffic,
            clock,
        }
    }
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/vehicle", get(get_vehicle).put(put_vehicle))
        .route("/v1/trips/estimate", post(estimate))
        .route("/v1/hazards", get(list_hazards).post(report_hazard))
        .route("/v1/hazards/{id}/votes", post(vote_hazard))
        .route("/v1/charging/stations", get(charging_stations))
        .route("/v1/charging/plan", post(plan_charging))
        .route("/v1/traffic", get(list_traffic))
        .route("/v1/obd2/status", get(obd2_status))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

#[derive(Debug, Serialize)]
struct Health {
    status: &'static str,
    version: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

fn to_response(error: DomainError) -> Response {
    let status = match error {
        DomainError::Validation(_) => StatusCode::BAD_REQUEST,
        DomainError::NotFound(_) => StatusCode::NOT_FOUND,
        DomainError::Conflict(_) => StatusCode::CONFLICT,
        DomainError::Upstream(_) => StatusCode::BAD_GATEWAY,
    };
    (
        status,
        Json(serde_json::json!({ "error": error.to_string() })),
    )
        .into_response()
}

async fn get_vehicle(State(state): State<AppState>) -> Response {
    match state.vehicles.get() {
        Some(profile) => Json(profile).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "vehicle not configured" })),
        )
            .into_response(),
    }
}

async fn put_vehicle(
    State(state): State<AppState>,
    Json(profile): Json<VehicleProfile>,
) -> Response {
    match state.vehicles.save(&profile) {
        Ok(()) => Json(profile).into_response(),
        Err(error) => to_response(error),
    }
}

#[derive(Debug, Deserialize)]
struct EstimateRequest {
    points: Vec<GeoPoint>,
}

async fn estimate(State(state): State<AppState>, Json(request): Json<EstimateRequest>) -> Response {
    let Some(vehicle) = state.vehicles.get() else {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "vehicle not configured" })),
        )
            .into_response();
    };
    match EstimateEnergy.execute(&vehicle, &request.points) {
        Ok(estimate) => Json(estimate).into_response(),
        Err(error) => to_response(error),
    }
}

#[derive(Debug, Deserialize)]
struct BboxQuery {
    bbox: String,
}

fn parse_bbox(raw: &str) -> DomainResult<(f64, f64, f64, f64)> {
    let values: Vec<f64> = raw
        .split(',')
        .map(|part| part.trim().parse::<f64>())
        .collect::<Result<_, _>>()
        .map_err(|_| DomainError::Validation("bbox must be minLon,minLat,maxLon,maxLat".into()))?;
    if values.len() != 4 {
        return Err(DomainError::Validation("bbox must have four values".into()));
    }
    let (min_lon, min_lat, max_lon, max_lat) = (values[0], values[1], values[2], values[3]);
    if min_lat > max_lat || min_lon > max_lon {
        return Err(DomainError::Validation("bbox min must be <= max".into()));
    }
    Ok((min_lat, min_lon, max_lat, max_lon))
}

async fn list_hazards(State(state): State<AppState>, Query(query): Query<BboxQuery>) -> Response {
    let (min_lat, min_lon, max_lat, max_lon) = match parse_bbox(&query.bbox) {
        Ok(bbox) => bbox,
        Err(error) => return to_response(error),
    };
    let use_case = ListHazards {
        hazards: state.hazards.as_ref(),
        clock: state.clock.as_ref(),
    };
    match use_case.execute(min_lat, min_lon, max_lat, max_lon) {
        Ok(hazards) => Json(hazards).into_response(),
        Err(error) => to_response(error),
    }
}

#[derive(Debug, Deserialize)]
struct ReportRequest {
    kind: HazardKind,
    lat: f64,
    lon: f64,
    #[serde(default)]
    altitude_m: Option<f64>,
    #[serde(default)]
    timestamp_ms: Option<u64>,
}

async fn report_hazard(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ReportRequest>,
) -> Response {
    let idempotency_key = headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.is_empty());
    let point = GeoPoint {
        lat: request.lat,
        lon: request.lon,
        altitude_m: request.altitude_m,
        timestamp_ms: request.timestamp_ms.unwrap_or_else(|| state.clock.now_ms()),
    };
    let use_case = ReportHazard {
        hazards: state.hazards.as_ref(),
        clock: state.clock.as_ref(),
    };
    match use_case.execute(request.kind, point, idempotency_key) {
        Ok(hazard) => (StatusCode::CREATED, Json(hazard)).into_response(),
        Err(error) => to_response(error),
    }
}

#[derive(Debug, Deserialize)]
struct VoteRequest {
    vote: String,
}

async fn vote_hazard(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    Json(request): Json<VoteRequest>,
) -> Response {
    let vote = match request.vote.as_str() {
        "confirm" => HazardVote::Confirm,
        "deny" => HazardVote::Deny,
        other => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": format!("unknown vote: {other}") })),
            )
                .into_response()
        }
    };
    let use_case = VoteHazard {
        hazards: state.hazards.as_ref(),
        clock: state.clock.as_ref(),
    };
    match use_case.execute(id, vote) {
        Ok(hazard) => Json(hazard).into_response(),
        Err(error) => to_response(error),
    }
}

async fn list_traffic(State(state): State<AppState>, Query(query): Query<BboxQuery>) -> Response {
    let (min_lat, min_lon, max_lat, max_lon) = match parse_bbox(&query.bbox) {
        Ok(bbox) => bbox,
        Err(error) => return to_response(error),
    };
    let use_case = ListTraffic {
        provider: state.traffic.as_ref(),
        clock: state.clock.as_ref(),
    };
    match use_case.execute(min_lat, min_lon, max_lat, max_lon) {
        Ok(incidents) => Json(incidents).into_response(),
        Err(error) => to_response(error),
    }
}

async fn charging_stations(
    State(state): State<AppState>,
    Query(query): Query<BboxQuery>,
) -> Response {
    let (min_lat, min_lon, max_lat, max_lon) = match parse_bbox(&query.bbox) {
        Ok(bbox) => bbox,
        Err(error) => return to_response(error),
    };
    match state
        .stations
        .stations_bbox(min_lat, min_lon, max_lat, max_lon)
    {
        Ok(stations) => Json(stations).into_response(),
        Err(error) => to_response(error),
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
    State(state): State<AppState>,
    Json(request): Json<PlanRequest>,
) -> Response {
    let Some(vehicle) = state.vehicles.get() else {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "vehicle not configured" })),
        )
            .into_response();
    };
    let use_case = PlanCharging {
        stations: state.stations.as_ref(),
    };
    match use_case.execute(
        &vehicle,
        &request.points,
        request.reserve_percent,
        request.start_soc_percent,
    ) {
        Ok(plan) => Json(plan).into_response(),
        Err(error) => to_response(error),
    }
}

#[derive(Debug, Serialize)]
struct Obd2Status {
    connected: bool,
    transport: &'static str,
}

async fn obd2_status() -> Json<Obd2Status> {
    Json(Obd2Status {
        connected: false,
        transport: "none",
    })
}

/// Maps a hazard to its public JSON shape (used by tests and clients).
pub fn hazard_json(hazard: &Hazard) -> serde_json::Value {
    serde_json::to_value(hazard).unwrap_or_default()
}
