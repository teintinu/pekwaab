//! HTTP contract tests: the behaviour the web and mobile clients rely on.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use pekwaab_api::{router, AppState};
use pekwaab_ocm::{StaticStations, StaticTraffic};
use pekwaab_storage::{FixedClock, InMemoryHazardRepository, InMemoryVehicleRepository};
use serde_json::{json, Value};
use tower::ServiceExt;

fn state() -> AppState {
    AppState::new(
        Arc::new(InMemoryVehicleRepository::new()),
        Arc::new(InMemoryHazardRepository::new()),
        Arc::new(StaticStations::new()),
        Arc::new(StaticTraffic::new(1_700_000_000_000)),
        Arc::new(FixedClock(1_700_000_000_000)),
    )
}

async fn call(app: axum::Router, request: Request<Body>) -> (StatusCode, Value) {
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

fn json(method: &str, uri: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

#[tokio::test]
async fn health_reports_version() {
    let (status, body) = call(
        router(state()),
        Request::builder()
            .uri("/health")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["version"], "0.0.1");
}

#[tokio::test]
async fn vehicle_roundtrip_and_estimate() {
    let app = router(state());
    let profile = json!({
        "kind": "electric",
        "battery_kwh_usable": 60.0,
        "reference_consumption_wh_per_km": 160.0,
        "mass_kg": 1900.0,
        "drag_area": 0.62,
        "soc_percent": 80.0
    });
    let (status, saved) = call(app.clone(), json("PUT", "/v1/vehicle", profile)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(saved["kind"], "electric");

    let (status, fetched) = call(
        app.clone(),
        Request::builder()
            .uri("/v1/vehicle")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched["battery_kwh_usable"], 60.0);

    let trip = json!({
        "points": [
            {"lat": 0.0, "lon": 0.0, "altitude_m": 700.0, "timestamp_ms": 0},
            {"lat": 0.01, "lon": 0.0, "altitude_m": 800.0, "timestamp_ms": 60000}
        ]
    });
    let (status, estimate) = call(app, json("POST", "/v1/trips/estimate", trip)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(estimate["energy_wh"].as_f64().unwrap() > 100.0);
    assert_eq!(estimate["altitude_gain_m"], 100.0);
    assert!(estimate["breakdown"]["grade_wh"].as_f64().unwrap() > 0.0);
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

    let (status, list) = call(
        app.clone(),
        Request::builder()
            .uri("/v1/hazards?bbox=-47,-24,-46,-23")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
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
    let (_, second) = call(app, request()).await;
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
async fn traffic_incidents_are_visible_and_sorted() {
    let app = router(state());
    let (status, incidents) = call(
        app,
        Request::builder()
            .uri("/v1/traffic?bbox=-47.2,-24,-46,-22.5")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let incidents = incidents.as_array().unwrap();
    assert_eq!(incidents.len(), 3);
    assert_eq!(incidents[0]["severity"], 3);
    assert_eq!(incidents[0]["source"], "static-demo");
}

#[tokio::test]
async fn stations_and_plan() {
    let app = router(state());
    let (status, stations) = call(
        app.clone(),
        Request::builder()
            .uri("/v1/charging/stations?bbox=-47.2,-24,-46,-22.5")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stations.as_array().unwrap().len(), 3);

    let profile = json!({
        "kind": "electric", "battery_kwh_usable": 60.0,
        "reference_consumption_wh_per_km": 160.0, "soc_percent": 90.0
    });
    call(app.clone(), json("PUT", "/v1/vehicle", profile)).await;
    let route: Vec<Value> = (0..=120)
        .map(|i| json!({"lat": (i as f64) * 0.002, "lon": 0.0, "altitude_m": 0.0, "timestamp_ms": i * 30000}))
        .collect();
    let (status, plan) = call(
        app,
        json("POST", "/v1/charging/plan", json!({"points": route})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(plan["feasible"].is_boolean());
}
