//! Process entry point: configuration, wiring and role selection.

mod config;

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::routing::get;
use axum::Router;
use config::{AuthConfig, Provider, SeedConfig};
use pekwaab_adapters::clock::SystemClock;
use pekwaab_adapters::cloudflare::{CloudflareTurn, UnavailableTurn};
use pekwaab_adapters::crypto::{RandomTokens, Sha256Hasher};
use pekwaab_adapters::oidc::OidcProvider;
use pekwaab_adapters::s3::S3ObjectStore;
use pekwaab_domain::auth::{AccountId, AuthError, IdentityProvider};
use pekwaab_domain::node::TurnBroker;
use pekwaab_domain::seed::{prove_read_only, DatasetProbe, StoreError};
use pekwaab_services::auth::{router as auth_router, AuthService, AuthSettings};
use pekwaab_services::p2p::{router as p2p_router, NodeService, P2pState, SessionLookup};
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

    let mut app = app;
    match &auth {
        Some(auth) => {
            let (router, service, enabled) = build_auth(auth).await;
            println!("auth enabled: {enabled} provider(s)");
            app = app.merge(router);
            app = app.merge(build_p2p(auth, service));
        }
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

async fn build_auth(config: &AuthConfig) -> (Router, Arc<AuthService>, usize) {
    let mut providers: BTreeMap<String, Arc<dyn IdentityProvider>> = BTreeMap::new();
    for provider in &config.providers {
        let id = match provider.provider {
            Provider::Google => "google",
            Provider::Apple => "apple",
            Provider::Microsoft => "microsoft",
        };
        let issuer = match provider.provider {
            Provider::Google => "https://accounts.google.com".to_owned(),
            Provider::Apple => "https://appleid.apple.com".to_owned(),
            Provider::Microsoft => {
                let tenant = provider.tenant.as_deref().unwrap_or("common");
                format!("https://login.microsoftonline.com/{tenant}/v2.0")
            }
        };
        let redirect_uri = format!(
            "{}/v1/auth/callback/{id}",
            config.public_base_url.trim_end_matches('/')
        );
        let client_secret = match provider.client_secret.as_deref() {
            Some(secret) => secret.to_owned(),
            None if provider.provider == Provider::Apple => {
                let (Some(team_id), Some(key_id), Some(private_key)) = (
                    provider.team_id.as_deref(),
                    provider.key_id.as_deref(),
                    provider.private_key.as_deref(),
                ) else {
                    eprintln!("auth: provider {id} disabled (missing Apple team/key)");
                    continue;
                };
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|elapsed| elapsed.as_secs())
                    .unwrap_or_default();
                match pekwaab_adapters::apple::client_secret(
                    &provider.client_id,
                    team_id,
                    key_id,
                    private_key,
                    now,
                ) {
                    Ok(secret) => secret,
                    Err(error) => {
                        eprintln!("auth: provider {id} disabled: {error}");
                        continue;
                    }
                }
            }
            None => {
                eprintln!("auth: provider {id} disabled (missing client secret)");
                continue;
            }
        };
        match OidcProvider::connect(&issuer, &provider.client_id, &client_secret, &redirect_uri)
            .await
        {
            Ok(client) => {
                providers.insert(id.to_owned(), Arc::new(client));
            }
            Err(error) => eprintln!("auth: provider {id} disabled: {error}"),
        }
    }

    let enabled = providers.len();
    let settings = AuthSettings {
        public_base_url: config.public_base_url.clone(),
        ..AuthSettings::default()
    };
    let service = Arc::new(AuthService::new(
        providers,
        Arc::new(RandomTokens),
        Arc::new(Sha256Hasher),
        Arc::new(SystemClock),
        settings,
    ));
    (auth_router(service.clone()), service, enabled)
}

struct Sessions(Arc<AuthService>);

impl SessionLookup for Sessions {
    fn account(&self, token: &str) -> Result<AccountId, AuthError> {
        self.0.session(token).map(|view| view.account)
    }
}

fn build_p2p(config: &AuthConfig, auth: Arc<AuthService>) -> Router {
    let clock: Arc<dyn pekwaab_domain::auth::Clock> = Arc::new(SystemClock);
    let nodes = Arc::new(NodeService::new(
        std::env::var("P2P_SECRET").unwrap_or_else(|_| format!("dev-{}", config.public_base_url)),
        clock.clone(),
        Arc::new(RandomTokens),
        Arc::new(Sha256Hasher),
    ));
    let turn: Arc<dyn TurnBroker> = match (
        std::env::var("CLOUDFLARE_TURN_KEY_ID"),
        std::env::var("CLOUDFLARE_TURN_API_TOKEN"),
    ) {
        (Ok(key), Ok(token)) if !key.is_empty() && !token.is_empty() => {
            Arc::new(CloudflareTurn::new(key, token))
        }
        _ => Arc::new(UnavailableTurn),
    };
    let signal_url = format!(
        "{}/v1/signal",
        config
            .public_base_url
            .trim_end_matches('/')
            .replace("http://", "ws://")
            .replace("https://", "wss://")
    );
    p2p_router(P2pState::new(
        nodes,
        Arc::new(Sessions(auth)),
        turn,
        clock,
        signal_url,
        "/v1/turn".to_owned(),
    ))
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
