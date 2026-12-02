//! Contract tests for the personal key-value service.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use pekwaab_kv::{router, State};
use pekwaab_storage::{FixedClock, InMemoryKvStore};
use serde_json::Value;
use tower::ServiceExt;

const OWNER: &str = "device-0001";

fn app() -> axum::Router {
    router(State::new(
        Arc::new(InMemoryKvStore::new()),
        Arc::new(FixedClock(1_700_000_000_000)),
    ))
}

async fn send(app: axum::Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.oneshot(request).await.expect("request");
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

fn request(method: &str, uri: &str, body: Option<Value>) -> Request<Body> {
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("x-owner-id", OWNER)
        .header("content-type", "application/json");
    match body {
        Some(value) => builder.body(Body::from(value.to_string())).unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    }
}

#[tokio::test]
async fn writes_reads_lists_and_deletes() {
    let app = app();
    let (status, entry) = send(
        app.clone(),
        request(
            "PUT",
            "/v1/kv/settings/theme",
            Some(serde_json::json!({"value": "dark"})),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(entry["value"], "dark");

    let (status, read) = send(app.clone(), request("GET", "/v1/kv/settings/theme", None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(read["value"], "dark");

    let (status, list) = send(app.clone(), request("GET", "/v1/kv/settings", None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 1);

    let (status, usage) = send(app.clone(), request("GET", "/v1/kv", None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(usage["keys"], 1);
    assert_eq!(usage["total_bytes"], 4);

    let (status, deleted) = send(
        app.clone(),
        request("DELETE", "/v1/kv/settings/theme", None),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(deleted["deleted"], true);
    let (status, _) = send(app, request("GET", "/v1/kv/settings/theme", None)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn requires_an_owner_header() {
    let request = Request::builder()
        .uri("/v1/kv")
        .body(Body::empty())
        .unwrap();
    let (status, body) = send(app(), request).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().contains("x-owner-id"));
}

#[tokio::test]
async fn rejects_oversized_values_and_bad_names() {
    let app = app();
    let huge = "x".repeat(64 * 1024 + 1);
    let (status, _) = send(
        app.clone(),
        request(
            "PUT",
            "/v1/kv/settings/big",
            Some(serde_json::json!({"value": huge})),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = send(
        app,
        request(
            "PUT",
            "/v1/kv/BadNamespace/key",
            Some(serde_json::json!({"value": "x"})),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
