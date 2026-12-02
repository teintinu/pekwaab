//! HTTP contract tests for the trips service, using the in-memory vehicle repository.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use pekwaab_storage::InMemoryVehicleRepository;
use pekwaab_trips::{router, State};
use serde_json::{json, Value};
use tower::ServiceExt;

fn state() -> State {
    State::new(Arc::new(InMemoryVehicleRepository::new()))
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
async fn missing_vehicle_is_404_for_read_and_estimate() {
    let app = router(state());
    let (status, body) = call(app.clone(), get("/v1/vehicle")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"error": "vehicle not configured"}));

    let (status, body) = call(
        app,
        json(
            "POST",
            "/v1/trips/estimate",
            json!({"points": [
                {"lat": 0.0, "lon": 0.0, "timestamp_ms": 0},
                {"lat": 0.01, "lon": 0.0, "timestamp_ms": 60000}
            ]}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"error": "vehicle not configured"}));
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

    let (status, fetched) = call(app.clone(), get("/v1/vehicle")).await;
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
async fn invalid_profile_and_short_trip_use_the_documented_error_envelope() {
    let app = router(state());
    let profile = json!({
        "kind": "electric",
        "battery_kwh_usable": 0.0,
        "reference_consumption_wh_per_km": 160.0
    });
    let (status, body) = call(app.clone(), json("PUT", "/v1/vehicle", profile)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"]
        .as_str()
        .unwrap()
        .starts_with("invalid input:"));

    let (status, _) = call(
        app.clone(),
        json(
            "PUT",
            "/v1/vehicle",
            json!({
                "kind": "electric",
                "battery_kwh_usable": 60.0,
                "reference_consumption_wh_per_km": 160.0
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = call(
        app,
        json(
            "POST",
            "/v1/trips/estimate",
            json!({"points": [{"lat": 0.0, "lon": 0.0, "timestamp_ms": 0}]}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body,
        json!({"error": "invalid input: at least two points are required"})
    );
}

#[tokio::test]
async fn telemetry_updates_state_of_charge() {
    let app = router(state());
    let profile = json!({
        "kind": "electric", "battery_kwh_usable": 60.0,
        "reference_consumption_wh_per_km": 160.0, "mass_kg": 1900.0,
        "drag_area": 0.62, "soc_percent": 80.0
    });
    let (status, _) = call(app.clone(), json("PUT", "/v1/vehicle", profile)).await;
    assert_eq!(status, StatusCode::OK);

    let telemetry = json!({"soc_percent": 55.5, "speed_kmh": 72.0, "voltage": 13.8});
    let (status, body) = call(app, json("POST", "/v1/obd2/telemetry", telemetry)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["soc_percent"], 55.5);
}

#[tokio::test]
async fn telemetry_requires_a_profile_and_valid_soc() {
    let app = router(state());
    let (status, _) = call(
        app.clone(),
        json("POST", "/v1/obd2/telemetry", json!({"soc_percent": 50.0})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let profile = json!({
        "kind": "electric", "battery_kwh_usable": 60.0,
        "reference_consumption_wh_per_km": 160.0, "mass_kg": 1900.0,
        "drag_area": 0.62, "soc_percent": 80.0
    });
    call(app.clone(), json("PUT", "/v1/vehicle", profile)).await;
    let (status, _) = call(
        app,
        json("POST", "/v1/obd2/telemetry", json!({"soc_percent": 200.0})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
