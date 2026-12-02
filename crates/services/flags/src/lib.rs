//! Feature flags service (port 8087): deterministic A/B assignment and flag administration.

use std::sync::Arc;

use axum::{
    extract::{Path, Query, State as AxumState},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, put},
    Json, Router,
};
use pekwaab_domain::entities::FeatureFlag;
use pekwaab_domain::ports::FeatureFlagRepository;
use pekwaab_domain::use_cases::{EvaluateFlags, SetFeatureFlag};
use pekwaab_http::{error_response, health, to_response};
use serde::Deserialize;

#[derive(Clone)]
pub struct State {
    pub flags: Arc<dyn FeatureFlagRepository>,
    pub admin_token: Option<String>,
}

impl State {
    pub fn new(flags: Arc<dyn FeatureFlagRepository>, admin_token: Option<String>) -> Self {
        Self { flags, admin_token }
    }
}

pub fn router(state: State) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/flags", get(evaluate))
        .route("/v1/admin/flags", get(list))
        .route("/v1/admin/flags/{key}", put(upsert))
        .with_state(state)
}

#[derive(Debug, Deserialize)]
struct EvaluateQuery {
    user_id: String,
}

async fn evaluate(
    AxumState(state): AxumState<State>,
    Query(query): Query<EvaluateQuery>,
) -> Response {
    match (EvaluateFlags {
        flags: state.flags.as_ref(),
    })
    .execute(&query.user_id)
    {
        Ok(states) => Json(states).into_response(),
        Err(error) => to_response(error),
    }
}

fn authorized(state: &State, headers: &HeaderMap) -> Result<(), Response> {
    let Some(expected) = state.admin_token.as_deref() else {
        return Err(error_response(StatusCode::NOT_FOUND, "admin disabled"));
    };
    let provided = headers
        .get("x-admin-token")
        .and_then(|value| value.to_str().ok());
    if provided != Some(expected) {
        return Err(error_response(
            StatusCode::UNAUTHORIZED,
            "invalid admin token",
        ));
    }
    Ok(())
}

async fn list(AxumState(state): AxumState<State>, headers: HeaderMap) -> Response {
    if let Err(response) = authorized(&state, &headers) {
        return response;
    }
    Json(state.flags.all()).into_response()
}

async fn upsert(
    AxumState(state): AxumState<State>,
    Path(key): Path<String>,
    headers: HeaderMap,
    Json(mut flag): Json<FeatureFlag>,
) -> Response {
    if let Err(response) = authorized(&state, &headers) {
        return response;
    }
    flag.key = key;
    match (SetFeatureFlag {
        flags: state.flags.as_ref(),
    })
    .execute(&flag)
    {
        Ok(()) => Json(flag).into_response(),
        Err(error) => to_response(error),
    }
}
