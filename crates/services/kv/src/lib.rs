//! Personal key-value service (port 8088): quota-limited storage for one owner.
//!
//! Authentication is not implemented in v0.0.1: the caller identifies the owner with the
//! `x-owner-id` header (an anonymous device id). A real auth layer will derive it from a token.

use std::sync::Arc;

use axum::{
    extract::{Path, State as AxumState},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use pekwaab_domain::ports::{Clock, KvStore};
use pekwaab_domain::use_cases::{DeleteValue, GetValue, ListValues, SetValue};
use pekwaab_http::{error_response, health, to_response};
use serde::Deserialize;

#[derive(Clone)]
pub struct State {
    pub store: Arc<dyn KvStore>,
    pub clock: Arc<dyn Clock>,
}

impl State {
    pub fn new(store: Arc<dyn KvStore>, clock: Arc<dyn Clock>) -> Self {
        Self { store, clock }
    }
}

pub fn router(state: State) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/kv", get(usage))
        .route("/v1/kv/{namespace}", get(list))
        .route(
            "/v1/kv/{namespace}/{key}",
            get(read).put(write).delete(remove),
        )
        .with_state(state)
}

fn owner(headers: &HeaderMap) -> Result<String, Response> {
    headers
        .get("x-owner-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
        .ok_or_else(|| error_response(StatusCode::BAD_REQUEST, "x-owner-id header is required"))
}

async fn usage(AxumState(state): AxumState<State>, headers: HeaderMap) -> Response {
    let owner = match owner(&headers) {
        Ok(owner) => owner,
        Err(response) => return response,
    };
    match (ListValues {
        store: state.store.as_ref(),
    })
    .usage(&owner)
    {
        Ok(usage) => Json(usage).into_response(),
        Err(error) => to_response(error),
    }
}

async fn list(
    AxumState(state): AxumState<State>,
    headers: HeaderMap,
    Path(namespace): Path<String>,
) -> Response {
    let owner = match owner(&headers) {
        Ok(owner) => owner,
        Err(response) => return response,
    };
    match (ListValues {
        store: state.store.as_ref(),
    })
    .execute(&owner, &namespace)
    {
        Ok(values) => Json(values).into_response(),
        Err(error) => to_response(error),
    }
}

async fn read(
    AxumState(state): AxumState<State>,
    headers: HeaderMap,
    Path((namespace, key)): Path<(String, String)>,
) -> Response {
    let owner = match owner(&headers) {
        Ok(owner) => owner,
        Err(response) => return response,
    };
    match (GetValue {
        store: state.store.as_ref(),
    })
    .execute(&owner, &namespace, &key)
    {
        Ok(Some(entry)) => Json(entry).into_response(),
        Ok(None) => error_response(StatusCode::NOT_FOUND, "value not found"),
        Err(error) => to_response(error),
    }
}

#[derive(Debug, Deserialize)]
struct WriteRequest {
    value: String,
}

async fn write(
    AxumState(state): AxumState<State>,
    headers: HeaderMap,
    Path((namespace, key)): Path<(String, String)>,
    Json(request): Json<WriteRequest>,
) -> Response {
    let owner = match owner(&headers) {
        Ok(owner) => owner,
        Err(response) => return response,
    };
    let use_case = SetValue {
        store: state.store.as_ref(),
        clock: state.clock.as_ref(),
    };
    match use_case.execute(&owner, &namespace, &key, &request.value) {
        Ok(entry) => Json(entry).into_response(),
        Err(error) => to_response(error),
    }
}

async fn remove(
    AxumState(state): AxumState<State>,
    headers: HeaderMap,
    Path((namespace, key)): Path<(String, String)>,
) -> Response {
    let owner = match owner(&headers) {
        Ok(owner) => owner,
        Err(response) => return response,
    };
    match (DeleteValue {
        store: state.store.as_ref(),
    })
    .execute(&owner, &namespace, &key)
    {
        Ok(deleted) => Json(serde_json::json!({ "deleted": deleted })).into_response(),
        Err(error) => to_response(error),
    }
}
