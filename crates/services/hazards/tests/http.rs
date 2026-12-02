//! HTTP contract tests for the hazards service, using the in-memory hazard repository.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use pekwaab_hazards::{router, State};
use pekwaab_storage::{FixedClock, InMemoryHazardRepository};
use serde_json::{json, Value};
use tower::ServiceExt;

const NOW_MS: u64 = 1_700_000_000_000;

fn state() -> State {
    State::new(
        Arc::new(InMemoryHazardRepository::new()),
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

fn json(method: &str, uri: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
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
async fn hazard_lifecycle() {
    let app = router(state());
    let (status, hazard) = call(
        app.clone(),
        json(
            "POST",
            "/v1/hazards",
            json!({"kind": "pothole", "lat": -23.5, "lon": -46.6}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = hazard["id"].as_str().unwrap().to_string();
    let ttl =
        hazard["expires_at_ms"].as_u64().unwrap() - hazard["reported_at_ms"].as_u64().unwrap();
    assert_eq!(ttl, 90 * 24 * 60 * 60 * 1000);
    assert_eq!(hazard["reported_at_ms"], NOW_MS);

    let (status, list) = call(app.clone(), get("/v1/hazards?bbox=-47,-24,-46,-23")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 1);

    let (status, voted) = call(
        app,
        json(
            "POST",
            &format!("/v1/hazards/{id}/votes"),
            json!({"vote": "confirm"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(voted["confirmations"], 1);
}

#[tokio::test]
async fn idempotency_key_returns_the_same_hazard() {
    let app = router(state());
    let body = json!({"kind": "accident", "lat": -23.5, "lon": -46.6}).to_string();
    let request = || {
        Request::builder()
            .method("POST")
            .uri("/v1/hazards")
            .header("content-type", "application/json")
            .header("idempotency-key", "offline-1")
            .body(Body::from(body.clone()))
            .unwrap()
    };
    let (status, first) = call(app.clone(), request()).await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, second) = call(app, request()).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(first["id"], second["id"]);
    assert_eq!(second["confirmations"], 0);
}

#[tokio::test]
async fn duplicate_report_merges() {
    let app = router(state());
    let report = json!({"kind": "debris", "lat": -23.5, "lon": -46.6});
    let (_, first) = call(app.clone(), json("POST", "/v1/hazards", report.clone())).await;
    let (_, second) = call(app, json("POST", "/v1/hazards", report)).await;
    assert_eq!(first["id"], second["id"]);
    assert_eq!(second["confirmations"], 1);
}

#[tokio::test]
async fn invalid_inputs_use_the_documented_errors() {
    let app = router(state());
    let (status, body) = call(app.clone(), get("/v1/hazards?bbox=1,2,3")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body,
        json!({"error": "invalid input: bbox must have four values"})
    );

    let (status, body) = call(
        app.clone(),
        json(
            "POST",
            "/v1/hazards",
            json!({"kind": "flooding", "lat": 100.0, "lon": 0.0}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"]
        .as_str()
        .unwrap()
        .starts_with("invalid input:"));

    let (status, body) = call(
        app,
        json(
            "POST",
            &format!("/v1/hazards/{}/votes", uuid::Uuid::new_v4()),
            json!({"vote": "maybe"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, json!({"error": "unknown vote: maybe"}));
}

#[tokio::test]
async fn voting_on_an_unknown_hazard_is_404() {
    let app = router(state());
    let id = uuid::Uuid::new_v4();
    let (status, body) = call(
        app,
        json(
            "POST",
            &format!("/v1/hazards/{id}/votes"),
            json!({"vote": "deny"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body["error"].as_str().unwrap().starts_with("not found:"));
}

#[tokio::test]
async fn alerts_only_return_hazards_ahead() {
    let app = router(state());
    let report = json!({"kind": "pothole", "lat": 0.0, "lon": 0.002});
    let (status, _) = call(app.clone(), json("POST", "/v1/hazards", report)).await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, body) = call(
        app.clone(),
        get("/v1/alerts?lat=0&lon=0&heading=90&speed_mps=10"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let alerts = body.as_array().unwrap();
    assert_eq!(alerts.len(), 1);
    assert_eq!(alerts[0]["kind"], "pothole");
    assert!(alerts[0]["distance_m"].as_f64().unwrap() > 100.0);

    let (_, body) = call(app, get("/v1/alerts?lat=0&lon=0&heading=270")).await;
    assert!(body.as_array().unwrap().is_empty());
}

#[tokio::test]
async fn alerts_reject_invalid_headings() {
    let (status, _) = call(router(state()), get("/v1/alerts?lat=0&lon=0&heading=400")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
