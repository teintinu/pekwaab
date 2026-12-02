//! Hazards service (port 8083): community road hazards and their votes.
//!
//! It owns [`HazardRepository`] and the clock, so hazard TTLs and dedupe stay in one writer.

use std::sync::Arc;

use axum::{
    extract::{Path, Query, State as AxumState},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use pekwaab_domain::entities::{GeoPoint, HazardKind};
use pekwaab_domain::ports::{Clock, HazardRepository};
use pekwaab_domain::use_cases::{
    DrivingContext, EvaluateHazardAlerts, HazardVote, ListHazards, ReportHazard, VoteHazard,
    DEFAULT_LOOKAHEAD_M, MAX_LOOKAHEAD_M,
};
use pekwaab_http::{error_response, health, parse_bbox, to_response, BboxQuery};
use serde::Deserialize;

/// Collaborators of the hazards HTTP adapter.
#[derive(Clone)]
pub struct State {
    pub hazards: Arc<dyn HazardRepository>,
    pub clock: Arc<dyn Clock>,
}

impl State {
    pub fn new(hazards: Arc<dyn HazardRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { hazards, clock }
    }
}

/// Builds the service router; the binary supplies the adapters.
pub fn router(state: State) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/hazards", get(list_hazards).post(report_hazard))
        .route("/v1/hazards/{id}/votes", post(vote_hazard))
        .route("/v1/alerts", get(alerts))
        .with_state(state)
}

async fn list_hazards(
    AxumState(state): AxumState<State>,
    Query(query): Query<BboxQuery>,
) -> Response {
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
    AxumState(state): AxumState<State>,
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
    AxumState(state): AxumState<State>,
    Path(id): Path<uuid::Uuid>,
    Json(request): Json<VoteRequest>,
) -> Response {
    let vote = match request.vote.as_str() {
        "confirm" => HazardVote::Confirm,
        "deny" => HazardVote::Deny,
        other => return error_response(StatusCode::BAD_REQUEST, format!("unknown vote: {other}")),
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

#[derive(Debug, Deserialize)]
struct AlertQuery {
    lat: f64,
    lon: f64,
    #[serde(default)]
    heading: Option<f64>,
    #[serde(default)]
    speed_mps: Option<f64>,
    #[serde(default)]
    lookahead_m: Option<f64>,
}

/// Hazards ahead of a moving driver, filtered by the domain rule.
async fn alerts(AxumState(state): AxumState<State>, Query(query): Query<AlertQuery>) -> Response {
    let now = state.clock.now_ms();
    let lookahead = query.lookahead_m.unwrap_or(DEFAULT_LOOKAHEAD_M);
    let bounded = lookahead.clamp(1.0, MAX_LOOKAHEAD_M);
    let lat_delta = bounded / 111_000.0;
    let lon_delta = lat_delta / query.lat.to_radians().cos().abs().max(0.01);
    let hazards = state.hazards.list_bbox(
        query.lat - lat_delta,
        query.lon - lon_delta,
        query.lat + lat_delta,
        query.lon + lon_delta,
    );
    let context = DrivingContext {
        position: GeoPoint {
            lat: query.lat,
            lon: query.lon,
            altitude_m: None,
            timestamp_ms: now,
        },
        heading_deg: query.heading,
        speed_mps: query.speed_mps,
    };
    match EvaluateHazardAlerts.execute(context, now, &hazards, lookahead) {
        Ok(alerts) => Json(alerts).into_response(),
        Err(error) => to_response(error),
    }
}
