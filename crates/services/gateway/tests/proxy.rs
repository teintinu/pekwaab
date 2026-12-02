//! End-to-end gateway tests: real services on ephemeral ports, exercised through the public router.
//!
//! These replace the old composed-router contract tests: every request crosses the gateway, so the
//! tests cover method/query/header/body/status preservation as well as each service's contract.

use std::sync::Arc;

use axum::http::{HeaderMap, Method, StatusCode};
use axum::Router;
use pekwaab_charging::State as ChargingState;
use pekwaab_flags::State as FlagsState;
use pekwaab_gateway::State as GatewayState;
use pekwaab_hazards::State as HazardsState;
use pekwaab_kv::State as KvState;
use pekwaab_ocm::{StaticStations, StaticTraffic};
use pekwaab_osrm::StraightLineRouting;
use pekwaab_places::{StaticAmenities, StaticPlaces};
use pekwaab_routing::State as RoutingState;
use pekwaab_search::State as SearchState;
use pekwaab_storage::{
    FixedClock, InMemoryFeatureFlagRepository, InMemoryHazardRepository, InMemoryKvStore,
    InMemoryVehicleRepository,
};
use pekwaab_traffic::State as TrafficState;
use pekwaab_trips::State as TripsState;
use serde_json::{json, Value};

const NOW_MS: u64 = 1_700_000_000_000;

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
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

/// Starts all six services on ephemeral ports and returns the gateway URL.
async fn stack(aggregate_health: bool) -> String {
    let trips_url = spawn(pekwaab_trips::router(TripsState::new(Arc::new(
        InMemoryVehicleRepository::new(),
    ))))
    .await;
    let hazards_url = spawn(pekwaab_hazards::router(HazardsState::new(
        Arc::new(InMemoryHazardRepository::new()),
        Arc::new(FixedClock(NOW_MS)),
    )))
    .await;
    let traffic_url = spawn(pekwaab_traffic::router(TrafficState::new(
        Arc::new(StaticTraffic::new(NOW_MS)),
        Arc::new(FixedClock(NOW_MS)),
    )))
    .await;
    let routing_url = spawn(pekwaab_routing::router(RoutingState::new(
        Arc::new(StraightLineRouting::default()),
        Arc::new(StaticAmenities::demo()),
    )))
    .await;
    let search_url = spawn(pekwaab_search::router(SearchState::new(Arc::new(
        StaticPlaces::new(),
    ))))
    .await;
    let kv_url = spawn(pekwaab_kv::router(KvState::new(
        Arc::new(InMemoryKvStore::new()),
        Arc::new(FixedClock(NOW_MS)),
    )))
    .await;
    let flags_url = spawn(pekwaab_flags::router(FlagsState::new(
        Arc::new(InMemoryFeatureFlagRepository::new()),
        None,
    )))
    .await;
    let charging_url = spawn(pekwaab_charging::router(
        ChargingState::new(Arc::new(StaticStations::new()), trips_url.clone()).expect("charging"),
    ))
    .await;
    let gateway = GatewayState::new(
        trips_url,
        charging_url,
        hazards_url,
        traffic_url,
        routing_url,
        search_url,
        flags_url,
        kv_url,
        aggregate_health,
    )
    .expect("gateway");
    spawn(pekwaab_gateway::router(gateway)).await
}

async fn closed_url() -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address");
    drop(listener);
    format!("http://{address}")
}

async fn send(
    client: &reqwest::Client,
    method: Method,
    url: &str,
    body: Option<&Value>,
    headers: &[(&str, &str)],
) -> Reply {
    let mut builder = client.request(method, url);
    if let Some(body) = body {
        builder = builder.json(body);
    }
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let response = builder.send().await.expect("request");
    let status = StatusCode::from_u16(response.status().as_u16()).expect("status");
    let headers = response.headers().clone();
    let bytes = response.bytes().await.expect("body");
    Reply {
        status,
        headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

async fn get(client: &reqwest::Client, url: &str) -> Reply {
    send(client, Method::GET, url, None, &[]).await
}

async fn put(client: &reqwest::Client, url: &str, body: &Value) -> Reply {
    send(client, Method::PUT, url, Some(body), &[]).await
}

async fn post(client: &reqwest::Client, url: &str, body: &Value) -> Reply {
    send(client, Method::POST, url, Some(body), &[]).await
}

fn profile() -> Value {
    json!({
        "kind": "electric",
        "battery_kwh_usable": 60.0,
        "reference_consumption_wh_per_km": 160.0,
        "mass_kg": 1900.0,
        "drag_area": 0.62,
        "soc_percent": 80.0
    })
}

fn route() -> Value {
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
async fn health_obd2_and_unknown_paths() {
    let client = reqwest::Client::new();
    let base = stack(false).await;

    let health = get(&client, &format!("{base}/health")).await;
    assert_eq!(health.status, StatusCode::OK);
    assert_eq!(health.body["status"], "ok");
    assert_eq!(health.body["version"], "0.0.1");
    assert!(health.body.get("services").is_none());

    let obd2 = get(&client, &format!("{base}/v1/obd2/status")).await;
    assert_eq!(obd2.status, StatusCode::OK);
    assert_eq!(obd2.body, json!({"connected": false, "transport": "none"}));

    let missing = get(&client, &format!("{base}/v1/not-a-route")).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(missing.body, json!({"error": "not found"}));
}

#[tokio::test]
async fn vehicle_roundtrip_and_estimate_through_gateway() {
    let client = reqwest::Client::new();
    let base = stack(false).await;

    let missing = get(&client, &format!("{base}/v1/vehicle")).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(missing.body, json!({"error": "vehicle not configured"}));

    let saved = put(&client, &format!("{base}/v1/vehicle"), &profile()).await;
    assert_eq!(saved.status, StatusCode::OK);
    assert_eq!(saved.body["kind"], "electric");

    let fetched = get(&client, &format!("{base}/v1/vehicle")).await;
    assert_eq!(fetched.status, StatusCode::OK);
    assert_eq!(fetched.body["battery_kwh_usable"], 60.0);

    let trip = json!({
        "points": [
            {"lat": 0.0, "lon": 0.0, "altitude_m": 700.0, "timestamp_ms": 0},
            {"lat": 0.01, "lon": 0.0, "altitude_m": 800.0, "timestamp_ms": 60000}
        ]
    });
    let estimate = post(&client, &format!("{base}/v1/trips/estimate"), &trip).await;
    assert_eq!(estimate.status, StatusCode::OK);
    assert!(estimate.body["energy_wh"].as_f64().unwrap() > 100.0);
    assert_eq!(estimate.body["altitude_gain_m"], 100.0);
    assert!(estimate.body["breakdown"]["grade_wh"].as_f64().unwrap() > 0.0);

    let invalid = put(
        &client,
        &format!("{base}/v1/vehicle"),
        &json!({"kind": "electric", "battery_kwh_usable": 0.0, "reference_consumption_wh_per_km": 160.0}),
    )
    .await;
    assert_eq!(invalid.status, StatusCode::BAD_REQUEST);
    assert!(invalid.body["error"]
        .as_str()
        .unwrap()
        .starts_with("invalid input:"));
}

#[tokio::test]
async fn hazard_lifecycle_and_idempotency_through_gateway() {
    let client = reqwest::Client::new();
    let base = stack(false).await;
    let url = format!("{base}/v1/hazards");

    let report = json!({"kind": "pothole", "lat": -23.5, "lon": -46.6});
    let first = send(
        &client,
        Method::POST,
        &url,
        Some(&report),
        &[("idempotency-key", "offline-1")],
    )
    .await;
    assert_eq!(first.status, StatusCode::CREATED);
    let id = first.body["id"].as_str().unwrap().to_string();
    let ttl = first.body["expires_at_ms"].as_u64().unwrap()
        - first.body["reported_at_ms"].as_u64().unwrap();
    assert_eq!(ttl, 90 * 24 * 60 * 60 * 1000);

    // The gateway must forward Idempotency-Key: a replay returns the original report, no confirmation.
    let replay = send(
        &client,
        Method::POST,
        &url,
        Some(&report),
        &[("idempotency-key", "offline-1")],
    )
    .await;
    assert_eq!(replay.status, StatusCode::CREATED);
    assert_eq!(replay.body["id"], first.body["id"]);
    assert_eq!(replay.body["confirmations"], 0);

    let list = get(&client, &format!("{url}?bbox=-47,-24,-46,-23")).await;
    assert_eq!(list.status, StatusCode::OK);
    assert_eq!(list.body.as_array().unwrap().len(), 1);

    let voted = post(
        &client,
        &format!("{url}/{id}/votes"),
        &json!({"vote": "confirm"}),
    )
    .await;
    assert_eq!(voted.status, StatusCode::OK);
    assert_eq!(voted.body["confirmations"], 1);

    let unknown = post(
        &client,
        &format!("{url}/{}/votes", uuid::Uuid::new_v4()),
        &json!({"vote": "deny"}),
    )
    .await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn duplicate_reports_merge_through_gateway() {
    let client = reqwest::Client::new();
    let base = stack(false).await;
    let url = format!("{base}/v1/hazards");
    let report = json!({"kind": "debris", "lat": -23.5, "lon": -46.6});

    let first = post(&client, &url, &report).await;
    let second = post(&client, &url, &report).await;
    assert_eq!(first.status, StatusCode::CREATED);
    assert_eq!(second.status, StatusCode::CREATED);
    assert_eq!(first.body["id"], second.body["id"]);
    assert_eq!(second.body["confirmations"], 1);
}

#[tokio::test]
async fn traffic_incidents_through_gateway() {
    let client = reqwest::Client::new();
    let base = stack(false).await;
    let reply = get(
        &client,
        &format!("{base}/v1/traffic?bbox=-47.2,-24,-46,-22.5"),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    let incidents = reply.body.as_array().unwrap();
    assert_eq!(incidents.len(), 3);
    assert_eq!(incidents[0]["severity"], 3);
    assert_eq!(incidents[0]["source"], "static-demo");
}

#[tokio::test]
async fn charging_plan_uses_the_trips_service_through_gateway() {
    let client = reqwest::Client::new();
    let base = stack(false).await;

    let stations = get(
        &client,
        &format!("{base}/v1/charging/stations?bbox=-47.2,-24,-46,-22.5"),
    )
    .await;
    assert_eq!(stations.status, StatusCode::OK);
    assert_eq!(stations.body.as_array().unwrap().len(), 3);

    // No profile yet: charging asks trips over HTTP and relays the documented 404.
    let missing = post(&client, &format!("{base}/v1/charging/plan"), &route()).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(missing.body, json!({"error": "vehicle not configured"}));

    let saved = put(&client, &format!("{base}/v1/vehicle"), &profile()).await;
    assert_eq!(saved.status, StatusCode::OK);

    let plan = post(&client, &format!("{base}/v1/charging/plan"), &route()).await;
    assert_eq!(plan.status, StatusCode::OK);
    assert!(plan.body["feasible"].is_boolean());
}

#[tokio::test]
async fn health_aggregates_downstream_when_enabled() {
    let client = reqwest::Client::new();
    let base = stack(true).await;
    let health = get(&client, &format!("{base}/health")).await;
    assert_eq!(health.status, StatusCode::OK);
    assert_eq!(health.body["status"], "ok");
    for service in [
        "trips", "charging", "hazards", "traffic", "routing", "search",
    ] {
        assert_eq!(health.body["services"][service], "ok", "{service}");
    }
}

#[tokio::test]
async fn cors_is_advertised_by_the_gateway() {
    let client = reqwest::Client::new();
    let base = stack(false).await;

    let reply = send(
        &client,
        Method::GET,
        &format!("{base}/v1/vehicle"),
        None,
        &[("origin", "http://127.0.0.1:5173")],
    )
    .await;
    assert_eq!(
        reply
            .headers
            .get("access-control-allow-origin")
            .unwrap()
            .to_str()
            .unwrap(),
        "*"
    );

    let preflight = send(
        &client,
        Method::OPTIONS,
        &format!("{base}/v1/vehicle"),
        None,
        &[
            ("origin", "http://127.0.0.1:5173"),
            ("access-control-request-method", "PUT"),
        ],
    )
    .await;
    assert!(preflight.status.is_success());
    assert_eq!(
        preflight
            .headers
            .get("access-control-allow-methods")
            .unwrap()
            .to_str()
            .unwrap(),
        "*"
    );
}

#[tokio::test]
async fn upstream_outage_is_a_502() {
    let client = reqwest::Client::new();
    let down = closed_url().await;
    let gateway = GatewayState::new(
        down.clone(),
        down.clone(),
        down.clone(),
        down.clone(),
        down.clone(),
        down.clone(),
        down.clone(),
        down,
        false,
    )
    .expect("gateway");
    let base = spawn(pekwaab_gateway::router(gateway)).await;

    let reply = get(&client, &format!("{base}/v1/vehicle")).await;
    assert_eq!(reply.status, StatusCode::BAD_GATEWAY);
    assert!(reply.body["error"]
        .as_str()
        .unwrap()
        .starts_with("upstream failure:"));
}

#[tokio::test]
async fn routing_is_proxied() {
    let base = stack(false).await;
    let client = reqwest::Client::new();
    let reply = post(
        &client,
        &format!("{base}/v1/route"),
        &json!({"waypoints": [
            {"lat": -23.5, "lon": -46.6, "timestamp_ms": 0},
            {"lat": -23.4, "lon": -46.5, "timestamp_ms": 0}
        ]}),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.body["distance_m"].as_f64().unwrap() > 0.0);
    assert!(reply.body["geometry"].as_array().unwrap().len() >= 2);
}

#[tokio::test]
async fn search_is_proxied() {
    let base = stack(false).await;
    let client = reqwest::Client::new();
    let reply = get(&client, &format!("{base}/v1/search?q=posto")).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn obd2_telemetry_is_proxied() {
    let base = stack(false).await;
    let client = reqwest::Client::new();
    let saved = put(&client, &format!("{base}/v1/vehicle"), &profile()).await;
    assert_eq!(saved.status, StatusCode::OK);
    let reply = post(
        &client,
        &format!("{base}/v1/obd2/telemetry"),
        &json!({"soc_percent": 61.0}),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["soc_percent"], 61.0);
}

#[tokio::test]
async fn flags_are_proxied() {
    let base = stack(false).await;
    let client = reqwest::Client::new();
    let reply = get(&client, &format!("{base}/v1/flags?user_id=user-0001")).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.body.as_array().unwrap().len() >= 3);
}

#[tokio::test]
async fn kv_is_proxied_with_the_owner_header() {
    let base = stack(false).await;
    let client = reqwest::Client::new();
    let put = client
        .put(format!("{base}/v1/kv/settings/theme"))
        .header("x-owner-id", "device-0001")
        .header("content-type", "application/json")
        .body(r#"{"value":"dark"}"#)
        .send()
        .await
        .expect("put");
    assert_eq!(put.status(), StatusCode::OK);
    let get = client
        .get(format!("{base}/v1/kv/settings/theme"))
        .header("x-owner-id", "device-0001")
        .send()
        .await
        .expect("get");
    assert_eq!(get.status(), StatusCode::OK);
    let body: Value = get.json().await.expect("json");
    assert_eq!(body["value"], "dark");
}

#[tokio::test]
async fn hazard_alerts_are_proxied() {
    let base = stack(false).await;
    let client = reqwest::Client::new();
    let report = json!({"kind": "pothole", "lat": 0.0, "lon": 0.002});
    let created = post(&client, &format!("{base}/v1/hazards"), &report).await;
    assert_eq!(created.status, StatusCode::CREATED);
    let reply = get(&client, &format!("{base}/v1/alerts?lat=0&lon=0&heading=90")).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn next_stops_are_proxied() {
    let base = stack(false).await;
    let client = reqwest::Client::new();
    let reply = client
        .post(format!("{base}/v1/route/upcoming"))
        .json(&json!({
            "waypoints": [
                {"lat": -23.56, "lon": -46.64, "timestamp_ms": 0},
                {"lat": -23.48, "lon": -46.55, "timestamp_ms": 0}
            ],
            "vehicle_kind": "electric"
        }))
        .send()
        .await
        .expect("upcoming");
    assert_eq!(reply.status(), StatusCode::OK);
    let body: Value = reply.json().await.expect("json");
    assert!(body["places"].as_array().unwrap().len() <= 4);
}
