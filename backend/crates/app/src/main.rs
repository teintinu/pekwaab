//! Process entry point: configuration, wiring and role selection.

mod config;

use std::sync::Arc;

use axum::routing::get;
use axum::Router;
use config::{AuthConfig, Provider, SeedConfig};
use pekwaab_adapters::s3::S3ObjectStore;
use pekwaab_domain::seed::{prove_read_only, DatasetProbe, StoreError};
use pekwaab_services::seed::{router as seed_router, SeedService, SeedState};

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let config = match SeedConfig::from_env(|key| std::env::var(key).ok()) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("invalid configuration: {error:?}");
            std::process::exit(1);
        }
    };

    match args.as_slice() {
        [] => serve(config, load_auth()).await,
        [command] if command == "check-s3" => check_seed(config, false).await,
        [command, flag] if command == "check-s3" && flag == "--strict" => {
            check_seed(config, true).await;
        }
        _ => {
            eprintln!("usage: pekwaab-server [check-s3 [--strict]]");
            std::process::exit(2);
        }
    }
}

async fn check_seed(config: Option<SeedConfig>, strict: bool) {
    let Some(config) = config else {
        println!("seed disabled (S3_DATASETS is not set)");
        std::process::exit(if strict { 1 } else { 0 });
    };
    match probe(&config).await {
        Ok(()) => println!(
            "seed read-only proven for {} datasets",
            config.datasets.len()
        ),
        Err(error) => {
            eprintln!("s3_not_read_only: {error}");
            std::process::exit(1);
        }
    }
}

async fn serve(config: Option<SeedConfig>, auth: Option<AuthConfig>) {
    let app = match config {
        Some(config) => {
            if let Err(error) = probe(&config).await {
                eprintln!("s3_not_read_only: {error}");
                std::process::exit(1);
            }
            let store =
                Arc::new(build_store(&config).expect("store builds after a successful probe"));
            let buckets = config
                .datasets
                .iter()
                .map(|dataset| (dataset.name.clone(), dataset.bucket.clone()))
                .collect();
            let service = Arc::new(SeedService::new(store, buckets, config.proxy_max_bytes));
            println!("seed proxy enabled: {} datasets", config.datasets.len());
            seed_router(SeedState::new(service, config.proxy_cache_seconds))
        }
        None => {
            println!("seed disabled; serving health only");
            Router::new().route("/healthz", get(|| async { "ok" }))
        }
    };

    match &auth {
        Some(auth) => println!("auth: {}", auth_summary(auth)),
        None => println!("auth disabled; login unavailable"),
    }

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8080);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .expect("bind the listening socket");
    println!("pekwaab-server listening on :{port}");
    axum::serve(listener, app).await.expect("serve HTTP");
}

fn load_auth() -> Option<AuthConfig> {
    match AuthConfig::from_env(|key| std::env::var(key).ok()) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("invalid auth configuration: {error:?}");
            std::process::exit(1);
        }
    }
}

fn auth_summary(config: &AuthConfig) -> String {
    let providers = config
        .providers
        .iter()
        .map(|provider| {
            let name = match provider.provider {
                Provider::Google => "google",
                Provider::Apple => "apple",
                Provider::Microsoft => "microsoft",
            };
            let extras = [
                provider.client_secret.is_some(),
                provider.tenant.is_some(),
                provider.team_id.is_some(),
                provider.key_id.is_some(),
                provider.private_key.is_some(),
            ]
            .iter()
            .filter(|present| **present)
            .count();
            format!(
                "{name}(client_id={},extras={extras})",
                !provider.client_id.is_empty()
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("{} providers [{}]", config.providers.len(), providers)
}

fn build_store(config: &SeedConfig) -> Result<S3ObjectStore, StoreError> {
    S3ObjectStore::new(
        &config.endpoint,
        &config.region,
        &config.access_key,
        &config.secret_key,
        config.force_path_style,
        config.datasets.iter().map(|dataset| dataset.bucket.clone()),
    )
}

async fn probe(config: &SeedConfig) -> Result<(), String> {
    let store = build_store(config).map_err(|error| error.to_string())?;
    let datasets = config
        .datasets
        .iter()
        .map(|dataset| DatasetProbe {
            dataset: dataset.name.clone(),
            bucket: dataset.bucket.clone(),
            probe_object: config.probe_object.clone(),
        })
        .collect::<Vec<_>>();
    prove_read_only(&store, &datasets, &probe_id())
        .await
        .map_err(|error| error.to_string())
}

fn probe_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    format!("{}-{nanos}", std::process::id())
}
