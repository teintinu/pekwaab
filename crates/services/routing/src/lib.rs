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
use pekwaab_domain::entities::GeoPoint;
use pekwaab_domain::ports::RoutingProvider;
use pekwaab_domain::use_cases::PlanRoute;
use pekwaab_http::{health, to_response};
use serde::Deserialize;

#[derive(Clone)]
pub struct State {
    pub routing: Arc<dyn RoutingProvider>,
}

impl State {
    pub fn new(routing: Arc<dyn RoutingProvider>) -> Self {
        Self { routing }
    }
}

pub fn router(state: State) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/route", post(plan_route))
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
