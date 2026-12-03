# Pekwaab backend architecture

Status: **draft for owner approval** — 2026-12-03.
Owner decisions: D4 (Rust services, no Bun API, no WASM backend), D5 (spec + fixtures), D7 (MapLibre GL
on clients), D8 (self-hosted PostGIS POIs), D9 (requirements prototype + Playwright).
Depends on: [SYSTEM.md](SYSTEM.md). Data shapes: [DATA.md](DATA.md). Contract: [CROSS_PLATFORM.md](CROSS_PLATFORM.md).

The backend is a Rust workspace. It owns the server-side domain: pricing, stations, routing
validation, hazards and their synchronization, flags and the personal key-value store. It does not own
user interface, display units or client navigation state.

## 1. Workspace layout

```text
backend/
├─ Cargo.toml                    [workspace] resolver = "2"
├─ rust-toolchain.toml           stable, pinned
└─ crates/
   ├─ domain/                    pekwaab-domain        (pure; no I/O, no framework)
   │  ├─ Cargo.toml
   │  ├─ src/
   │  │  ├─ lib.rs
   │  │  ├─ entities/            vehicle, station, route, hazard, traffic, place, forecast, flag
   │  │  ├─ value_objects/       money, unit_price, units, geo, time, ids, energy
   │  │  ├─ use_cases/           one file per operation (see §2.2)
   │  │  ├─ ports/               trait definitions + fakes + contract-test helpers
   │  │  ├─ policies/            pure decision functions used by more than one use case
   │  │  └─ errors.rs
   │  └─ tests/
   │     ├─ support/             fixture JSON <-> domain value translation (serde_json, dev-dependency)
   │     └─ spec_fixtures.rs     runs spec/fixtures/shared + spec/fixtures/server
   ├─ adapters/                  pekwaab-adapters     (all I/O lives here)
   │  └─ src/                    postgis, sqlite, osm_import, ocm, osrm, nominatim,
   │                             overpass, tiles, clock, ids, elevation, trips_client
   ├─ services/                  pekwaab-services     (HTTP; no rules, no I/O driver)
   │  └─ src/                    gateway, trips, charging, hazards, traffic, routing,
   │                             search, flags, kv, http, state, error
   └─ app/                       pekwaab-app          (binary: config + wiring)
      └─ src/                    main.rs, config.rs, wiring.rs, role.rs
```

One crate for adapters and one for services, each with a module per external system or service. A
module is promoted to its own crate only when it must be versioned or deployed independently, or when
compile time becomes a measured problem. Splitting later is mechanical because no rule lives in either
crate (see A2 in [SYSTEM.md](SYSTEM.md) §13).

## 2. The domain crate

### 2.1 What is in it

| Module | Contents | Rules allowed here |
|---|---|---|
| `entities/` | structs with invariants: `Vehicle`, `Station`, `Route`, `RouteSession`, `Hazard`, `TrafficIncident`, `Place`, `TripForecast`, `FeatureFlag` | construction/validation invariants, lifecycle (TTL, expiry), equality for dedupe |
| `value_objects/` | `GeoPoint`, `BoundingBox`, `Corridor`, `Money`, `UnitPrice`, `Distance`, `Duration`, `Speed`, `EnergyQuantity`, `ConsumptionRate`, `Altitude`, `EnergySource`, `ConnectorKind`, `HazardKind`, `Locale` | unit conversion inside canonical space, rounding policy, range checks |
| `use_cases/` | one struct per operation, holding `Arc<dyn Port>` | orchestration, precondition checks, ordering, price precedence |
| `ports/` | traits + doc comments + fakes + contract helpers | none (they describe capabilities) |
| `policies/` | pure functions reused by use cases (e.g. `hazard_ttl_ms`, `is_duplicate`, `corridor_bbox`, `alert_cone`) | the rule itself, in one place |
| `errors.rs` | `DomainError`, `ValidationError` | error taxonomy |

The crate has exactly one normal dependency: `thiserror`. No `serde`, no `tokio`, no `axum`, no
`sqlx`, no `reqwest`, no `chrono` (time is `i64` milliseconds UTC), no `rand`.

Serialization lives in the layers that have a wire format: `services/src/http/dto.rs` maps domain
values to JSON for the API, and `tests/support/` maps fixture JSON to domain inputs. The library never
depends on `serde`; only tests do, as a dev-dependency. That keeps the JSON shape a delivery detail, and
it makes each adapter prove it can translate rather than share a struct.

### 2.2 Use cases

Naming: `VerbNoun`, one operation per use case, one file, one public struct, one public `execute`.

```rust
/// Computes the trip forecast: distance, duration, energy per source and approximate cost.
///
/// Inputs are canonical SI (meters, seconds, m/s, kWh, liters, kg) plus ISO-4217 currency codes.
/// Output always contains one energy row per source in the vehicle profile. A source whose price
/// cannot be resolved has `price_source = Unknown` and a `None` cost; it is never zero.
pub struct PlanTripForecast {
    vehicle: Arc<dyn VehicleRepository>,
    elevation: Arc<dyn ElevationProvider>,
    stations: Arc<dyn StationCatalog>,
    region_prices: Arc<dyn RegionPriceCatalog>,
    regions: Arc<dyn RegionResolver>,
    clock: Arc<dyn Clock>,
}

impl PlanTripForecast {
    pub fn execute(&self, request: ForecastRequest) -> Result<TripForecast, DomainError> { /* ... */ }
}
```

Server use cases:

| Use case | Operation | Owns |
|---|---|---|
| `PlanTripForecast` | assemble distance, duration, energy rows, cost, unknown set | forecast contract |
| `EstimateEnergy` | per leg, per source, including altitude gain/loss | road-load and grade physics (shared rule) |
| `ResolveEnergyPrice` | station/charger on the route → regional average → unknown | price precedence |
| `ConvertToReferenceCurrency` | cost in reference currency with a manual rate | conversion and unknown handling |
| `PlanChargingStops` | greedy farthest-reachable charging plan | stop planning |
| `FindUpcomingStops` | max 4 ordered by distance, planned stop always kept | next-stop selection |
| `ReorderStops` | ordered stop list operations | ordering invariants (shared rule) |
| `PlanRoute` | validate and normalize a route request | waypoint validation, geometry hygiene |
| `SelectAlternative` | choose a candidate route for the active leg | session state |
| `RecalculateRoute` | target selection (next stop / main) and cadence | recalculation policy |
| `ReportHazard` | idempotency, dedupe, TTL, confidence | hazard creation |
| `VoteHazard` | confirm/deny and confidence update | voting |
| `EvaluateHazardAlerts` | 800 m look-ahead, 60° cone, max 5, nearest first | alert rule (shared rule) |
| `SyncOfflineReports` | oldest-first upload, attempts, cap | queue rule (shared rule) |
| `PlanOfflineCoverage` | route bbox + 3 km corridor | coverage rule (shared rule) |
| `ApplyTelemetrySample` | apply speed/SoC/RPM/voltage to the profile | telemetry limits |
| `ValidateVehicleProfile` | sources, capacities, consumption, connectors | profile invariants (shared rule) |
| `SearchPlaces` | query bounds (`q` 2-120, `limit` 1-20) | search contract |
| `EvaluateFeatureFlag` | disabled → allowlist → rollout, deterministic hash | flag assignment |
| `KvQuota` | 64 KiB/value, 1,000 keys, 1 MiB/owner | quota policy |

A use case:

- takes owned request data and returns owned response data (no references to framework types);
- returns `Result<Out, DomainError>` and never panics on expected failure;
- is generic over nothing: ports are `Arc<dyn Port>` so an HTTP service state stays concrete;
- calls ports only; it never constructs an adapter, opens a connection or reads the environment.

### 2.3 Ports

Ports are declared by the domain and implemented by adapters. Every port has a doc comment that states
units, nullability, ordering and failure semantics.

| Port | Methods (units) | Real adapter | Fake behavior | Consumed by |
|---|---|---|---|---|
| `Clock` | `now_ms() -> i64` | system clock (UTC) | manual `advance(ms)` | many use cases |
| `IdGenerator` | `new_id() -> Uuid` | v4/v7 from OS | deterministic sequence | `ReportHazard` |
| `VehicleRepository` | `load() -> Option<Vehicle>`, `save(&Vehicle)` | SQLite, HTTP-to-trips | in-memory slot | forecast, charging, telemetry |
| `HazardRepository` | `list_bbox(BBox)`, `get(Id)`, `find_by_idempotency(Key)`, `save(Hazard)` | SQLite | in-memory `BTreeMap` | hazards, alerts |
| `StationCatalog` | `charging_in_bbox(BBox)`, `fuel_in_bbox(BBox)`, `prices_along(&Route)` | PostGIS | fixed catalogue | charging, forecast |
| `PoiCatalog` | `pois_in_bbox(BBox, zoom, layer_ids) -> Vec<Poi>`, `layer_catalog() -> Vec<PoiLayer>` | PostGIS (self-hosted, D8) | fixed fixture set per layer | POI service, map layers |
| `RegionPriceCatalog` | `average_price(region, source, currency) -> Option<UnitPrice>` | PostGIS | fixed table | forecast |
| `RegionResolver` | `region_for(GeoPoint) -> Option<Region>` | PostGIS | one region | forecast |
| `ElevationProvider` | `elevations(&[GeoPoint]) -> Vec<Option<Altitude>>` | PostGIS/DEM tile | flat terrain | `EstimateEnergy` |
| `RoutingProvider` | `route(RouteRequest) -> Route`, `alternatives(RouteRequest) -> Vec<Route>` | OSRM | straight line at a fixed speed, flagged `demo` | routing, upcoming stops |
| `PlaceSearchProvider` | `search(q, bbox, limit) -> Vec<Place>` | Nominatim/self-hosted index | static list | search |
| `TrafficProvider` | `incidents_in_bbox(BBox) -> Vec<TrafficIncident>` | PostGIS/provider | static list | traffic |
| `FeatureFlagRepository` | `list()`, `get(key)`, `save(flag)` | SQLite | seeded flags | flags |
| `KvStore` | `get`, `put`, `list`, `delete`, `usage(owner)` | SQLite | in-memory maps | kv |

Rules for ports:

- A port method never returns a display string, a locale-formatted number or a unit-converted value.
  Canonical SI and ISO currency only.
- A port that can be legitimately absent returns `Option`, not an error. An error means the capability
  failed, not that the data does not exist.
- Failure is typed: `DomainError::Unavailable { capability, cause }`. Adapters translate transport
  errors into that variant; they never leak `reqwest::Error` or `sqlx::Error` upward.

### 2.4 Fakes and contract tests

Fakes live in `domain/src/ports/fake.rs` behind the `fakes` feature. They are deterministic: no wall
clock, no random, no I/O, no sleeps, no filesystem.

Contract tests live in `domain/src/ports/contract.rs` behind the `contract-tests` feature as
generic functions:

```rust
pub fn vehicle_repository_contract<R: VehicleRepository>(factory: impl Fn() -> R) { /* ... */ }
```

The domain runs them against the fake; `adapters` runs the identical function against the real
implementation. One definition, two invocations — that is what prevents "the fake passes and the
database does not".

```rust
#[test]
fn sqlite_vehicle_repository_satisfies_the_contract() {
    vehicle_repository_contract(|| SqliteVehicleRepository::new_in_memory());
}
```

## 3. Service boundaries

Every service is a module in `pekwaab-services` exposing `pub fn router(state: XState) -> axum::Router`
and a `XState` built by the composition root. A module may hold HTTP extractors and DTOs; it may not
hold a rule, a SQL statement or a provider URL.

| Service | Port | Owns (use cases) | Owns (data) | Public paths | Talks to |
|---|---:|---|---|---|---|
| `gateway` | 8080 | none | none | `/health`, proxies, CORS | every internal service by URL |
| `trips` | 8081 | vehicle CRUD, telemetry, forecast assembly | `VehicleRepository`, `TripForecast` cache | `/v1/vehicle`, `/v1/trips/estimate`, `/v1/trips/forecast`, `/v1/obd2/telemetry` | region/elevation/station ports |
| `charging` | 8082 | station listing, charging plan | `StationCatalog` | `/v1/charging/stations`, `/v1/charging/plan` | trips over HTTP for the vehicle |
| `hazards` | 8083 | report, vote, bbox list, alerts | `HazardRepository` | `/v1/hazards`, `/v1/hazards/{id}/votes`, `/v1/alerts` | clock |
| `traffic` | 8084 | bbox incidents | `TrafficProvider` | `/v1/traffic` | clock |
| `routing` | 8085 | route, alternatives, upcoming stops, insert stop | none (stateless) | `/v1/route`, `/v1/route/upcoming`, `/v1/route/insert-stop` | routing, station ports |
| `search` | 8086 | place search | none | `/v1/search` | search provider |
| `flags` | 8087 | evaluate flag, admin CRUD | `FeatureFlagRepository` | `/v1/flags`, `/v1/admin/flags` | admin token |
| `kv` | 8088 | personal key-value with quotas | `KvStore` | `/v1/kv/*` | clock |
| `swarm` | 8089 | signaling relay only (planned) | none | `/swarm/ws` | — |

### 3.1 Why these boundaries

Each boundary follows a change axis, not a noun: pricing changes with the station catalog, hazard
lifecycle changes with community rules, flags change with rollout policy. A boundary that would only
add a network hop without a change axis stays a module inside its owner (`http::dto`, `state`,
`error`).

`charging` never reads the vehicle store. It asks `trips` over HTTP through the `VehicleRepository`
port implemented by `adapters::trips_client`. Using a port here keeps the service boundary honest and
keeps the failure mapping in one place:

| `trips` answer | `HttpVehicleRepository` returns | Charging responds |
|---|---|---|
| `200` valid profile | `Ok(Some(vehicle))` | plan |
| `404` | `Ok(None)` | `404 vehicle not configured` |
| invalid JSON or non-404 error | `Err(Unavailable { capability: Vehicle, .. })` | `502 upstream failure` |

### 3.2 Gateway behavior

- Preserves method, path, query, end-to-end headers, body and status; drops hop-by-hop headers and
  recomputes `Host`/`Content-Length`.
- Relays a downstream 4xx/5xx with its JSON body unchanged. A transport error or unreadable body
  becomes `502 {"error":"upstream failure: …","code":"upstream_failure"}`.
- Unknown path returns `404 {"error":"not found","code":"not_found"}`.
- CORS is handled only at the gateway, so internal responses never carry duplicate CORS headers.
- `Idempotency-Key` passes through untouched; that is what makes offline replay safe.
- With health aggregation enabled, `/health` adds a `services` map but keeps the `{"status","version"}`
  contract shape.

## 4. Composition root

`pekwaab-app` is the only place that names concrete adapters.

```text
main.rs
  ├─ init tracing (service name, version, JSON or pretty by env)
  ├─ Config::from_env()                    fail fast on a malformed value
  ├─ wiring::build(&config) -> Wiring      choose adapter per port, per service
  ├─ role::servers(&wiring) -> Vec<Server> role -> routers + listeners
  └─ run concurrently, graceful shutdown on SIGTERM/SIGINT
```

| Env | Meaning | Absent |
|---|---|---|
| `PEKWAAB_ROLE` | `gateway`, `trips`, `charging`, `hazards`, `traffic`, `routing`, `search`, `flags`, `kv`, `all` | `all` |
| `PORT` / `*_PORT` | listener override for one role | defaults 8080-8089 |
| `DATABASE_URL` | PostGIS for station/region/elevation adapters | stations/search disabled with a typed unavailability |
| `SQLITE_DIR` | directory for stateful service stores | in-memory repositories (state cleared on restart) |
| `*_SQLITE_PATH` | one file override | `SQLITE_DIR/<service>.sqlite` |
| `TRIPS_URL`, `CHARGING_URL`, … | internal service URLs for the gateway and cross-service calls | that prefix returns `503 not configured` |
| `OSRM_URL` | OSRM base | demo straight-line provider, flagged `demo` |
| `NOMINATIM_URL` | place search base | demo place list |
| `OVERPASS_URL` | amenity lookup | demo amenity list |
| `FLAGS_ADMIN_TOKEN` | enables admin routes | admin routes return 404 |
| `RUST_LOG` | filter | `info` |

Startup fails fast with a message naming the path or variable when a store cannot be opened. It never
falls back to memory after a failed configuration, because that would silently lose state.

Shutdown: stop accepting, drain in-flight requests, flush the SQLite WAL, exit non-zero if a listener
fails to bind.

## 5. Error model

```rust
#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    #[error("{entity} not found: {id}")]
    NotFound { entity: EntityKind, id: String },

    #[error("invalid {field}: {reason}")]
    Validation { field: &'static str, reason: ValidationReason },

    #[error("{entity} conflicts: {reason}")]
    Conflict { entity: EntityKind, reason: ConflictReason },

    #[error("{capability} unavailable: {cause}")]
    Unavailable { capability: Capability, cause: String },
}
```

Rules:

- Absence of data is a **state**, not an error: unknown price → `PriceSource::Unknown`; missing flag →
  default; no vehicle → `Ok(None)` from the repository, mapped to `404` at the edge. Errors are for
  invalid input, missing entities, conflicts and failed capabilities.
- No `unwrap`/`expect` in library code. Adapters may only unwrap a value they constructed and
  documented as infallible.
- `Display` messages are English, stable and diagnostic. They are not user-facing copy; clients branch
  on `code` and localize their own message.

Mapping at the boundary (`services/src/error.rs`):

| Domain error | HTTP | Body |
|---|---:|---|
| `Validation` | 400 | `{"error":"invalid field: reason","code":"validation_failed"}` |
| `NotFound` | 404 | `{"error":"hazard not found: …","code":"not_found"}` |
| `Conflict` | 409 | `{"error":"…","code":"conflict"}` |
| `Unavailable` | 502 | `{"error":"osrm unavailable: …","code":"upstream_failure"}` |
| any panic or unhandled | 500 | `{"error":"internal error","code":"internal"}` |

The `{"error":"message"}` envelope is the existing public contract; `code` is additive and optional for
clients. A provider's raw payload, SQL text, file path or stack trace never reaches the client; it goes
to the log with the request id.

## 6. Testing with fakes

The backend test pyramid has four levels. Nothing below the last level needs a database, a network, a
real clock or a container.

| Level | Where | Uses | Proves |
|---|---|---|---|
| use-case unit | `domain/src/use_cases/*.rs`, `#[cfg(test)] mod tests` | fakes only | the rule, including edge and error cases |
| port contract | `domain/src/ports/contract.rs`, invoked from `adapters/tests/*` | fake and real adapter | the adapter means what the port says |
| service | `services/src/<svc>.rs`, `tower::ServiceExt::oneshot` | domain fakes, no listener | HTTP mapping, status codes, DTO translation |
| shared fixtures | `domain/tests/spec_fixtures.rs` | JSON from `spec/fixtures/{shared,server}` | agreement with the other runtimes |
| acceptance | compose + S1 | real images | the whole thing, only for S1 |

### 6.1 Use-case test recipe

1. Build the use case with fakes.
2. Arrange the fake state explicitly (no defaults that hide the case).
3. Call `execute`.
4. Assert the returned value **and** the fake's recorded calls (order and arguments), because ordering
   is part of the contract (oldest-first upload, station before region price).
5. Add one test per failure mode from the port's documented failure surface.

### 6.2 What a unit test may not do

- read the wall clock (`Clock` fake only);
- sleep or depend on timing;
- open a socket, a database file or the environment;
- use randomness without a seeded generator;
- assert on `HashMap` iteration order;
- widen a tolerance to make a float comparison pass.

`cargo test --workspace` must pass offline and in parallel. The acceptance scenario is the only test
that touches containers, and it runs through `bun run acceptance` (see `docs/REQUIREMENTS.md` R46).

### 6.3 Fixture participation

The Rust domain is one of four implementations behind `spec/`. It runs:

- **shared** fixtures (hazard alerts, offline queue, coverage, energy physics, vehicle validation,
  stop ordering) because clients implement the same rules;
- **server** fixtures (forecast assembly, price precedence, currency conversion, flag assignment,
  hazard dedupe/TTL) as the authority.

A shared rule changed in Rust without changing its fixture is a drift bug, even if every Rust test
passes ([CROSS_PLATFORM.md](CROSS_PLATFORM.md) §5).

## 7. Which rules are server-owned

| Rule | Use case | Fixture scope | Clients |
|---|---|---|---|
| Energy physics with altitude | `EstimateEnergy` | shared | implement it; must match fixtures |
| Forecast assembly (rows, unknown set) | `PlanTripForecast` | server | never recompute; show the last server forecast with its timestamp when offline |
| Price precedence station → region → unknown | `ResolveEnergyPrice` | server | never recompute; cached values only |
| Reference-currency conversion | `ConvertToReferenceCurrency` | shared | implement it, so changing the reference currency works offline; unknown stays unknown |
| Hazard TTL, dedupe, confidence | `ReportHazard`, `VoteHazard` | server | send and display; never dedupe locally |
| Idempotency replay | `ReportHazard` | server | generate the key at capture time |
| Hazard alert evaluation | `EvaluateHazardAlerts` | shared | implement it offline |
| Offline queue ordering and cap | `SyncOfflineReports` | shared | implement it |
| Offline coverage corridor | `PlanOfflineCoverage` | shared | implement it |
| Stop ordering | `ReorderStops` | shared | client owns the session and the order |
| Next-stop candidates | `FindUpcomingStops` | server | consume the list; the planned stop is always kept |
| Recalculation cadence | `RecalculateRoute` | shared | implement the timers, not the networking policy |
| Vehicle profile invariants | `ValidateVehicleProfile` | shared | implement it before sending |
| Flag assignment hash | `EvaluateFeatureFlag` | server | consume the answer |
| KV quotas | `KvQuota` | server | show the error |

The dividing line: a rule that needs a catalog, the community state or another user's data is
server-owned. A rule that must work with no connectivity is shared and therefore fixture-bound in all
four runtimes.

`shared` means the server implements it too, and its Rust implementation is one of the four that must
pass the fixtures. `server` means the clients must **not** implement it: they call the API and cache the
answer with a timestamp.

## 8. Persistence rules for adapters

- An adapter may translate, validate shape and index. It may **not** decide. If a decision is needed
  (is this a duplicate hazard?), the adapter reads the candidate and calls the domain predicate
  (`Hazard::is_duplicate`).
- Rows store the domain entity as a JSON payload plus the columns needed for lookup (`lat`, `lon`,
  `kind`, `idempotency_key`, `expires_at_ms`, primary key). The query narrows; the domain decides.
- Schema is created with `CREATE TABLE IF NOT EXISTS` (and `PostGIS`-side `CREATE TABLE` for imports).
  There is no migration runner, no schema version table and no backfill. A schema change recreates the
  alpha data ([DATA.md](DATA.md) §9).
- SQLite uses WAL and a busy timeout. One process owns one file; replicas stay at one.
- Every write is idempotent by primary key (`INSERT … ON CONFLICT DO UPDATE`), so a retried request
  cannot duplicate a row.

## 9. Observability

| Signal | Shape | Rule |
|---|---|---|
| Logs | JSON lines: `ts`, `level`, `service`, `version`, `request_id`, `event`, fields | no coordinates at info, no tokens, no user text, no provider payloads |
| Traces | one span per request, child spans per port call, provider name as attribute | provider latency is separable from domain work |
| Metrics | `http_requests_total{route,status}`, `port_calls_total{port,outcome}`, `port_duration_seconds{port}`, `forecast_unknown_total{source}` | the unknown-cost counter is a product signal, not only an ops one |
| Health | `GET /health` → `{"status","version"}`; optional `services` map at the gateway | readiness means "port bound and stores opened" |
| Acceptance | `artifacts/S1/*` | S1 evidence before any deploy |

## 10. Review checklist for backend changes

- [ ] The rule lives in `domain`, in a use case or a policy, not in a handler, DTO, SQL or adapter.
- [ ] Every new capability has a port with doc comments, a fake, and a contract-test function.
- [ ] The real adapter calls the same contract-test function.
- [ ] Use-case tests cover the happy path and every documented failure mode, with fakes only.
- [ ] No `unwrap`, no `panic!`, no `println!` outside tests.
- [ ] No new dependency in `domain/Cargo.toml` except `thiserror` (and dev-dependencies for tests).
- [ ] Missing data is a state, not an error, and never becomes zero.
- [ ] Canonical units leave the domain; display units are a client concern.
- [ ] A shared rule has its fixture updated; a server rule has a server-scope fixture.
- [ ] Error mapping keeps `{"error":…}` and adds `code` only additively.
- [ ] No migration, no backfill, no compatibility branch.
- [ ] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
      `cargo test --workspace` pass.
