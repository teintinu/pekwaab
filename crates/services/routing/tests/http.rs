//! Contract tests for the routing service.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use pekwaab_osrm::StraightLineRouting;
use pekwaab_places::StaticAmenities;
use pekwaab_routing::{router, State};
use serde_json::{json, Value};
use tower::ServiceExt;

fn app() -> axum::Router {
    router(State::new(
        Arc::new(StraightLineRouting::default()),
        Arc::new(StaticAmenities::demo()),
    ))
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

#[tokio::test]
async fn upcoming_places_respect_the_vehicle_and_distance_order() {
    let request = Request::builder()
        .method("POST")
        .uri("/v1/route/upcoming")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "waypoints": [
                    {"lat": -23.56, "lon": -46.64, "timestamp_ms": 0},
                    {"lat": -23.48, "lon": -46.55, "timestamp_ms": 0}
                ],
                "vehicle_kind": "electric"
            })
            .to_string(),
        ))
        .unwrap();
    let (status, body) = send(request).await;
    assert_eq!(status, StatusCode::OK);
    let places = body["places"].as_array().unwrap();
    assert!(places.len() <= 4);
    assert!(places.iter().all(|place| place["category"] != "fuel"));
    assert!(places
        .windows(2)
        .all(|pair| pair[0]["distance_m"].as_f64() <= pair[1]["distance_m"].as_f64()));
}

#[tokio::test]
async fn inserting_a_stop_keeps_the_route() {
    let request = Request::builder()
        .method("POST")
        .uri("/v1/route/insert-stop")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "waypoints": [
                    {"lat": -23.55, "lon": -46.63, "timestamp_ms": 0},
                    {"lat": -23.40, "lon": -46.50, "timestamp_ms": 0}
                ],
                "stop": {"lat": -23.50, "lon": -46.60, "timestamp_ms": 0}
            })
            .to_string(),
        ))
        .unwrap();
    let (status, body) = send(request).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["distance_m"].as_f64().unwrap() > 0.0);
    assert!(body["geometry"].as_array().unwrap().len() >= 2);
}
