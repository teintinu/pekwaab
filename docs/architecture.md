# Architecture

## Dependency rule

```
app ──▶ services ──▶ domain ◀── adapters
          │            ▲
          └── http     └── ports (traits declared by the domain)
```

`pekwaab-domain` depends on no workspace crate. Adapters and services depend on it. Apps depend on all.
Any arrow pointing out of the domain is a bug.

`pekwaab-http` (under `crates/services/http`) is shared transport plumbing: the public health payload,
the `bbox` parser and the `{"error":"message"}` envelope. It depends on the domain only to serialize
`DomainError`; it contains no routes, state or business rules.

## Multi-service backend

Version 0.0.1 runs seven internal services plus the public gateway. Only the gateway is exposed;
each bounded context is an internal HTTP service with its own `State` and its own adapters
(in-memory by default, SQLite for the stateful ones when configured).

```
                    ┌──────────────────────────────────────────┐
 clients ─:8080────▶│ gateway   CORS · /health · /v1/obd2/...  │
                    └──┬───────────┬───────────┬───────────┬───┘
        /v1/vehicle,   │           │           │           │
        /v1/trips      ▼           ▼           ▼           ▼
                  trips :8081  charging   hazards     traffic
                                  :8082      :8083       :8084
                                   │
                                   │ GET /v1/vehicle (reqwest)
                                   └──────────▶ trips :8081
```

| Crate | Port | Routes | Owns | Key env |
|---|---|---|---|---|
| `crates/services/gateway` | 8080 | `/health`, `/v1/obd2/status`, proxies | CORS, public edge | `GATEWAY_PORT`, `PORT`, `TRIPS_URL`, `CHARGING_URL`, `HAZARDS_URL`, `TRAFFIC_URL`, `ROUTING_URL`, `SEARCH_URL`, `FLAGS_URL`, `GATEWAY_HEALTH_AGGREGATE` |
| `crates/services/trips` | 8081 | `GET/PUT /v1/vehicle`, `POST /v1/trips/estimate` | `VehicleRepository` | `TRIPS_PORT` |
| `crates/services/charging` | 8082 | `GET /v1/charging/stations`, `POST /v1/charging/plan` | `ChargingStationProvider` | `CHARGING_PORT`, `TRIPS_URL` |
| `crates/services/hazards` | 8083 | `GET/POST /v1/hazards`, `POST /v1/hazards/{id}/votes` | `HazardRepository`, `Clock` | `HAZARDS_PORT` |
| `crates/services/traffic` | 8084 | `GET /v1/traffic` | `TrafficProvider`, `Clock` | `TRAFFIC_PORT` |
| `crates/services/routing` | 8085 | `POST /v1/route` | `RoutingProvider` | `ROUTING_PORT`, `OSRM_URL` |
| `crates/services/search` | 8086 | `GET /v1/search` | `PlaceSearchProvider` | `SEARCH_PORT`, `NOMINATIM_URL` |
| `crates/services/kv` | 8088 | `/v1/kv/*` | `KvStore`, `Clock` | `KV_PORT`, `KV_SQLITE_PATH` |
| `crates/services/swarm` | 8089 | `/swarm/ws` | adaptive cell policy | `SWARM_PORT` |
| `crates/services/flags` | 8087 | `GET /v1/flags`, `GET/PUT /v1/admin/flags` | `FeatureFlagRepository` | `FLAGS_PORT`, `FLAGS_ADMIN_TOKEN` |

Each service crate exposes `router(state) -> axum::Router` and its own `State` struct. The binary in
`crates/app` is the only place that wires concrete adapters.

### Gateway proxying

| Public path | Upstream |
|---|---|
| `/v1/vehicle`, `/v1/trips/*` | `TRIPS_URL` |
| `/v1/charging/*` | `CHARGING_URL` |
| `/v1/hazards`, `/v1/hazards/*` | `HAZARDS_URL` |
| `/v1/traffic` | `TRAFFIC_URL` |
| `/v1/route` | `ROUTING_URL` |
| `/v1/search` | `SEARCH_URL` |
| `/v1/kv` | `KV_URL` |
| `/v1/obd2/status` | answered locally (no adapter state in v0.0.1) |

The proxy preserves the method, path, query string, end-to-end headers, body and response status. That
includes `Idempotency-Key` on `POST /v1/hazards`: offline replays still return the original hazard and
do not add a confirmation. Hop-by-hop headers and `Host`/`Content-Length` are dropped and recomputed.

- A downstream error status (400, 404, 409, 201, …) is relayed unchanged with its JSON body.
- A transport error, timeout or unreadable downstream body becomes
  `502 {"error":"upstream failure: …"}`.
- Unknown paths return `404 {"error":"not found"}`.
- CORS is permissive at the gateway only, so internal responses never duplicate CORS headers.

### Charging → trips lookup

Charging never reads the vehicle repository. For `POST /v1/charging/plan` it calls
`GET {TRIPS_URL}/v1/vehicle`:

| Trips answer | Charging answer |
|---|---|
| `200` valid profile | runs `PlanCharging` and returns the plan |
| `404` | `404 {"error":"vehicle not configured"}` (the same body as before the split) |
| other status, transport error, invalid JSON | `502 {"error":"upstream failure: …"}` |

`GET /v1/charging/stations` does not touch trips.

### Health

Every service has `GET /health` returning `{"status":"ok","version":"0.0.1"}`. The gateway keeps that
payload exactly by default. With `GATEWAY_HEALTH_AGGREGATE=true` it also reports each downstream in a
`services` map (`"ok"` or `"unavailable"`); `status` and `version` stay in the contract shape so
existing clients are unaffected.

### Process roles

`crates/app` is one binary with a role switch:

| `PEKWAAB_ROLE` | What runs |
|---|---|
| `all` (default) | every service plus the gateway in one process on 8080–8088 |
| `gateway` | only the public edge on 8080 |
| `trips` | trips on 8081 |
| `charging` | charging on 8082 (still calls `TRIPS_URL`) |
| `hazards` | hazards on 8083 |
| `traffic` | traffic on 8084 |
| `routing` | routing on 8085 |
| `search` | search on 8086 |
| `kv` | personal key-value store on 8088 |

`PORT` remains the legacy override for the single selected role (for `all` it overrides the gateway).
In `all` mode each service keeps its own `State`; charging still fetches the profile over HTTP, so the
service boundary is exercised in development too.

`compose.yaml` runs the same image once per role:

```bash
docker compose up --build
# gateway :8080, trips :8081, charging :8082, hazards :8083, traffic :8084
```

There the URLs use Docker DNS (`http://trips:8081`, …), and `GATEWAY_HEALTH_AGGREGATE=true` makes
`curl :8080/health` report all four dependencies.

### State and persistence

The composition root (`crates/app`) chooses a storage adapter per stateful service. With no
persistence variable set it keeps the in-memory repositories from `pekwaab-storage`: that is the
default for `cargo test`, `make demo` and local runs, and a restart clears the state. In the `all`
role every service still gets its own store, mirroring the split.

Setting `SQLITE_DIR` switches the trips, hazards and flags services to `pekwaab-sqlite`:

| Port | In-memory adapter | SQLite adapter | File | Table |
|---|---|---|---|---|
| `VehicleRepository` | `InMemoryVehicleRepository` | `SqliteVehicleRepository` | `trips.sqlite` | `vehicle` (one row, `id = 1`) |
| `HazardRepository` | `InMemoryHazardRepository` | `SqliteHazardRepository` | `hazards.sqlite` | `hazards` |
| `FeatureFlagRepository` | `InMemoryFeatureFlagRepository` | `SqliteFeatureFlagRepository` | `flags.sqlite` | `feature_flags` |

`TRIPS_SQLITE_PATH`, `HAZARDS_SQLITE_PATH` and `FLAGS_SQLITE_PATH` override one file; otherwise the
file is `SQLITE_DIR/<service>.sqlite`. The directory and schema are created on start, so a fresh
`/data` PVC works without an init job.

Each row stores the domain entity as a JSON `payload`. Query columns are copied out of the payload:
`lat`, `lon`, `kind`, `idempotency_key` and `expires_at_ms` for hazards, and the primary key for
vehicles and flags. The bbox lookup is a SQL range query on `lat`/`lon`; the idempotency and duplicate
lookups use indexed columns and then call the domain predicate (`Hazard::is_duplicate`) for the final
decision. Saves are `INSERT … ON CONFLICT DO UPDATE`, so re-saving an id (a confirmation, a flag edit,
a new profile) replaces the row instead of duplicating it. `VehicleProfile::validate` and
`FeatureFlag::validate` are called before writing, exactly as the in-memory adapter does; no rule is
re-implemented in the adapter.

Every database is opened with `PRAGMA journal_mode=WAL` and a five-second busy timeout. WAL means a
committed transaction survives a hard kill: the next open replays the WAL, which was verified with a
process-kill/restart check. `rusqlite::Connection` is `Send` but not `Sync`, so each repository keeps
one connection behind a mutex.

Operational model for v0.0.1:

- **Single writer.** One process owns a file; do not run two replicas of a stateful service against
  the same database. The manifests keep `replicas: 1`.
- **ReadWriteOnce storage.** `trips-data`, `hazards-data` and `flags-data` are 1 GiB `local-path`
  PVCs mounted at `/data`; the deployments use the `Recreate` strategy so a new pod never starts
  before the old one releases the volume.
- **Node pinning.** k3s `local-path` keeps the volume on the node that first provisioned it. Losing
  that node loses the data until the volume is restored elsewhere; add node affinity if the
  scheduler must be constrained.
- **No backup job.** Back up the PVCs (or the three files plus their WAL) with the platform. Nothing
  in the application snapshots or exports them.
- **No migrations or auth.** The only schema operation is `CREATE TABLE IF NOT EXISTS`; there is no
  schema version, migration runner or authentication layer. `flags.sqlite` therefore starts empty,
  unlike the in-memory adapter's v0.0.1 defaults: create flags through `PUT /v1/admin/flags/{key}`.
- **Fail fast.** If the path cannot be opened (bad mount, directory used as a file), startup exits
  with `cannot open <path>: …` instead of silently falling back to memory.

### Contract

[`docs/API.md`](API.md) is the public HTTP contract and did not change: the gateway exposes the same
paths, JSON shapes, status codes and error envelope on `:8080`. The per-service ports are an internal
deployment detail; clients keep talking to the gateway.

## Where a rule lives

| Kind of rule | Where | Example |
|---|---|---|
| What a hazard is, how long it lives, when it is a duplicate | `entities/hazard.rs` | `HazardKind::ttl_ms`, `Hazard::is_duplicate` |
| How energy is computed | `use_cases/estimate_energy.rs` | road-load formula with grade |
| How stops are chosen | `use_cases/plan_charging.rs` | greedy farthest-reachable |
| How a hazard is reported/voted | `use_cases/report_hazard.rs`, `vote_hazard.rs` | dedupe + confidence |
| What persistence must offer | `ports/*.rs` | `HazardRepository` |
| How SQLite/OCM/HTTP do it | `adapters/*`, `services/*` | SQL, JSON, routes |
| How a path reaches its service | `services/gateway` | prefix proxy, CORS, health |
| How it looks | `web/`, `android/`, `ios/` | UI only |

## Change protocol

1. Change the entity/use case **and its tests** in `crates/domain`.
2. Present the diff as the specification change and wait for approval.
3. Then update adapters, services and clients.

This is enforced socially by `AGENTS.md`; v0.1 will add a CI check that fails when a PR touches
`crates/domain` without a matching `spec:` label.

## Offline flow

```
GPS ──▶ tracker (platform) ──▶ POST /v1/trips/estimate ──▶ domain::EstimateEnergy
                    │  offline / API error
                    └─▶ WASM domain::EstimateEnergy (same code, same result)

report ──▶ local queue (IndexedDB / Room / JSON) with Idempotency-Key
       ──▶ connectivity returns ──▶ POST /v1/hazards (Idempotency-Key)
              success → remove; failure → attempts++, retry ≤ 5
       ──▶ domain::SyncOfflineHazards defines order and limits
```

Map/POI preloading uses `domain::PlanOfflineCoverage` (route bbox + 3 km corridor) in the browser; the
mobile apps reuse the same corridor constant in their prefetch hook.

## Versioning

`0.0.1` everywhere (Cargo workspace, `web/package.json`, Android `versionName`, iOS marketing version).
The owner validates, then we tag `1.0.0`.
