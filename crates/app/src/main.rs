//! Pekwaab binary: wires adapters into the HTTP service.

use std::sync::Arc;

use pekwaab_api::{router, AppState};
use pekwaab_ocm::{StaticStations, StaticTraffic};
use pekwaab_storage::{InMemoryHazardRepository, InMemoryVehicleRepository, SystemClock};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "pekwaab=info,tower_http=info".into()),
        )
        .init();

    let state = AppState::new(
        Arc::new(InMemoryVehicleRepository::new()),
        Arc::new(InMemoryHazardRepository::new()),
        Arc::new(StaticStations::new()),
        Arc::new(StaticTraffic::default()),
        Arc::new(SystemClock),
    );

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8080);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .unwrap_or_else(|error| panic!("cannot bind port {port}: {error}"));
    tracing::info!("pekwaab listening on http://0.0.0.0:{port}");
    axum::serve(listener, router(state))
        .await
        .expect("server error");
}
