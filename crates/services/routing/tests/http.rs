//! Contract tests for the routing service.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use pekwaab_osrm::StraightLineRouting;
use pekwaab_routing::{router, State};
use serde_json::{json, Value};
use tower::ServiceExt;

fn app() -> axum::Router {
    router(State::new(Arc::new(StraightLineRouting::default())))
}

async fn send(request: Request<Body>) -> (StatusCode, Value) {
    let response = app().oneshot(request).await.expect("request");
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
    let (status, body) = send(
        Request::builder()
            .uri("/health")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn plans_a_route() {
    let request = Request::builder()
        .method("POST")
        .uri("/v1/route")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"waypoints": [
                {"lat": -23.5, "lon": -46.6, "timestamp_ms": 0},
                {"lat": -23.4, "lon": -46.5, "timestamp_ms": 0}
            ]})
            .to_string(),
        ))
        .unwrap();
    let (status, route) = send(request).await;
    assert_eq!(status, StatusCode::OK);
    assert!(route["distance_m"].as_f64().unwrap() > 0.0);
    assert!(route["geometry"].as_array().unwrap().len() >= 2);
}

#[tokio::test]
async fn rejects_a_single_waypoint() {
    let request = Request::builder()
        .method("POST")
        .uri("/v1/route")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"waypoints": [{"lat": 0.0, "lon": 0.0, "timestamp_ms": 0}]}).to_string(),
        ))
        .unwrap();
    let (status, body) = send(request).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().contains("two waypoints"));
}
