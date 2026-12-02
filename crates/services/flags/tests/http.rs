//! Contract tests for the flags service.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use pekwaab_flags::{router, State};
use pekwaab_storage::InMemoryFeatureFlagRepository;
use serde_json::Value;
use tower::ServiceExt;

const TOKEN: &str = "test-admin";

fn app() -> axum::Router {
    router(State::new(
        Arc::new(InMemoryFeatureFlagRepository::new()),
        Some(TOKEN.into()),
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

#[tokio::test]
async fn evaluates_flags_for_a_user() {
    let request = Request::builder()
        .uri("/v1/flags?user_id=user-0001")
        .body(Body::empty())
        .unwrap();
    let (status, body) = send(app(), request).await;
    assert_eq!(status, StatusCode::OK);
    let states = body.as_array().unwrap();
    let route = states.iter().find(|s| s["key"] == "route_planner").unwrap();
    assert_eq!(route["enabled"], true);
    assert_eq!(route["assignment"], "rollout");
}

#[tokio::test]
async fn rejects_short_user_ids() {
    let request = Request::builder()
        .uri("/v1/flags?user_id=short")
        .body(Body::empty())
        .unwrap();
    let (status, _) = send(app(), request).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn admin_requires_the_token() {
    let request = Request::builder()
        .uri("/v1/admin/flags")
        .body(Body::empty())
        .unwrap();
    let (status, _) = send(app(), request).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn admin_can_allowlist_a_user() {
    let app = app();
    let body = serde_json::json!({
        "key": "beta_ui",
        "description": "Experimental UI",
        "enabled": true,
        "rollout_percent": 0,
        "allowlist": ["tester-user"]
    });
    let request = Request::builder()
        .method("PUT")
        .uri("/v1/admin/flags/beta_ui")
        .header("content-type", "application/json")
        .header("x-admin-token", TOKEN)
        .body(Body::from(body.to_string()))
        .unwrap();
    let (status, _) = send(app.clone(), request).await;
    assert_eq!(status, StatusCode::OK);

    let request = Request::builder()
        .uri("/v1/flags?user_id=tester-user")
        .body(Body::empty())
        .unwrap();
    let (_, result) = send(app.clone(), request).await;
    let beta = result
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["key"] == "beta_ui")
        .unwrap();
    assert_eq!(beta["enabled"], true);
    assert_eq!(beta["assignment"], "allowlisted");
}
