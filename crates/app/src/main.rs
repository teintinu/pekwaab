//! Pekwaab binary: runs the whole backend, one service, or the gateway.
//!
//! `PEKWAAB_ROLE` selects the topology:
//!
//! - `all` (default): every service plus the gateway in one process, ports 8081-8088 and 8080;
//! - `gateway`: only the public edge on 8080;
//! - `trips`, `charging`, `hazards`, `traffic`, `routing`, `search`, `flags`, `kv`: one service.
//!
//! Ports and upstream URLs are environment-driven; see `docs/architecture.md`. When `SQLITE_DIR`
//! (or a per-service `*_SQLITE_PATH`) is set the stateful services persist to SQLite; otherwise
//! they keep the in-memory repositories used by tests and local runs.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use pekwaab_domain::ports::{
    AmenityProvider, FeatureFlagRepository, HazardRepository, KvStore, VehicleRepository,
};
use pekwaab_ocm::{StaticStations, StaticTraffic};
use pekwaab_sqlite::{
    SqliteFeatureFlagRepository, SqliteHazardRepository, SqliteKvStore, SqliteVehicleRepository,
};
use pekwaab_storage::{InMemoryHazardRepository, InMemoryVehicleRepository, SystemClock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    All,
    Gateway,
    Trips,
    Charging,
    Hazards,
    Traffic,
    Routing,
    Search,
    Flags,
    Kv,
    Swarm,
    Seed,
    Admin,
    Importer,
}

impl Role {
    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "all" => Some(Self::All),
            "gateway" => Some(Self::Gateway),
            "trips" => Some(Self::Trips),
            "charging" => Some(Self::Charging),
            "hazards" => Some(Self::Hazards),
            "traffic" => Some(Self::Traffic),
            "routing" => Some(Self::Routing),
            "search" => Some(Self::Search),
            "flags" => Some(Self::Flags),
            "kv" => Some(Self::Kv),
            "swarm" => Some(Self::Swarm),
            "seed" => Some(Self::Seed),
            "admin" => Some(Self::Admin),
            "importer" => Some(Self::Importer),
            _ => None,
        }
    }
}

struct Server {
    name: &'static str,
    listener: tokio::net::TcpListener,
    router: Router,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "pekwaab=info,tower_http=info".into()),
        )
        .init();

    if let Err(error) = run().await {
        tracing::error!(%error, "pekwaab stopped");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let raw = std::env::var("PEKWAAB_ROLE").unwrap_or_else(|_| "all".into());
    let role = Role::parse(&raw).ok_or_else(|| {
        format!("unknown PEKWAAB_ROLE {raw:?}; expected all|gateway|trips|charging|hazards|traffic|routing|search|flags|kv|swarm|seed|admin|importer")
    })?;
    tracing::info!(?role, "starting pekwaab");

    match role {
        Role::All => run_all().await,
        Role::Gateway => {
            let server = bind_server(
                "gateway",
                selected_port("GATEWAY_PORT", 8080),
                pekwaab_gateway::router(gateway_state()?),
            )
            .await?;
            run_servers(vec![server]).await?;
            Ok(())
        }
        Role::Trips => {
            let server = bind_server(
                "trips",
                selected_port("TRIPS_PORT", 8081),
                pekwaab_trips::router(trips_state()?),
            )
            .await?;
            run_servers(vec![server]).await?;
            Ok(())
        }
        Role::Charging => {
            let state = pekwaab_charging::State::new(
                charging_provider(),
                env_url("TRIPS_URL", "http://127.0.0.1:8081"),
            )?
            .with_fuel(fuel_provider());
            let server = bind_server(
                "charging",
                selected_port("CHARGING_PORT", 8082),
                pekwaab_charging::router(state),
            )
            .await?;
            run_servers(vec![server]).await?;
            Ok(())
        }
        Role::Hazards => {
            let server = bind_server(
                "hazards",
                selected_port("HAZARDS_PORT", 8083),
                pekwaab_hazards::router(hazards_state()?),
            )
            .await?;
            run_servers(vec![server]).await?;
            Ok(())
        }
        Role::Traffic => {
            let server = bind_server(
                "traffic",
                selected_port("TRAFFIC_PORT", 8084),
                pekwaab_traffic::router(traffic_state()),
            )
            .await?;
            run_servers(vec![server]).await?;
            Ok(())
        }
        Role::Routing => {
            let server = bind_server(
                "routing",
                selected_port("ROUTING_PORT", 8085),
                pekwaab_routing::router(routing_state()),
            )
            .await?;
            run_servers(vec![server]).await?;
            Ok(())
        }
        Role::Search => {
            let server = bind_server(
                "search",
                selected_port("SEARCH_PORT", 8086),
                pekwaab_search::router(search_state()),
            )
            .await?;
            run_servers(vec![server]).await?;
            Ok(())
        }
        Role::Flags => {
            let server = bind_server(
                "flags",
                selected_port("FLAGS_PORT", 8087),
                pekwaab_flags::router(flags_state()?),
            )
            .await?;
            run_servers(vec![server]).await?;
            Ok(())
        }
        Role::Kv => {
            let server = bind_server(
                "kv",
                selected_port("KV_PORT", 8088),
                pekwaab_kv::router(kv_state()?),
            )
            .await?;
            run_servers(vec![server]).await?;
            Ok(())
        }
        Role::Swarm => {
            let server = bind_server(
                "swarm",
                selected_port("SWARM_PORT", 8089),
                pekwaab_swarm::router(pekwaab_swarm::State::new()),
            )
            .await?;
            run_servers(vec![server]).await?;
            Ok(())
        }
        Role::Seed => {
            pekwaab_seed::run(
                env_port("SEED_P2P_PORT", 8090),
                env_port("SEED_WS_PORT", 8091),
                env_port("SEED_HEALTH_PORT", 8095),
            )
            .await?;
            Ok(())
        }
        Role::Importer => {
            let url = std::env::var("POSTGIS_URL").unwrap_or_default();
            let overpass = std::env::var("OVERPASS_URL")
                .unwrap_or_else(|_| "https://overpass-api.de/api/interpreter".into());
            let bbox =
                std::env::var("IMPORT_BBOX").unwrap_or_else(|_| "-24.5,-54.5,-22.0,-42.0".into());
            let hours = std::env::var("IMPORT_INTERVAL_HOURS")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(24);
            pekwaab_importer::run(url, overpass, bbox, hours).await?;
            Ok(())
        }
        Role::Admin => {
            let server = bind_server(
                "admin",
                selected_port("ADMIN_PORT", 8092),
                pekwaab_admin::router(),
            )
            .await?;
            run_servers(vec![server]).await?;
            Ok(())
        }
    }
}

async fn run_all() -> Result<(), Box<dyn std::error::Error>> {
    let trips_port = env_port("TRIPS_PORT", 8081);
    let charging_port = env_port("CHARGING_PORT", 8082);
    let hazards_port = env_port("HAZARDS_PORT", 8083);
    let traffic_port = env_port("TRAFFIC_PORT", 8084);
    let routing_port = env_port("ROUTING_PORT", 8085);
    let search_port = env_port("SEARCH_PORT", 8086);
    let flags_port = env_port("FLAGS_PORT", 8087);
    let kv_port = env_port("KV_PORT", 8088);
    let swarm_port = env_port("SWARM_PORT", 8089);
    let gateway_port = selected_port("GATEWAY_PORT", 8080);

    let trips_url = env_url("TRIPS_URL", &format!("http://127.0.0.1:{trips_port}"));
    let charging_url = env_url("CHARGING_URL", &format!("http://127.0.0.1:{charging_port}"));
    let hazards_url = env_url("HAZARDS_URL", &format!("http://127.0.0.1:{hazards_port}"));
    let traffic_url = env_url("TRAFFIC_URL", &format!("http://127.0.0.1:{traffic_port}"));
    let routing_url = env_url("ROUTING_URL", &format!("http://127.0.0.1:{routing_port}"));
    let search_url = env_url("SEARCH_URL", &format!("http://127.0.0.1:{search_port}"));
    let flags_url = env_url("FLAGS_URL", &format!("http://127.0.0.1:{flags_port}"));
    let kv_url = env_url("KV_URL", &format!("http://127.0.0.1:{kv_port}"));

    let charging = pekwaab_charging::State::new(charging_provider(), trips_url.clone())?
        .with_fuel(fuel_provider());
    let gateway = pekwaab_gateway::State::new(
        trips_url,
        charging_url,
        hazards_url,
        traffic_url,
        routing_url,
        search_url,
        flags_url,
        kv_url,
        env_flag("GATEWAY_HEALTH_AGGREGATE", false),
    )?;

    let servers = vec![
        bind_server("trips", trips_port, pekwaab_trips::router(trips_state()?)).await?,
        bind_server(
            "charging",
            charging_port,
            pekwaab_charging::router(charging),
        )
        .await?,
        bind_server(
            "hazards",
            hazards_port,
            pekwaab_hazards::router(hazards_state()?),
        )
        .await?,
        bind_server(
            "traffic",
            traffic_port,
            pekwaab_traffic::router(traffic_state()),
        )
        .await?,
        bind_server(
            "routing",
            routing_port,
            pekwaab_routing::router(routing_state()),
        )
        .await?,
        bind_server(
            "search",
            search_port,
            pekwaab_search::router(search_state()),
        )
        .await?,
        bind_server("flags", flags_port, pekwaab_flags::router(flags_state()?)).await?,
        bind_server("kv", kv_port, pekwaab_kv::router(kv_state()?)).await?,
        bind_server(
            "swarm",
            swarm_port,
            pekwaab_swarm::router(pekwaab_swarm::State::new()),
        )
        .await?,
        bind_server("gateway", gateway_port, pekwaab_gateway::router(gateway)).await?,
    ];
    run_servers(servers).await?;
    Ok(())
}

/// Trips state: SQLite when `SQLITE_DIR`/`TRIPS_SQLITE_PATH` is set, in memory otherwise.
fn trips_state() -> Result<pekwaab_trips::State, Box<dyn std::error::Error>> {
    let vehicles: Arc<dyn VehicleRepository> = match sqlite_path("TRIPS", "trips.sqlite") {
        Some(path) => Arc::new(
            SqliteVehicleRepository::open(&path)
                .map_err(|error| format!("cannot open {}: {error}", path.display()))?,
        ),
        None => Arc::new(InMemoryVehicleRepository::new()),
    };
    Ok(pekwaab_trips::State::new(vehicles).with_prices(energy_prices_provider()))
}

/// Hazards state: SQLite when `SQLITE_DIR`/`HAZARDS_SQLITE_PATH` is set, in memory otherwise.
fn hazards_state() -> Result<pekwaab_hazards::State, Box<dyn std::error::Error>> {
    let hazards: Arc<dyn HazardRepository> = match sqlite_path("HAZARDS", "hazards.sqlite") {
        Some(path) => Arc::new(
            SqliteHazardRepository::open(&path)
                .map_err(|error| format!("cannot open {}: {error}", path.display()))?,
        ),
        None => Arc::new(InMemoryHazardRepository::new()),
    };
    Ok(pekwaab_hazards::State::new(hazards, Arc::new(SystemClock)))
}

/// Flags state: SQLite when `SQLITE_DIR`/`FLAGS_SQLITE_PATH` is set, in memory otherwise.
fn kv_state() -> Result<pekwaab_kv::State, Box<dyn std::error::Error>> {
    let store: Arc<dyn KvStore> = match sqlite_path("KV", "kv.sqlite") {
        Some(path) => Arc::new(
            SqliteKvStore::open(&path)
                .map_err(|error| format!("cannot open {}: {error}", path.display()))?,
        ),
        None => Arc::new(pekwaab_storage::InMemoryKvStore::new()),
    };
    Ok(pekwaab_kv::State::new(store, Arc::new(SystemClock)))
}

fn flags_state() -> Result<pekwaab_flags::State, Box<dyn std::error::Error>> {
    let admin_token = std::env::var("FLAGS_ADMIN_TOKEN")
        .ok()
        .filter(|token| !token.is_empty());
    let flags: Arc<dyn FeatureFlagRepository> = match sqlite_path("FLAGS", "flags.sqlite") {
        Some(path) => {
            let repo = SqliteFeatureFlagRepository::open(&path)
                .map_err(|error| format!("cannot open {}: {error}", path.display()))?;
            // A fresh database has no flags; seed the product defaults once.
            if repo.all().is_empty() {
                use pekwaab_domain::ports::FeatureFlagRepository as _;
                for flag in pekwaab_storage::default_feature_flags() {
                    repo.save(&flag)
                        .map_err(|error| format!("cannot seed {}: {error}", path.display()))?;
                }
            }
            Arc::new(repo)
        }
        None => Arc::new(pekwaab_storage::InMemoryFeatureFlagRepository::new()),
    };
    Ok(pekwaab_flags::State::new(flags, admin_token))
}

/// `SQLITE_DIR/<file>`, or the per-service override (`TRIPS_SQLITE_PATH`, …) when present.
fn sqlite_path(service: &str, file: &str) -> Option<PathBuf> {
    let override_path = env_path(&format!("{service}_SQLITE_PATH"));
    let directory = env_path("SQLITE_DIR");
    resolve_sqlite_path(directory.as_deref(), override_path.as_deref(), file)
}

/// Pure part of [`sqlite_path`]: an explicit file wins over the shared directory.
fn resolve_sqlite_path(
    directory: Option<&Path>,
    service_path: Option<&Path>,
    file: &str,
) -> Option<PathBuf> {
    service_path
        .map(Path::to_path_buf)
        .or_else(|| directory.map(|directory| directory.join(file)))
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn search_state() -> pekwaab_search::State {
    match std::env::var("NOMINATIM_URL") {
        Ok(url) if !url.trim().is_empty() => {
            let provider = pekwaab_places::NominatimSearch::new(url)
                .unwrap_or_else(|error| panic!("invalid NOMINATIM_URL: {error}"));
            pekwaab_search::State::new(Arc::new(provider))
        }
        _ => pekwaab_search::State::new(Arc::new(pekwaab_places::StaticPlaces::new())),
    }
}

fn amenities_provider() -> Arc<dyn AmenityProvider> {
    if let Ok(url) = std::env::var("POSTGIS_URL") {
        if !url.trim().is_empty() {
            match tokio::task::block_in_place(|| pekwaab_postgis::PostgisAmenities::new(&url)) {
                Ok(provider) => return Arc::new(provider),
                Err(error) => {
                    eprintln!("POSTGIS_URL is set but unavailable ({error}); using demo amenities")
                }
            }
        }
    }
    match std::env::var("OVERPASS_URL") {
        Ok(url) if !url.trim().is_empty() => match pekwaab_places::OverpassAmenities::new(url) {
            Ok(provider) => Arc::new(provider),
            Err(error) => {
                eprintln!("invalid OVERPASS_URL ({error}); using demo amenities");
                Arc::new(pekwaab_places::StaticAmenities::demo())
            }
        },
        _ => Arc::new(pekwaab_places::StaticAmenities::demo()),
    }
}

#[allow(dead_code)]
fn tolls_provider() -> Arc<dyn pekwaab_domain::ports::TollProvider> {
    if let Ok(url) = std::env::var("POSTGIS_URL") {
        if !url.trim().is_empty() {
            match tokio::task::block_in_place(|| {
                let provider = pekwaab_postgis::PostgisTolls::new(&url)?;
                provider.ensure_schema()?;
                Ok::<_, pekwaab_domain::DomainError>(provider)
            }) {
                Ok(provider) => return Arc::new(provider),
                Err(error) => eprintln!("POSTGIS_URL is set but tolls unavailable ({error})"),
            }
        }
    }
    Arc::new(pekwaab_domain::ports::NoTolls)
}

#[allow(dead_code)]
fn signals_provider() -> Arc<dyn pekwaab_domain::ports::TrafficSignalProvider> {
    if let Ok(url) = std::env::var("POSTGIS_URL") {
        if !url.trim().is_empty() {
            match tokio::task::block_in_place(|| pekwaab_postgis::PostgisTrafficSignals::new(&url))
            {
                Ok(provider) => {
                    let _ = provider.ensure_schema();
                    return Arc::new(provider);
                }
                Err(error) => eprintln!("POSTGIS_URL is set but signals unavailable ({error})"),
            }
        }
    }
    Arc::new(pekwaab_domain::ports::NoTrafficSignals)
}

fn energy_prices_provider() -> Arc<dyn pekwaab_domain::ports::EnergyPriceProvider> {
    if let Ok(url) = std::env::var("POSTGIS_URL") {
        if !url.trim().is_empty() {
            match tokio::task::block_in_place(|| {
                let provider = pekwaab_postgis::PostgisEnergyPrices::new(&url)?;
                provider.ensure_schema()?;
                Ok::<_, pekwaab_domain::DomainError>(provider)
            }) {
                Ok(provider) => return Arc::new(provider),
                Err(error) => {
                    eprintln!("POSTGIS_URL is set but energy prices unavailable ({error})")
                }
            }
        }
    }
    Arc::new(pekwaab_domain::ports::NoEnergyPrices)
}

fn fuel_provider() -> Arc<dyn pekwaab_domain::ports::FuelStationProvider> {
    if let Ok(url) = std::env::var("POSTGIS_URL") {
        if !url.trim().is_empty() {
            match tokio::task::block_in_place(|| pekwaab_postgis::PostgisFuelStations::new(&url)) {
                Ok(provider) => return Arc::new(provider),
                Err(error) => eprintln!("POSTGIS_URL is set but fuel unavailable ({error})"),
            }
        }
    }
    Arc::new(pekwaab_domain::ports::NoFuelStations)
}

fn charging_provider() -> Arc<dyn pekwaab_domain::ports::ChargingStationProvider> {
    if let Ok(url) = std::env::var("POSTGIS_URL") {
        if !url.trim().is_empty() {
            match tokio::task::block_in_place(|| {
                pekwaab_postgis::PostgisChargingStations::new(&url)
            }) {
                Ok(provider) => return Arc::new(provider),
                Err(error) => eprintln!("POSTGIS_URL is set but charging unavailable ({error})"),
            }
        }
    }
    Arc::new(StaticStations::new())
}

fn routing_state() -> pekwaab_routing::State {
    match std::env::var("OSRM_URL") {
        Ok(url) if !url.trim().is_empty() => {
            let provider = pekwaab_osrm::OsrmRouting::new(url)
                .unwrap_or_else(|error| panic!("invalid OSRM_URL: {error}"));
            pekwaab_routing::State::new(Arc::new(provider), amenities_provider())
                .with_tolls(tolls_provider())
        }
        _ => pekwaab_routing::State::new(
            Arc::new(pekwaab_osrm::StraightLineRouting::default()),
            amenities_provider(),
        )
        .with_tolls(tolls_provider()),
    }
}

fn traffic_state() -> pekwaab_traffic::State {
    pekwaab_traffic::State::new(Arc::new(StaticTraffic::default()), Arc::new(SystemClock))
}

fn gateway_state() -> Result<pekwaab_gateway::State, reqwest::Error> {
    pekwaab_gateway::State::new(
        env_url("TRIPS_URL", "http://127.0.0.1:8081"),
        env_url("CHARGING_URL", "http://127.0.0.1:8082"),
        env_url("HAZARDS_URL", "http://127.0.0.1:8083"),
        env_url("TRAFFIC_URL", "http://127.0.0.1:8084"),
        env_url("ROUTING_URL", "http://127.0.0.1:8085"),
        env_url("SEARCH_URL", "http://127.0.0.1:8086"),
        env_url("FLAGS_URL", "http://127.0.0.1:8087"),
        env_url("KV_URL", "http://127.0.0.1:8088"),
        env_flag("GATEWAY_HEALTH_AGGREGATE", false),
    )
}

async fn bind_server(name: &'static str, port: u16, router: Router) -> io::Result<Server> {
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("cannot bind {name} on port {port}: {error}"),
            )
        })?;
    Ok(Server {
        name,
        listener,
        router,
    })
}

async fn run_servers(servers: Vec<Server>) -> io::Result<()> {
    let mut tasks = tokio::task::JoinSet::new();
    for server in servers {
        let address = server.listener.local_addr()?;
        tracing::info!(service = server.name, %address, "pekwaab listening");
        tasks.spawn(async move {
            axum::serve(server.listener, server.router)
                .await
                .map_err(|error| (server.name, error))
        });
    }

    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("shutdown requested");
            tasks.shutdown().await;
            Ok(())
        }
        result = tasks.join_next() => {
            match result {
                Some(Ok(Ok(()))) => Err(io::Error::other("a service stopped unexpectedly")),
                Some(Ok(Err((name, error)))) => {
                    Err(io::Error::other(format!("{name} failed: {error}")))
                }
                Some(Err(error)) => Err(io::Error::other(format!("server task failed: {error}"))),
                None => Ok(()),
            }
        }
    }
}

fn env_port(name: &str, default: u16) -> u16 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

/// Port for the role selected by `PEKWAAB_ROLE`; `PORT` is the legacy single-role override.
fn selected_port(name: &str, default: u16) -> u16 {
    std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or_else(|| env_port(name, default))
}

fn env_url(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn env_flag(name: &str, default: bool) -> bool {
    match std::env::var(name) {
        Ok(value) => matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        ),
        Err(_) => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_names_are_case_insensitive_and_trimmed() {
        assert_eq!(Role::parse("all"), Some(Role::All));
        assert_eq!(Role::parse(""), Some(Role::All));
        assert_eq!(Role::parse(" Gateway "), Some(Role::Gateway));
        assert_eq!(Role::parse("TRIPS"), Some(Role::Trips));
        assert_eq!(Role::parse("charging"), Some(Role::Charging));
        assert_eq!(Role::parse("hazards"), Some(Role::Hazards));
        assert_eq!(Role::parse("traffic"), Some(Role::Traffic));
        assert_eq!(Role::parse("everything"), None);
    }

    #[test]
    fn sqlite_paths_prefer_the_service_override_and_need_a_directory() {
        let directory = Path::new("/data");
        assert_eq!(
            resolve_sqlite_path(Some(directory), None, "trips.sqlite"),
            Some(PathBuf::from("/data/trips.sqlite"))
        );
        assert_eq!(
            resolve_sqlite_path(
                Some(directory),
                Some(Path::new("/tmp/custom-trips.sqlite")),
                "trips.sqlite"
            ),
            Some(PathBuf::from("/tmp/custom-trips.sqlite"))
        );
        assert_eq!(resolve_sqlite_path(None, None, "trips.sqlite"), None);
    }
}
