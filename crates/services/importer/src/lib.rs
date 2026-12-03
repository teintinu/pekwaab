//! Downloads/updates external OSM data used by the planner (fuel and charging POIs).
//!
//! The service keeps the PostGIS database up to date; the test/production volume survives restarts.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use aws_sdk_s3::primitives::ByteStream;
use axum::extract::State as AxumState;
use axum::routing::{get, post};
use axum::{Json, Router};
use postgres::{Client, NoTls};
use serde::Deserialize;

type PoiRow = (
    i64,
    Option<String>,
    String,
    Option<f32>,
    String,
    Option<f32>,
    String,
    f64,
    f64,
);
type TollRow = (
    i64,
    Option<String>,
    Option<String>,
    String,
    String,
    f64,
    f64,
);

#[derive(Clone)]
struct Status {
    imported: Arc<AtomicU64>,
    last_success_ms: Arc<AtomicU64>,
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
    #[serde(default)]
    barrier: Option<String>,
    #[serde(default)]
    highway: Option<String>,
    #[serde(default)]
    operator: Option<String>,
    #[serde(default)]
    currency: Option<String>,
    #[serde(default)]
    charge: Option<String>,
    #[serde(default)]
    fee: Option<String>,
}

#[derive(Clone)]
struct S3Store {
    client: aws_sdk_s3::Client,
    bucket: String,
}

impl S3Store {
    fn from_env() -> Option<Self> {
        let bucket = std::env::var("S3_BUCKET_IMPORTS").ok()?;
        let endpoint = std::env::var("S3_ENDPOINT").ok()?;
        let region = std::env::var("S3_REGION").unwrap_or_else(|_| "us-east-1".into());
        let access = std::env::var("S3_ACCESS_KEY").ok()?;
        let secret = std::env::var("S3_SECRET_KEY").ok()?;
        let credentials = aws_sdk_s3::config::Credentials::new(access, secret, None, None, "env");
        let config = aws_sdk_s3::config::Builder::new()
            .behavior_version_latest()
            .region(aws_sdk_s3::config::Region::new(region))
            .credentials_provider(credentials)
            .endpoint_url(endpoint)
            .force_path_style(true)
            .build();
        Some(Self {
            client: aws_sdk_s3::Client::from_conf(config),
            bucket,
        })
    }
}

pub async fn run(
    postgis_url: String,
    overpass_url: String,
    bbox: String,
    interval_hours: u64,
) -> anyhow::Result<()> {
    let status = Status {
        imported: Arc::new(AtomicU64::new(0)),
        last_success_ms: Arc::new(AtomicU64::new(0)),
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
                "last_success_ms": state.last_success_ms.load(Ordering::Relaxed),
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
        match import(&postgis_url, &overpass_url, &bbox, &status).await {
            Ok(count) => eprintln!("importer: imported {count} stations"),
            Err(error) => {
                *status
                    .last_error
                    .lock()
                    .unwrap_or_else(|poison| poison.into_inner()) = Some(error.to_string());
                eprintln!("importer: failed: {error:?}");
            }
        }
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
    eprintln!("importer: starting import");
    let bbox = bbox.to_string();
    let query = format!(
    "[out:json][timeout:180];(node[\"amenity\"~\"^(fuel|charging_station)$\"]({bbox});way[\"amenity\"~\"^(fuel|charging_station)$\"]({bbox});node[\"barrier\"=\"toll_booth\"]({bbox});way[\"barrier\"=\"toll_booth\"]({bbox});node[\"highway\"=\"toll_gate\"]({bbox});way[\"highway\"=\"toll_gate\"]({bbox}););out center tags;"
  );
    let body = if let Ok(path) = std::env::var("IMPORT_FILE") {
        tokio::task::spawn_blocking(move || std::fs::read_to_string(path)).await??
    } else {
        'mirror: {
            if std::env::var("IMPORT_MIRROR_FIRST").ok().as_deref() == Some("1") {
                let mirror = std::env::var("IMPORT_MIRROR_URL").unwrap_or_else(|_| {
                "https://raw.githubusercontent.com/teintinu/pekwaab/main/deploy/test/init/overpass.json".into()
            });
                let client = reqwest::blocking::Client::builder()
                    .timeout(Duration::from_secs(60))
                    .build()?;
                if let Ok(response) = client.get(&mirror).send() {
                    if let Ok(body) = response.text() {
                        if body.trim_start().starts_with('{') {
                            eprintln!("importer: using mirror {mirror}");
                            break 'mirror body;
                        }
                    }
                }
            }
            let mut urls = vec![overpass_url.to_string()];
            if let Ok(configured) = std::env::var("OVERPASS_URLS") {
                urls.extend(
                    configured
                        .split(',')
                        .map(str::trim)
                        .filter(|url| !url.is_empty())
                        .map(str::to_string),
                );
            } else {
                urls.push("https://overpass.kumi.systems/api/interpreter".into());
                urls.push("https://overpass-api.de/api/interpreter".into());
            }
            urls.dedup();
            let query = query.clone();
            tokio::task::spawn_blocking(move || -> anyhow::Result<String> {
            let client = reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(240))
                .build()?;
            let mut last = String::new();
            for url in urls {
                match client
                    .post(&url)
                    .header("User-Agent", "pekwaab-importer/0.0.1")
                    .form(&[("data", query.as_str())])
                    .send()
                {
                    Ok(response) => match response.text() {
                        Ok(body) if body.trim_start().starts_with('{') => return Ok(body),
                        Ok(body) => {
                            eprintln!("importer: {url} returned non-json ({} bytes)", body.len());
                            last = body;
                        }
                        Err(error) => eprintln!("importer: {url} body failed: {error}"),
                    },
                    Err(error) => eprintln!("importer: {url} request failed: {error}"),
                }
            }
            let mirror = std::env::var("IMPORT_MIRROR_URL").unwrap_or_else(|_| {
                "https://raw.githubusercontent.com/teintinu/pekwaab/main/deploy/test/init/overpass.json".into()
            });
            if let Ok(response) = client.get(&mirror).send() {
                if let Ok(body) = response.text() {
                    if body.trim_start().starts_with('{') {
                        eprintln!("importer: using mirror {mirror}");
                        return Ok(body);
                    }
                }
            }
            anyhow::bail!("all Overpass endpoints failed; last body: {last:.200}")
        })
        .await??
        }
    };
    eprintln!("importer: body ready ({} bytes)", body.len());
    if let Some(s3) = S3Store::from_env() {
        eprintln!("importer: uploading snapshot to s3");
        let key = format!("overpass/{}.json", now_ms());
        let upload = s3
            .client
            .put_object()
            .bucket(&s3.bucket)
            .key(&key)
            .content_type("application/json")
            .body(ByteStream::from(body.clone().into_bytes()))
            .send();
        match tokio::time::timeout(Duration::from_secs(30), upload).await {
            Ok(Ok(_)) => eprintln!("importer: snapshot uploaded"),
            Ok(Err(error)) => eprintln!("importer: s3 upload failed: {error}"),
            Err(_) => eprintln!("importer: s3 upload timed out"),
        }
    }
    eprintln!("importer: parsing overpass");
    let parsed: OverpassResponse = serde_json::from_str(&body)?;
    if parsed.elements.is_empty() {
        let preview: String = body.chars().take(500).collect();
        return Err(anyhow::anyhow!(
            "empty Overpass response, refusing to wipe PostGIS: {preview}"
        ));
    }
    eprintln!("importer: parsing done, writing postgis");
    let db = postgis_url.to_string();
    let count = tokio::task::spawn_blocking(move || -> anyhow::Result<u64> {
        eprintln!("importer: connecting postgis");
        let mut client = Client::connect(&db, NoTls)?;
        eprintln!("importer: postgis connected");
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
       ALTER TABLE amenities ADD COLUMN IF NOT EXISTS price_per_unit real;
       ALTER TABLE amenities ADD COLUMN IF NOT EXISTS price_currency text;
       CREATE INDEX IF NOT EXISTS amenities_geom_idx ON amenities USING gist (geom);
       CREATE TABLE IF NOT EXISTS toll_plazas (
         node_id bigint NOT NULL,
         osm_id bigint NOT NULL,
         name text,
         operator text,
         country_code text,
         currency text,
         geom geometry(Point,4326) NOT NULL
       );
       ALTER TABLE toll_plazas ADD COLUMN IF NOT EXISTS node_id bigint;
       CREATE INDEX IF NOT EXISTS toll_plazas_geom_idx ON toll_plazas USING gist (geom);
       DELETE FROM amenities WHERE category IN ('fuel','charging');",
        )?;
        let mut count = 0;
        let mut rows: Vec<PoiRow> = Vec::new();
        let mut tolls: Vec<TollRow> = Vec::new();
        let mut transaction = client.transaction()?;
        for element in parsed.elements {
            let is_toll = element.tags.barrier.as_deref() == Some("toll_booth")
                || element.tags.highway.as_deref() == Some("toll_gate");
            let Some(amenity) = element.tags.amenity.as_deref() else {
                if !is_toll {
                    continue;
                }
                let (lat, lon) = match (element.lat, element.lon) {
                    (Some(lat), Some(lon)) => (lat, lon),
                    _ => match element.center {
                        Some(center) => (center.lat, center.lon),
                        None => continue,
                    },
                };
                tolls.push((
                    element.id,
                    element.tags.name,
                    element.tags.operator,
                    "BR".into(),
                    element.tags.currency.unwrap_or_else(|| "BRL".into()),
                    lon,
                    lat,
                ));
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
            let price = element
                .tags
                .charge
                .as_deref()
                .and_then(parse_price)
                .or_else(|| (element.tags.fee.as_deref() == Some("no")).then_some(0.0));
            rows.push((
                element.id,
                element.tags.name,
                if amenity == "charging_station" { "charging" } else { "fuel" }.to_string(),
                power,
                connectors.join(","),
                price,
                element.tags.currency.unwrap_or_else(|| "BRL".into()),
                lon,
                lat,
            ));
            count += 1;
        }
        for chunk in rows.chunks(500) {
            let mut sql = String::from(
                "INSERT INTO amenities (node_id, osm_id, name, category, power_kw, connectors, price_per_unit, price_currency, geom) VALUES ",
            );
            let mut params: Vec<Box<dyn postgres::types::ToSql + Sync>> = Vec::new();
            for (index, (id, name, category, power, connectors, price, currency, lon, lat)) in chunk.iter().enumerate() {
                if index > 0 { sql.push(','); }
                let base = index * 10 + 1;
                sql.push_str(&format!(
                    "(${base},${},${},${},${},${},${},${},ST_SetSRID(ST_MakePoint(${},${}),4326))",
                    base + 1, base + 2, base + 3, base + 4, base + 5, base + 6, base + 7, base + 8, base + 9
                ));
                params.push(Box::new(*id));
                params.push(Box::new(*id));
                params.push(Box::new(name.clone()));
                params.push(Box::new(category.clone()));
                params.push(Box::new(*power));
                params.push(Box::new(connectors.clone()));
                params.push(Box::new(*price));
                params.push(Box::new(currency.clone()));
                params.push(Box::new(*lon));
                params.push(Box::new(*lat));
            }
            let refs: Vec<&(dyn postgres::types::ToSql + Sync)> =
                params.iter().map(|value| value.as_ref()).collect();
            transaction.execute(sql.as_str(), &refs)?;
        }
        if !tolls.is_empty() {
            transaction.execute("DELETE FROM toll_plazas", &[])?;
            for (id, name, operator, country, currency, lon, lat) in tolls {
                transaction.execute(
                    "INSERT INTO toll_plazas (node_id,osm_id,name,operator,country_code,currency,geom) VALUES ($1,$1,$2,$3,$4,$5,ST_SetSRID(ST_MakePoint($6,$7),4326))",
                    &[&id, &name, &operator, &country, &currency, &lon, &lat],
                )?;
            }
        }
        transaction.commit()?;
        eprintln!("importer: postgis committed {count}");
        Ok(count)
    })
    .await??;
    status.imported.store(count, Ordering::Relaxed);
    status.last_success_ms.store(now_ms(), Ordering::Relaxed);
    *status
        .last_error
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = None;
    Ok(count)
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn parse_price(value: &str) -> Option<f32> {
    let normalized = value.replace(',', ".");
    let start = normalized.find(|c: char| c.is_ascii_digit())?;
    let number: String = normalized[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    number.parse().ok().filter(|price: &f32| *price >= 0.0)
}
