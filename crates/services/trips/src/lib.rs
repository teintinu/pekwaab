//! Trips service (port 8081): the vehicle profile and energy estimates.
//!
//! It owns [`VehicleRepository`]; no other service reads or writes the profile directly. Charging
//! asks for it over HTTP, which keeps one writer for the bounded context.

use std::sync::Arc;

use axum::{
    extract::{Query, State as AxumState},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use pekwaab_domain::entities::{search_vehicle_models, GeoPoint, Obd2Telemetry, VehicleProfile};
use pekwaab_domain::ports::{EnergyPriceProvider, NoEnergyPrices, VehicleRepository};
use pekwaab_domain::use_cases::{ApplyTelemetry, EstimateEnergy, ForecastTrip};
use pekwaab_http::{error_response, health, to_response};
use serde::Deserialize;

mod catalog;

/// Collaborators of the trips HTTP adapter.
#[derive(Clone)]
pub struct State {
    pub vehicles: Arc<dyn VehicleRepository>,
    pub prices: Arc<dyn EnergyPriceProvider>,
}

impl State {
    pub fn new(vehicles: Arc<dyn VehicleRepository>) -> Self {
        Self {
            vehicles,
            prices: Arc::new(NoEnergyPrices),
        }
    }

    pub fn with_prices(mut self, prices: Arc<dyn EnergyPriceProvider>) -> Self {
        self.prices = prices;
        self
    }
}

/// Builds the service router; the binary supplies the adapter.
pub fn router(state: State) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/vehicle", get(get_vehicle).put(put_vehicle))
        .route("/v1/vehicle-models", get(vehicle_models))
        .route("/v1/trips/estimate", post(estimate))
        .route("/v1/trips/forecast", post(forecast))
        .route("/v1/obd2/telemetry", post(apply_telemetry))
        .with_state(state)
}

#[derive(Debug, Deserialize)]
struct CatalogQuery {
    #[serde(default)]
    q: String,
}

async fn vehicle_models(Query(query): Query<CatalogQuery>) -> Response {
    let models = search_vehicle_models(&catalog::models(), &query.q, 20);
    Json(models).into_response()
}

async fn get_vehicle(AxumState(state): AxumState<State>) -> Response {
    match state.vehicles.get() {
        Some(profile) => Json(profile).into_response(),
        None => error_response(StatusCode::NOT_FOUND, "vehicle not configured"),
    }
}

async fn put_vehicle(
    AxumState(state): AxumState<State>,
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

async fn estimate(
    AxumState(state): AxumState<State>,
    Json(request): Json<EstimateRequest>,
) -> Response {
    let Some(vehicle) = state.vehicles.get() else {
        return error_response(StatusCode::NOT_FOUND, "vehicle not configured");
    };
    match EstimateEnergy.execute(&vehicle, &request.points) {
        Ok(estimate) => Json(estimate).into_response(),
        Err(error) => to_response(error),
    }
}

/// Applies a Bluetooth OBD-II sample to the stored profile (currently the state of charge).
async fn apply_telemetry(
    AxumState(state): AxumState<State>,
    Json(telemetry): Json<Obd2Telemetry>,
) -> Response {
    let Some(mut profile) = state.vehicles.get() else {
        return error_response(StatusCode::NOT_FOUND, "vehicle not configured");
    };
    if let Err(error) = ApplyTelemetry.execute(&mut profile, &telemetry) {
        return to_response(error);
    }
    match state.vehicles.save(&profile) {
        Ok(()) => Json(profile).into_response(),
        Err(error) => to_response(error),
    }
}

#[derive(Debug, Deserialize)]
struct ForecastRequest {
    distance_m: f64,
    duration_s: f64,
    #[serde(default = "br_region")]
    region: String,
    #[serde(default)]
    lat: Option<f64>,
    #[serde(default)]
    lon: Option<f64>,
}

fn br_region() -> String {
    "BR".into()
}

async fn forecast(
    AxumState(state): AxumState<State>,
    Json(request): Json<ForecastRequest>,
) -> Response {
    let Some(vehicle) = state.vehicles.get() else {
        return error_response(StatusCode::NOT_FOUND, "vehicle not configured");
    };
    let provider = state.prices.clone();
    let region = request.region;
    let point = request.lat.zip(request.lon);
    let prices = tokio::task::spawn_blocking(move || provider.prices(&region, point))
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or_default();
    match ForecastTrip.execute(&vehicle, request.distance_m, request.duration_s, &prices) {
        Ok(forecast) => Json(forecast).into_response(),
        Err(error) => to_response(error),
    }
}
