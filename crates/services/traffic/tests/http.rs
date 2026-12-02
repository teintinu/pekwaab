//! HTTP contract tests for the traffic service, using the static OCM traffic adapter.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use pekwaab_ocm::StaticTraffic;
use pekwaab_storage::FixedClock;
use pekwaab_traffic::{router, State};
use serde_json::{json, Value};
use tower::ServiceExt;

const NOW_MS: u64 = 1_700_000_000_000;

fn state() -> State {
    State::new(
        Arc::new(StaticTraffic::new(NOW_MS)),
        Arc::new(FixedClock(NOW_MS)),
    )
}

async fn call(app: axum::Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.oneshot(request).await.expect("request");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn get(uri: &str) -> Request<Body> {
    Request::builder().uri(uri).body(Body::empty()).unwrap()
}

#[tokio::test]
async fn health_reports_version() {
    let (status, body) = call(router(state()), get("/health")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["version"], "0.0.1");
}

#[tokio::test]
async fn traffic_incidents_are_visible_and_sorted() {
    let (status, incidents) =
        call(router(state()), get("/v1/traffic?bbox=-47.2,-24,-46,-22.5")).await;
    assert_eq!(status, StatusCode::OK);
    let incidents = incidents.as_array().unwrap();
    assert_eq!(incidents.len(), 3);
    assert_eq!(incidents[0]["severity"], 3);
    assert_eq!(incidents[0]["source"], "static-demo");
}

#[tokio::test]
async fn empty_bbox_is_an_empty_list() {
    let (status, incidents) = call(router(state()), get("/v1/traffic?bbox=0,0,1,1")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(incidents, json!([]));
}

#[tokio::test]
async fn invalid_bbox_uses_the_documented_error() {
    let (status, body) = call(router(state()), get("/v1/traffic?bbox=north,south")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body,
        json!({"error": "invalid input: bbox must be minLon,minLat,maxLon,maxLat"})
    );
}
