//! Routing service (port 8085): turns waypoints into a route.
//!
//! The provider (OSRM or the straight-line demo) is injected by the binary; the domain validates the
//! request and the answer.

use std::sync::Arc;

use axum::{
    extract::State as AxumState,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use pekwaab_domain::entities::{
    GeoPoint, PlaceCandidate, SignalState, TollClass, TollPrice, TollProfile, TrafficSignalStatus,
    VehicleKind,
};
use pekwaab_domain::ports::{
    AmenityProvider, NoTolls, NoTrafficSignals, RoutingProvider, TollProvider,
    TrafficSignalProvider,
};
use pekwaab_domain::use_cases::{
    EstimateTolls, FindUpcomingPlaces, InsertNextStop, NextTrafficSignals, PlanRoute,
    PlanRoutePack, RoutePackRequest, UpcomingRequest, DEFAULT_CORRIDOR_M, DEFAULT_TOLL_CORRIDOR_M,
};
use pekwaab_http::{health, to_response};
use serde::Deserialize;

#[derive(Clone)]
pub struct State {
    pub routing: Arc<dyn RoutingProvider>,
    pub amenities: Arc<dyn AmenityProvider>,
    pub tolls: Arc<dyn TollProvider>,
    pub signals: Arc<dyn TrafficSignalProvider>,
}

impl State {
    pub fn new(routing: Arc<dyn RoutingProvider>, amenities: Arc<dyn AmenityProvider>) -> Self {
        Self {
            routing,
            amenities,
            tolls: Arc::new(NoTolls),
            signals: Arc::new(NoTrafficSignals),
        }
    }

    pub fn with_tolls(mut self, tolls: Arc<dyn TollProvider>) -> Self {
        self.tolls = tolls;
        self
    }

    pub fn with_signals(mut self, signals: Arc<dyn TrafficSignalProvider>) -> Self {
        self.signals = signals;
        self
    }
}

pub fn router(state: State) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/route", post(plan_route))
        .route("/v1/route/upcoming", post(upcoming))
        .route("/v1/route/insert-stop", post(insert_stop))
        .route("/v1/route/tolls", post(tolls))
        .route("/v1/route/tolls/price", post(set_toll_price))
        .route("/v1/route/alternatives", post(alternatives))
        .route("/v1/offline/route-pack", post(route_pack))
        .route("/v1/route/signals", post(signals))
        .route("/v1/signals/status", post(update_signal_status))
        .with_state(state)
}

#[derive(Debug, Deserialize)]
struct RouteRequest {
    waypoints: Vec<GeoPoint>,
}

async fn plan_route(
    AxumState(state): AxumState<State>,
    Json(request): Json<RouteRequest>,
) -> Response {
    let provider = state.routing.clone();
    let waypoints = request.waypoints;
    // Providers may block (OSRM uses a blocking client).
    let result = tokio::task::spawn_blocking(move || {
        PlanRoute {
            routing: provider.as_ref(),
        }
        .execute(&waypoints)
    })
    .await;

    match result {
        Ok(Ok(route)) => Json(route).into_response(),
        Ok(Err(error)) => to_response(error),
        Err(join_error) => to_response(pekwaab_domain::DomainError::Upstream(
            join_error.to_string(),
        )),
    }
}

#[derive(Debug, Deserialize)]
struct UpcomingBody {
    waypoints: Vec<GeoPoint>,
    vehicle_kind: VehicleKind,
    #[serde(default)]
    travelled_m: f64,
    #[serde(default)]
    corridor_m: Option<f64>,
    #[serde(default)]
    planned_stops: Vec<PlaceCandidate>,
}

async fn upcoming(AxumState(state): AxumState<State>, Json(body): Json<UpcomingBody>) -> Response {
    let routing = state.routing.clone();
    let waypoints = body.waypoints;
    let route = match tokio::task::spawn_blocking(move || {
        PlanRoute {
            routing: routing.as_ref(),
        }
        .execute(&waypoints)
    })
    .await
    {
        Ok(Ok(route)) => route,
        Ok(Err(error)) => return to_response(error),
        Err(_) => {
            return to_response(pekwaab_domain::DomainError::Upstream(
                "routing task failed".into(),
            ))
        }
    };
    let corridor = body.corridor_m.unwrap_or(DEFAULT_CORRIDOR_M).max(100.0);
    let (min_lat, min_lon, max_lat, max_lon) = bounds(&route.geometry, corridor);
    let amenities = state.amenities.clone();
    let candidates = tokio::task::spawn_blocking(move || {
        amenities
            .candidates(min_lat, min_lon, max_lat, max_lon)
            .unwrap_or_default()
    })
    .await
    .unwrap_or_default();
    let places = match FindUpcomingPlaces.execute(UpcomingRequest {
        route: &route,
        candidates: &candidates,
        planned_stops: &body.planned_stops,
        vehicle: body.vehicle_kind,
        travelled_m: body.travelled_m,
        corridor_m: corridor,
    }) {
        Ok(places) => places,
        Err(error) => return to_response(error),
    };
    Json(serde_json::json!({ "route": route, "places": places })).into_response()
}

#[derive(Debug, Deserialize)]
struct InsertStopBody {
    waypoints: Vec<GeoPoint>,
    stop: GeoPoint,
}

async fn insert_stop(
    AxumState(state): AxumState<State>,
    Json(body): Json<InsertStopBody>,
) -> Response {
    let waypoints = match InsertNextStop.execute(&body.waypoints, body.stop) {
        Ok(waypoints) => waypoints,
        Err(error) => return to_response(error),
    };
    let routing = state.routing.clone();
    match tokio::task::spawn_blocking(move || {
        PlanRoute {
            routing: routing.as_ref(),
        }
        .execute(&waypoints)
    })
    .await
    {
        Ok(Ok(route)) => Json(route).into_response(),
        Ok(Err(error)) => to_response(error),
        Err(_) => to_response(pekwaab_domain::DomainError::Upstream(
            "routing task failed".into(),
        )),
    }
}

fn bounds(points: &[GeoPoint], corridor_m: f64) -> (f64, f64, f64, f64) {
    let lat_delta = corridor_m / 111_000.0 + 0.01;
    let min_lat = points
        .iter()
        .map(|point| point.lat)
        .fold(f64::MAX, f64::min)
        - lat_delta;
    let max_lat = points
        .iter()
        .map(|point| point.lat)
        .fold(f64::MIN, f64::max)
        + lat_delta;
    let lon_delta = lat_delta / 0.5;
    let min_lon = points
        .iter()
        .map(|point| point.lon)
        .fold(f64::MAX, f64::min)
        - lon_delta;
    let max_lon = points
        .iter()
        .map(|point| point.lon)
        .fold(f64::MIN, f64::max)
        + lon_delta;
    (min_lat, min_lon, max_lat, max_lon)
}

#[derive(Debug, Deserialize)]
struct TollRequest {
    waypoints: Vec<GeoPoint>,
    #[serde(default = "default_toll_class")]
    toll_class: TollClass,
    #[serde(default)]
    axles: Option<u8>,
}

fn default_toll_class() -> TollClass {
    TollClass::Car
}

async fn tolls(AxumState(state): AxumState<State>, Json(body): Json<TollRequest>) -> Response {
    if body.waypoints.len() < 2 {
        return to_response(pekwaab_domain::DomainError::Validation(
            "waypoints must contain at least two points".into(),
        ));
    }
    let provider = state.routing.clone();
    let route = match tokio::task::spawn_blocking(move || {
        PlanRoute {
            routing: provider.as_ref(),
        }
        .execute(&body.waypoints)
    })
    .await
    {
        Ok(Ok(route)) => route,
        Ok(Err(error)) => return to_response(error),
        Err(_) => {
            return to_response(pekwaab_domain::DomainError::Upstream(
                "routing task failed".into(),
            ))
        }
    };
    let (min_lat, min_lon, max_lat, max_lon) = bounds(&route.geometry, DEFAULT_TOLL_CORRIDOR_M);
    let provider = state.tolls.clone();
    let plazas = tokio::task::spawn_blocking(move || {
        provider
            .plazas(min_lat, min_lon, max_lat, max_lon)
            .unwrap_or_default()
    })
    .await
    .unwrap_or_default();
    let profile = TollProfile {
        class: body.toll_class,
        axles: body.axles,
    };
    match EstimateTolls.execute(&route, &plazas, profile, DEFAULT_TOLL_CORRIDOR_M * 2.0) {
        Ok(estimate) => {
            Json(serde_json::json!({ "route": route, "tolls": estimate })).into_response()
        }
        Err(error) => to_response(error),
    }
}

#[derive(Debug, Deserialize)]
struct AlternativesRequest {
    waypoints: Vec<GeoPoint>,
}

async fn alternatives(
    AxumState(state): AxumState<State>,
    Json(body): Json<AlternativesRequest>,
) -> Response {
    let provider = state.routing.clone();
    let waypoints = body.waypoints;
    match tokio::task::spawn_blocking(move || provider.alternatives(&waypoints)).await {
        Ok(Ok(routes)) => Json(serde_json::json!({ "routes": routes })).into_response(),
        Ok(Err(error)) => to_response(error),
        Err(_) => to_response(pekwaab_domain::DomainError::Upstream(
            "routing task failed".into(),
        )),
    }
}

async fn route_pack(Json(request): Json<RoutePackRequest>) -> Response {
    match PlanRoutePack.execute(request) {
        Ok(plan) => Json(plan).into_response(),
        Err(error) => to_response(error),
    }
}

async fn signals(AxumState(state): AxumState<State>, Json(body): Json<RouteRequest>) -> Response {
    if body.waypoints.len() < 2 {
        return to_response(pekwaab_domain::DomainError::Validation(
            "waypoints must contain at least two points".into(),
        ));
    }
    let provider = state.routing.clone();
    let route = match tokio::task::spawn_blocking(move || {
        PlanRoute {
            routing: provider.as_ref(),
        }
        .execute(&body.waypoints)
    })
    .await
    {
        Ok(Ok(route)) => route,
        Ok(Err(error)) => return to_response(error),
        Err(_) => {
            return to_response(pekwaab_domain::DomainError::Upstream(
                "routing task failed".into(),
            ))
        }
    };
    let (min_lat, min_lon, max_lat, max_lon) = bounds(&route.geometry, 100.0);
    let provider = state.signals.clone();
    let signals = tokio::task::spawn_blocking(move || {
        provider
            .signals(min_lat, min_lon, max_lat, max_lon)
            .unwrap_or_default()
    })
    .await
    .unwrap_or_default();
    match NextTrafficSignals.execute(&route, &signals, &[], 10) {
        Ok(upcoming) => {
            Json(serde_json::json!({ "route": route, "signals": upcoming })).into_response()
        }
        Err(error) => to_response(error),
    }
}

#[derive(Debug, Deserialize)]
struct SignalStatusBody {
    signal_id: String,
    state: String,
    #[serde(default = "default_signal_source")]
    source: String,
}

fn default_signal_source() -> String {
    "community".into()
}

async fn update_signal_status(
    AxumState(state): AxumState<State>,
    Json(body): Json<SignalStatusBody>,
) -> Response {
    let signal_state = match body.state.as_str() {
        "red" => SignalState::Red,
        "yellow" => SignalState::Yellow,
        "green" => SignalState::Green,
        _ => {
            return to_response(pekwaab_domain::DomainError::Validation(
                "state must be red, yellow or green".into(),
            ))
        }
    };
    let status = TrafficSignalStatus {
        signal_id: body.signal_id,
        state: signal_state,
        updated_at_ms: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or(0),
        source: body.source,
    };
    let provider = state.signals.clone();
    match tokio::task::spawn_blocking(move || provider.update_status(&status)).await {
        Ok(Ok(())) => Json(serde_json::json!({ "status": "ok" })).into_response(),
        Ok(Err(error)) => to_response(error),
        Err(_) => to_response(pekwaab_domain::DomainError::Upstream(
            "signal status update failed".into(),
        )),
    }
}

#[derive(Debug, Deserialize)]
struct TollPriceRequest {
    plaza_id: String,
    class: TollClass,
    #[serde(default)]
    axles: Option<u8>,
    amount_cents: u64,
    #[serde(default = "brl")]
    currency: String,
}

fn brl() -> String {
    "BRL".into()
}

async fn set_toll_price(
    AxumState(state): AxumState<State>,
    Json(request): Json<TollPriceRequest>,
) -> Response {
    let provider = state.tolls.clone();
    let plaza_id = request.plaza_id;
    let price = TollPrice {
        class: request.class,
        axles: request.axles,
        amount_cents: Some(request.amount_cents),
        currency: request.currency,
    };
    match tokio::task::spawn_blocking(move || provider.store_price(&plaza_id, &price)).await {
        Ok(Ok(())) => Json(serde_json::json!({ "status": "ok" })).into_response(),
        Ok(Err(error)) => to_response(error),
        Err(_) => to_response(pekwaab_domain::DomainError::Upstream(
            "toll price task failed".into(),
        )),
    }
}
