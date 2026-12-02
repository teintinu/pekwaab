//! HTTP contract tests for the charging service.
//!
//! The vehicle lookup is exercised against a real fake trips server on an ephemeral port, so the
//! 404/502 mapping is verified end to end.

use std::sync::Arc;

use axum::body::Body;
use axum::extract::State as AxumState;
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use pekwaab_charging::{router, State};
use pekwaab_ocm::StaticStations;
use serde_json::{json, Value};
use tower::ServiceExt;

#[derive(Clone, Copy)]
enum Upstream {
    Ready,
    Missing,
    Failure,
    Garbage,
}

async fn fake_vehicle(AxumState(mode): AxumState<Upstream>) -> Response {
    match mode {
        Upstream::Ready => Json(json!({
            "kind": "electric",
            "battery_kwh_usable": 60.0,
            "reference_consumption_wh_per_km": 160.0,
            "mass_kg": 1900.0,
            "drag_area": 0.62,
            "soc_percent": 90.0
        }))
        .into_response(),
        Upstream::Missing => {
            pekwaab_http::error_response(StatusCode::NOT_FOUND, "vehicle not configured")
        }
        Upstream::Failure => {
            pekwaab_http::error_response(StatusCode::INTERNAL_SERVER_ERROR, "boom")
        }
        Upstream::Garbage => (StatusCode::OK, "not a profile").into_response(),
    }
}

async fn spawn(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve");
    });
    format!("http://{address}")
}

async fn state_on(mode: Upstream) -> State {
    let upstream = spawn(
        Router::new()
            .route("/v1/vehicle", get(fake_vehicle))
            .with_state(mode),
    )
    .await;
    State::new(Arc::new(StaticStations::new()), upstream).expect("state")
}

async fn closed_url() -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address");
    drop(listener);
    format!("http://{address}")
}

async fn call(app: Router, request: Request<Body>) -> (StatusCode, Value) {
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

fn get_request(uri: &str) -> Request<Body> {
    Request::builder().uri(uri).body(Body::empty()).unwrap()
}

fn plan_request() -> Value {
    let points: Vec<Value> = (0..=120)
        .map(|i| {
            json!({
                "lat": (i as f64) * 0.002,
                "lon": 0.0,
                "altitude_m": 0.0,
                "timestamp_ms": i * 30000
            })
        })
        .collect();
    json!({ "points": points })
}

#[tokio::test]
async fn health_reports_version() {
    let app = router(State::new(Arc::new(StaticStations::new()), "http://127.0.0.1:9").unwrap());
    let (status, body) = call(app.clone(), get_request("/health")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["version"], "0.0.1");
}

#[tokio::test]
async fn stations_and_invalid_bbox() {
    let app = router(state_on(Upstream::Missing).await);
    let (status, stations) = call(
        app.clone(),
        get_request("/v1/charging/stations?bbox=-47.2,-24,-46,-22.5"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stations.as_array().unwrap().len(), 3);

    let (status, body) = call(app.clone(), get_request("/v1/charging/stations?bbox=oops")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body,
        json!({"error": "invalid input: bbox must be minLon,minLat,maxLon,maxLat"})
    );
}

#[tokio::test]
async fn plan_fetches_the_profile_from_trips() {
    let app = router(state_on(Upstream::Ready).await);
    let (status, plan) = call(app, json("POST", "/v1/charging/plan", plan_request())).await;
    assert_eq!(status, StatusCode::OK);
    assert!(plan["feasible"].is_boolean());
    assert!(plan["total_distance_m"].as_f64().unwrap() > 0.0);
}

#[tokio::test]
async fn missing_profile_keeps_the_documented_404() {
    let app = router(state_on(Upstream::Missing).await);
    let (status, body) = call(app, json("POST", "/v1/charging/plan", plan_request())).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"error": "vehicle not configured"}));
}

#[tokio::test]
async fn trips_failure_and_bad_payload_map_to_502() {
    let failing = router(state_on(Upstream::Failure).await);
    let (status, body) = call(failing, json("POST", "/v1/charging/plan", plan_request())).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(body["error"]
        .as_str()
        .unwrap()
        .starts_with("upstream failure: trips service returned 500"));

    let garbage = router(state_on(Upstream::Garbage).await);
    let (status, body) = call(garbage, json("POST", "/v1/charging/plan", plan_request())).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(body["error"]
        .as_str()
        .unwrap()
        .starts_with("upstream failure: trips service returned an invalid profile"));
}

#[tokio::test]
async fn unreachable_trips_maps_to_502() {
    let upstream = closed_url().await;
    let app = router(State::new(Arc::new(StaticStations::new()), upstream).expect("state"));
    let (status, body) = call(app, json("POST", "/v1/charging/plan", plan_request())).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(body["error"]
        .as_str()
        .unwrap()
        .starts_with("upstream failure: trips service unreachable"));
}
