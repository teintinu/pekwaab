//! Contract tests for the search service.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use pekwaab_places::StaticPlaces;
use pekwaab_search::{router, State};
use serde_json::Value;
use tower::ServiceExt;

fn app() -> axum::Router {
    router(State::new(Arc::new(StaticPlaces::new())))
}

async fn get(uri: &str) -> (StatusCode, Value) {
    let response = app()
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .expect("request");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn health_is_ok() {
    let (status, body) = get("/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn searches_places() {
    let (status, body) = get("/v1/search?q=posto").await;
    assert_eq!(status, StatusCode::OK);
    let places = body.as_array().unwrap();
    assert_eq!(places.len(), 1);
    assert_eq!(places[0]["kind"], "fuel");
}

#[tokio::test]
async fn rejects_short_queries() {
    let (status, body) = get("/v1/search?q=a").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().contains("characters"));
}

#[tokio::test]
async fn filters_by_bbox() {
    let (status, body) = get("/v1/search?q=pa&bbox=-47.0,-24.0,-46.0,-23.0").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().unwrap().len(), 2);
}
