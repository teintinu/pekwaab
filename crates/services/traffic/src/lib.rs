//! Traffic service (port 8084): provider-agnostic traffic incidents in a bbox.
//!
//! It owns [`TrafficProvider`] and the clock used to hide expired incidents.

use std::sync::Arc;

use axum::{
    extract::{Query, State as AxumState},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use pekwaab_domain::ports::{Clock, TrafficProvider};
use pekwaab_domain::use_cases::ListTraffic;
use pekwaab_http::{health, parse_bbox, to_response, BboxQuery};

/// Collaborators of the traffic HTTP adapter.
#[derive(Clone)]
pub struct State {
    pub traffic: Arc<dyn TrafficProvider>,
    pub clock: Arc<dyn Clock>,
}

impl State {
    pub fn new(traffic: Arc<dyn TrafficProvider>, clock: Arc<dyn Clock>) -> Self {
        Self { traffic, clock }
    }
}

/// Builds the service router; the binary supplies the adapters.
pub fn router(state: State) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/traffic", get(list_traffic))
        .with_state(state)
}

async fn list_traffic(
    AxumState(state): AxumState<State>,
    Query(query): Query<BboxQuery>,
) -> Response {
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
