//! Downloads/updates external OSM data used by the planner (fuel and charging POIs).
//!
//! The service keeps the PostGIS database up to date; the test/production volume survives restarts.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::State as AxumState;
use axum::routing::{get, post};
use axum::{Json, Router};
use postgres::{Client, NoTls};
use serde::Deserialize;

#[derive(Clone)]
struct Status {
    imported: Arc<AtomicU64>,
    last_error: Arc<std::sync::Mutex<Option<String>>>,
}

#[derive(Debug, Deserialize)]
struct OverpassResponse {
    #[serde(default)]
    elements: Vec<Element>,
}

#[derive(Debug, Deserialize)]
struct Element {
    id: i64,
    #[serde(default)]
    lat: Option<f64>,
    #[serde(default)]
    lon: Option<f64>,
    #[serde(default)]
    center: Option<Center>,
    #[serde(default)]
    tags: Tags,
}

#[derive(Debug, Deserialize)]
struct Center {
    lat: f64,
    lon: f64,
}

#[derive(Debug, Default, Deserialize)]
struct Tags {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    amenity: Option<String>,
    #[serde(default)]
    maxpower: Option<String>,
    #[serde(default, rename = "charging_station:output")]
    output: Option<String>,
    #[serde(default, rename = "socket:type2")]
    socket_type2: Option<String>,
    #[serde(default, rename = "socket:type2_combo")]
    socket_ccs2: Option<String>,
    #[serde(default, rename = "socket:chademo")]
    socket_chademo: Option<String>,
}

pub async fn run(
    postgis_url: String,
    overpass_url: String,
    bbox: String,
    interval_hours: u64,
) -> anyhow::Result<()> {
    let status = Status {
        imported: Arc::new(AtomicU64::new(0)),
        last_error: Arc::new(std::sync::Mutex::new(None)),
    };
    let status_for_health = status.clone();
    let app = Router::new()
        .route(
            "/health",
            get(move |AxumState(state): AxumState<Status>| async move {
                Json(serde_json::json!({
                  "status": "ok",
                  "service": "importer",
                  "imported": state.imported.load(Ordering::Relaxed),
                  "last_error": state.last_error.lock().ok().and_then(|value| value.clone()),
                }))
            }),
        )
        .route(
            "/import",
            post(move |AxumState(state): AxumState<Status>| async move {
                match import(
                    &postgis_url_clone(),
                    &overpass_url_clone(),
                    &bbox_clone(),
                    &state,
                )
                .await
                {
                    Ok(count) => Json(serde_json::json!({ "status": "ok", "imported": count })),
                    Err(error) => {
                        Json(serde_json::json!({ "status": "error", "error": error.to_string() }))
                    }
                }
            }),
        )
        .with_state(status_for_health);
    let port = std::env::var("IMPORT_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8091);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    let (shutdown_tx, shutdown_rx) = tokio::sync::watch::channel(false);
    let health = tokio::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                let mut rx = shutdown_rx;
                let _ = rx.changed().await;
            })
            .await
    });
    loop {
        let _ = import(&postgis_url, &overpass_url, &bbox, &status).await;
        tokio::select! {
          _ = tokio::signal::ctrl_c() => break,
          _ = tokio::time::sleep(Duration::from_secs(interval_hours.max(1) * 3600)) => {}
        }
    }
    let _ = shutdown_tx.send(true);
    let _ = health.await;
    Ok(())
}

fn postgis_url_clone() -> String {
    std::env::var("POSTGIS_URL").unwrap_or_default()
}

fn overpass_url_clone() -> String {
    std::env::var("OVERPASS_URL")
        .unwrap_or_else(|_| "https://overpass-api.de/api/interpreter".into())
}

fn bbox_clone() -> String {
    std::env::var("IMPORT_BBOX").unwrap_or_else(|_| "-24.5,-54.5,-22.0,-42.0".into())
}

async fn import(
    postgis_url: &str,
    overpass_url: &str,
    bbox: &str,
    status: &Status,
) -> anyhow::Result<u64> {
    let bbox = bbox.to_string();
    let query = format!(
    "[out:json][timeout:180];(node[\"amenity\"~\"^(fuel|charging_station)$\"]({bbox});way[\"amenity\"~\"^(fuel|charging_station)$\"]({bbox}););out center tags;"
  );
    let url = overpass_url.to_string();
    let body = tokio::task::spawn_blocking(move || {
        reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(240))
            .build()?
            .post(&url)
            .form(&[("data", query)])
            .send()?
            .text()
    })
    .await??;
    let parsed: OverpassResponse = serde_json::from_str(&body)?;
    let db = postgis_url.to_string();
    let count = tokio::task::spawn_blocking(move || -> anyhow::Result<u64> {
        let mut client = Client::connect(&db, NoTls)?;
        client.batch_execute(
            "CREATE TABLE IF NOT EXISTS amenities (
         node_id bigint NOT NULL,
         osm_id bigint NOT NULL,
         name text,
         category text NOT NULL,
         power_kw real,
         connectors text,
         geom geometry(Point,4326) NOT NULL
       );
       CREATE INDEX IF NOT EXISTS amenities_geom_idx ON amenities USING gist (geom);
       DELETE FROM amenities WHERE category IN ('fuel','charging');",
        )?;
        let mut count = 0;
        let mut transaction = client.transaction()?;
        for element in parsed.elements {
            let Some(amenity) = element.tags.amenity.as_deref() else {
                continue;
            };
            if amenity != "fuel" && amenity != "charging_station" {
                continue;
            }
            let (lat, lon) = match (element.lat, element.lon) {
                (Some(lat), Some(lon)) => (lat, lon),
                _ => match element.center {
                    Some(center) => (center.lat, center.lon),
                    None => continue,
                },
            };
            let power = element
                .tags
                .output
                .or(element.tags.maxpower)
                .and_then(|value| value.split_whitespace().next().map(str::to_string))
                .and_then(|value| value.replace(',', ".").parse::<f32>().ok());
            let mut connectors = Vec::new();
            if element.tags.socket_type2.is_some() {
                connectors.push("type2");
            }
            if element.tags.socket_ccs2.is_some() {
                connectors.push("ccs2");
            }
            if element.tags.socket_chademo.is_some() {
                connectors.push("chademo");
            }
            transaction.execute(
        "INSERT INTO amenities (node_id, osm_id, name, category, power_kw, connectors, geom)
         VALUES ($1,$2,$3,$4,$5,$6,ST_SetSRID(ST_MakePoint($7,$8),4326))",
        &[
          &element.id,
          &element.id,
          &element.tags.name,
          &(if amenity == "charging_station" { "charging" } else { "fuel" }),
          &power,
          &connectors.join(","),
          &lon,
          &lat,
        ],
      )?;
            count += 1;
        }
        transaction.commit()?;
        Ok(count)
    })
    .await??;
    status.imported.store(count, Ordering::Relaxed);
    *status
        .last_error
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = None;
    Ok(count)
}
