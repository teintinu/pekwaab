//! Gateway (port 8080): the only public HTTP surface.
//!
//! It proxies each documented path prefix to its bounded-context service while preserving the method,
//! query string, end-to-end headers (including `Idempotency-Key`), body and status. CORS and the
//! public `/health` payload live here; `/v1/obd2/status` is answered locally because v0.0.1 has no
//! adapter state to proxy.

use std::collections::BTreeMap;

use axum::{
    body::Body,
    extract::{OriginalUri, Request, State as AxumState},
    http::{header, HeaderMap, HeaderName, StatusCode, Uri},
    response::Response,
    routing::{any, get},
    Json, Router,
};
use pekwaab_http::{error_response, upstream_client};
use serde::Serialize;
use tower_http::cors::CorsLayer;

/// Largest request body the gateway buffers before forwarding.
const MAX_BODY_BYTES: usize = 16 * 1024 * 1024;

/// Upstream base URLs and the shared client.
#[derive(Clone)]
pub struct State {
    pub client: reqwest::Client,
    pub trips_url: String,
    pub charging_url: String,
    pub hazards_url: String,
    pub traffic_url: String,
    pub routing_url: String,
    pub search_url: String,
    pub flags_url: String,
    pub kv_url: String,
    pub aggregate_health: bool,
}

impl State {
    /// Creates the gateway state. Base URLs may carry a trailing slash.
    // One argument per upstream mirrors the service list; a config struct would only move the line.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        trips_url: impl Into<String>,
        charging_url: impl Into<String>,
        hazards_url: impl Into<String>,
        traffic_url: impl Into<String>,
        routing_url: impl Into<String>,
        search_url: impl Into<String>,
        flags_url: impl Into<String>,
        kv_url: impl Into<String>,
        aggregate_health: bool,
    ) -> Result<Self, reqwest::Error> {
        Ok(Self {
            client: upstream_client()?,
            trips_url: trim_base(trips_url.into()),
            charging_url: trim_base(charging_url.into()),
            hazards_url: trim_base(hazards_url.into()),
            traffic_url: trim_base(traffic_url.into()),
            routing_url: trim_base(routing_url.into()),
            search_url: trim_base(search_url.into()),
            flags_url: trim_base(flags_url.into()),
            kv_url: trim_base(kv_url.into()),
            aggregate_health,
        })
    }
}

fn trim_base(value: String) -> String {
    value.trim_end_matches('/').to_string()
}

/// Builds the public router.
pub fn router(state: State) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/obd2/status", get(obd2_status))
        .route("/v1/vehicle", any(trips_proxy))
        .route("/v1/vehicle-models", any(trips_proxy))
        .route("/v1/obd2/telemetry", any(trips_proxy))
        .route("/v1/trips/{*rest}", any(trips_proxy))
        .route("/v1/charging/{*rest}", any(charging_proxy))
        .route("/v1/fuel/{*rest}", any(charging_proxy))
        .route("/v1/hazards", any(hazards_proxy))
        .route("/v1/hazards/{*rest}", any(hazards_proxy))
        .route("/v1/alerts", any(hazards_proxy))
        .route("/v1/traffic", any(traffic_proxy))
        .route("/v1/route", any(routing_proxy))
        .route("/v1/route/upcoming", any(routing_proxy))
        .route("/v1/route/insert-stop", any(routing_proxy))
        .route("/v1/route/tolls", any(routing_proxy))
        .route("/v1/route/tolls/price", any(routing_proxy))
        .route("/v1/route/alternatives", any(routing_proxy))
        .route("/v1/offline/route-pack", any(routing_proxy))
        .route("/v1/route/signals", any(routing_proxy))
        .route("/v1/signals/status", any(routing_proxy))
        .route("/v1/search", any(search_proxy))
        .route("/v1/flags", any(flags_proxy))
        .route("/v1/kv", any(kv_proxy))
        .route("/v1/kv/{*rest}", any(kv_proxy))
        .fallback(not_found)
        .layer(CorsLayer::permissive())
        .with_state(state)
}

#[derive(Debug, Serialize)]
struct Health {
    status: &'static str,
    version: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    services: Option<BTreeMap<String, &'static str>>,
}

async fn health(AxumState(state): AxumState<State>) -> Json<Health> {
    let services = if state.aggregate_health {
        let (trips, charging, hazards, traffic, routing, search, flags, kv) = tokio::join!(
            check_health(&state.client, &state.trips_url),
            check_health(&state.client, &state.charging_url),
            check_health(&state.client, &state.hazards_url),
            check_health(&state.client, &state.traffic_url),
            check_health(&state.client, &state.routing_url),
            check_health(&state.client, &state.search_url),
            check_health(&state.client, &state.flags_url),
            check_health(&state.client, &state.kv_url),
        );
        Some(BTreeMap::from([
            ("charging".to_string(), charging),
            ("hazards".to_string(), hazards),
            ("routing".to_string(), routing),
            ("search".to_string(), search),
            ("flags".to_string(), flags),
            ("kv".to_string(), kv),
            ("traffic".to_string(), traffic),
            ("trips".to_string(), trips),
        ]))
    } else {
        None
    };
    Json(Health {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
        services,
    })
}

async fn check_health(client: &reqwest::Client, base: &str) -> &'static str {
    match client.get(format!("{base}/health")).send().await {
        Ok(response) if response.status().is_success() => "ok",
        _ => "unavailable",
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

async fn not_found() -> Response {
    error_response(StatusCode::NOT_FOUND, "not found")
}

async fn trips_proxy(
    AxumState(state): AxumState<State>,
    OriginalUri(uri): OriginalUri,
    request: Request,
) -> Response {
    proxy(&state, &state.trips_url, uri, request).await
}

async fn charging_proxy(
    AxumState(state): AxumState<State>,
    OriginalUri(uri): OriginalUri,
    request: Request,
) -> Response {
    proxy(&state, &state.charging_url, uri, request).await
}

async fn hazards_proxy(
    AxumState(state): AxumState<State>,
    OriginalUri(uri): OriginalUri,
    request: Request,
) -> Response {
    proxy(&state, &state.hazards_url, uri, request).await
}

async fn routing_proxy(AxumState(state): AxumState<State>, uri: Uri, request: Request) -> Response {
    proxy(&state, &state.routing_url, uri, request).await
}

async fn kv_proxy(AxumState(state): AxumState<State>, uri: Uri, request: Request) -> Response {
    proxy(&state, &state.kv_url, uri, request).await
}

async fn flags_proxy(AxumState(state): AxumState<State>, uri: Uri, request: Request) -> Response {
    proxy(&state, &state.flags_url, uri, request).await
}

async fn search_proxy(AxumState(state): AxumState<State>, uri: Uri, request: Request) -> Response {
    proxy(&state, &state.search_url, uri, request).await
}

async fn traffic_proxy(
    AxumState(state): AxumState<State>,
    OriginalUri(uri): OriginalUri,
    request: Request,
) -> Response {
    proxy(&state, &state.traffic_url, uri, request).await
}

/// Forwards one request to `base` with the original path and query.
async fn proxy(state: &State, base: &str, uri: Uri, request: Request) -> Response {
    let path_and_query = uri
        .path_and_query()
        .map(|value| value.as_str())
        .unwrap_or_else(|| uri.path());
    let url = format!("{base}{path_and_query}");
    let (parts, body) = request.into_parts();
    let body = match axum::body::to_bytes(body, MAX_BODY_BYTES).await {
        Ok(bytes) => bytes,
        Err(_) => return error_response(StatusCode::PAYLOAD_TOO_LARGE, "request body too large"),
    };

    let mut upstream = state.client.request(parts.method, url);
    for (name, value) in parts.headers.iter() {
        if is_hop_by_hop(name)
            || name.as_str() == header::HOST.as_str()
            || name.as_str() == header::CONTENT_LENGTH.as_str()
        {
            continue;
        }
        upstream = upstream.header(name, value);
    }
    let upstream = match upstream.body(body).send().await {
        Ok(response) => response,
        Err(error) => return upstream_failure(error),
    };

    let status = StatusCode::from_u16(upstream.status().as_u16())
        .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let headers = upstream.headers().clone();
    let bytes = match upstream.bytes().await {
        Ok(bytes) => bytes,
        Err(error) => return upstream_failure(error),
    };

    let mut response = Response::new(Body::from(bytes));
    *response.status_mut() = status;
    copy_response_headers(&mut response, &headers);
    response
}

fn upstream_failure(error: impl std::fmt::Display) -> Response {
    error_response(
        StatusCode::BAD_GATEWAY,
        format!("upstream failure: {error}"),
    )
}

fn copy_response_headers(response: &mut Response, headers: &HeaderMap) {
    for (name, value) in headers.iter() {
        if is_hop_by_hop(name) || name.as_str() == header::CONTENT_LENGTH.as_str() {
            continue;
        }
        response.headers_mut().append(name, value.clone());
    }
}

fn is_hop_by_hop(name: &HeaderName) -> bool {
    matches!(
        name.as_str(),
        "connection"
            | "keep-alive"
            | "proxy-authenticate"
            | "proxy-authorization"
            | "te"
            | "trailer"
            | "transfer-encoding"
            | "upgrade"
    )
}
