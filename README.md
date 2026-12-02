# Pekwaab

Driving companion for electric and combustion cars: live trip tracking, altitude-aware energy and fuel
estimates, charging-stop planning and community road hazards.

**Version 0.0.1** — the first end-to-end cut. It becomes 1.0 after the owner's validation.

## What is here

| Path | What |
|---|---|
| `crates/domain` | **The specification**: entities, use cases and ports. No I/O. |
| `crates/adapters/storage` | In-memory repositories and clock. |
| `crates/adapters/sqlite` | SQLite repositories (WAL) used when `SQLITE_DIR` is set. |
| `crates/adapters/ocm` | Charging-station provider (static data in v0.0.1; Open Charge Map next). |
| `crates/adapters/obd2` | ELM327 protocol client over a transport trait (Bluetooth lives in the apps). |
| `crates/services/gateway` | Public HTTP edge on `:8080`: CORS, health, reverse proxy. |
| `crates/services/trips` | Vehicle profile and energy estimates (`:8081`). |
| `crates/services/charging` | Stations and charging plans (`:8082`); reads the vehicle from trips. |
| `crates/services/hazards` | Community hazards and votes (`:8083`). |
| `crates/services/traffic` | Traffic incidents (`:8084`). |
| `crates/services/routing` | Route planning (`:8085`, OSRM or straight-line demo). |
| `crates/services/kv` | Personal key-value storage with quotas (`:8088`, SQLite). |
| `crates/services/swarm` | WebRTC signaling with adaptive geohash cells (`:8089`). |
| `crates/services/search` | Place search (`:8086`, Nominatim or static demo). |
| `crates/services/http` | Shared health, bbox and error-envelope plumbing. |
| `crates/app` | Binary that runs one role or the whole stack. |
| `web/` | TypeScript + Tailwind PWA with browser GPS tracking, offline queue and on-device WASM estimates. |
| `android/` | Native Android app (Compose), Android Auto, voice commands, Room-backed offline queue. |
| `ios/` | Native iPhone app (SwiftUI) with CarPlay and a file-backed offline queue. |

The rule that keeps this maintainable: **business logic only exists in `crates/domain`**. Adapters and
UIs translate; they never decide. See [`AGENTS.md`](AGENTS.md).

## One-command demo

```bash
make demo     # builds backend + web, starts compose, runs scripts/smoke.sh
# web http://localhost:3000 · api http://localhost:8080
```

`scripts/smoke.sh` exercises health, vehicle, energy with altitude, route, search, traffic,
hazard report/vote, charging plan and OBD-II telemetry against a running gateway.

Brand assets and tokens are documented in [docs/BRAND.md](docs/BRAND.md).

## Performance references

End-to-end measurement of the deployed PWA on **alpha** with Chrome via Playwright, driving the real
route form and capturing the JSON the app receives (`node web/scripts/benchmark-e2e.mjs`). Run it after
an alpha deploy; times vary with the network and the demo straight-line router.

| Route | Page ready | Form → route | `/v1/route` | `/v1/route/upcoming` | POIs | Hazards | Traffic |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Praia das Fontes (Beberibe-CE) → Jardim California (Trindade-GO) | 2351 ms | 2514 ms | 8543 B | 8553 B | 0 | 2 B | 2 B |
| Jundiaí-SP → Santos-SP | 3158 ms | 2397 ms | 879 B | 1539 B | 4 | 2 B | 175 B |

The long route is the sparse-network case and Jundiaí–Santos the dense-traffic case. POIs come from the
São Paulo PostGIS extract, so the long route outside São Paulo reports none yet. A pure API benchmark is
still available with `node scripts/benchmark-routes.mjs`.

Requirements, decisions and open questions are tracked in [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md).
The v0.0.1 test build and checklist are in [docs/RELEASE_0.0.1.md](docs/RELEASE_0.0.1.md); the beta channel and store steps are in [docs/STORE_RELEASE.md](docs/STORE_RELEASE.md).

## Quick start

```bash
# backend (Rust 1.85+): every service + gateway, ports 8081-8086 and 8080
cargo run -p pekwaab-app          # http://127.0.0.1:8080

# or one service at a time
PEKWAAB_ROLE=gateway cargo run -p pekwaab-app
PEKWAAB_ROLE=trips   cargo run -p pekwaab-app

# keep vehicle, hazards and flags on disk across restarts
SQLITE_DIR=./data cargo run -p pekwaab-app

# or one container per service
docker compose up --build         # gateway :8080, services :8081-:8084

# WASM domain for the browser (already committed under web/src/wasm)
make wasm

# web
corepack enable
cd web && pnpm install && pnpm dev   # http://127.0.0.1:5173

# Android (needs ANDROID_HOME + JDK 21)
cd android && ./gradlew :app:assembleDebug

# iOS client package
cd ios/PekwaabClient && swift test
```

The API contract is in [`docs/API.md`](docs/API.md). The domain is browsable as documentation:
`cargo doc -p pekwaab-domain --no-deps --open`. A typical session: `PUT /v1/vehicle`, then stream
`POST /v1/trips/estimate` with GPS points while tracking.

## Backend topology

`cargo run -p pekwaab-app` defaults to `PEKWAAB_ROLE=all`: every service plus the gateway in one
process, so `curl :8080/health` works out of the box.

| Service | Port | Routes |
|---|---|---|
| gateway | 8080 | `/health`, `/v1/obd2/status`, proxies the prefixes below |
| trips | 8081 | `GET/PUT /v1/vehicle`, `POST /v1/trips/estimate` |
| charging | 8082 | `GET /v1/charging/stations`, `POST /v1/charging/plan` |
| hazards | 8083 | `GET/POST /v1/hazards`, `POST /v1/hazards/{id}/votes` |
| traffic | 8084 | `GET /v1/traffic` |
| routing | 8085 | `POST /v1/route` |
| kv | 8088 | `/v1/kv/*` personal key-value store |
| search | 8086 | `GET /v1/search` |

The gateway forwards method, query, headers (including `Idempotency-Key`), body and status, and maps a
downstream outage to `502 {"error":"upstream failure: …"}`. Charging fetches the profile from
`TRIPS_URL` instead of sharing the repository. `GATEWAY_HEALTH_AGGREGATE=true` adds a `services` map
to `GET /health`.

Environment:

| Variable | Default | Used by |
|---|---|---|
| `PEKWAAB_ROLE` | `all` | every run (`all`, `gateway`, `trips`, `charging`, `hazards`, `traffic`, `routing`, `search`, `flags`, `kv`) |
| `PORT` | role port | legacy override for the selected single role |
| `GATEWAY_PORT` | `8080` | gateway |
| `TRIPS_PORT` / `CHARGING_PORT` / `HAZARDS_PORT` / `TRAFFIC_PORT` | `8081` / `8082` / `8083` / `8084` | each service |
| `TRIPS_URL` | `http://127.0.0.1:8081` | charging, gateway |
| `CHARGING_URL` / `HAZARDS_URL` / `TRAFFIC_URL` | `http://127.0.0.1:8082` / `8083` / `8084` | gateway |
| `ROUTING_URL` / `SEARCH_URL` / `FLAGS_URL` | `http://127.0.0.1:8085` / `8086` / `8087` | gateway |
| `GATEWAY_HEALTH_AGGREGATE` | `false` | gateway |
| `SQLITE_DIR` | unset (in memory) | trips, hazards, flags: directory for `trips.sqlite`, `hazards.sqlite`, `flags.sqlite` |
| `TRIPS_SQLITE_PATH` / `HAZARDS_SQLITE_PATH` / `FLAGS_SQLITE_PATH` | unset (uses `SQLITE_DIR`) | per-service database file override |

`compose.yaml` builds one image and runs it once per role; the URLs use Docker DNS
(`http://trips:8081`, …) and health aggregation is enabled. See
[`docs/architecture.md`](docs/architecture.md) for the full design.

## Persistence

Local runs and tests use the in-memory adapters from `pekwaab-storage`, so state disappears with the
process. For durability, point `SQLITE_DIR` at a writable directory: the trips, hazards and flags
services then open `trips.sqlite`, `hazards.sqlite` and `flags.sqlite` there, creating the directory
and schema when missing.

```bash
SQLITE_DIR=/var/lib/pekwaab cargo run -p pekwaab-app
# or one file per service
SQLITE_DIR=/var/lib/pekwaab \
  TRIPS_SQLITE_PATH=/var/lib/pekwaab/vehicles.sqlite \
  cargo run -p pekwaab-app
```

| Service | File | Table | Persisted as |
|---|---|---|---|
| trips | `trips.sqlite` | `vehicle` | one JSON row with the vehicle profile |
| hazards | `hazards.sqlite` | `hazards` | one JSON row per hazard, plus `lat`/`lon`/`kind`/`idempotency_key` columns |
| flags | `flags.sqlite` | `feature_flags` | one JSON row per flag key |

Every database is opened with `PRAGMA journal_mode=WAL` and a five-second busy timeout. Saves are
`INSERT … ON CONFLICT DO UPDATE`, so a restart (including a hard kill) reads back the last committed
state. The adapters implement the domain ports and contain no business rules: validation stays in
`crates/domain` and is only called before writing.

Operational notes for v0.0.1:

- one process owns a database file at a time (single writer, connection behind a mutex); scale the
  stateful services to one replica;
- in Kubernetes the data lives on `local-path` PVCs (`trips-data`, `hazards-data`, `flags-data`),
  mounted at `/data` with `SQLITE_DIR=/data`. `local-path` pins the volume to one node and is
  `ReadWriteOnce`, so the deployments use the `Recreate` strategy;
- there are no migrations beyond `CREATE TABLE IF NOT EXISTS`, no schema versioning, no
  authentication and no backup job. Back up the PVCs (or the three files) with the platform;
- `flags.sqlite` starts empty unlike the in-memory adapter's v0.0.1 defaults; create flags through
  `PUT /v1/admin/flags/{key}`.

## Energy model (altitude is mandatory input)

The estimate uses a longitudinal road-load model with rolling resistance, aerodynamic drag, road grade
(from consecutive altitudes) and auxiliary load:

```
E_wheel = (m·g·Crr·cosθ + m·g·sinθ + ½·ρ·CdA·v²) · d
E_batt  = E_wheel / η_drivetrain + P_aux·t          (uphill/flat, electric)
E_batt  = E_wheel · η_recuperation + P_aux·t        (downhill, electric)
fuel_l  = E_wheel / (η_engine · 8.9 kWh/L) + aux     (combustion)
```

Climbing 100 m with a 1,900 kg car must add roughly 518 Wh before losses; the domain tests assert it.

## Offline

The PWA, Android and iOS apps all cache the vehicle profile and the last hazard list, queue reports
with an `Idempotency-Key` created at capture time, flush oldest-first when connectivity returns and stop
retrying after 5 attempts. The web app preloads hazards for the route corridor computed by the domain
(WASM) and computes energy offline with the same WASM build; no platform reimplements the formula.

## Self-hosted routing, search and tiles

The services default to demo adapters. For real road routing and geocoding, run your own OSRM and
Nominatim (compose and k3s manifests in [`deploy/`](deploy/README.md)) and point `OSRM_URL` /
`NOMINATIM_URL` at them. The web map accepts `VITE_TILE_URL` so a self-hosted raster tile server
replaces the public OSM tiles.

## Offline maps

The v0.0.1 strategy (raster tiles with area/route pre-download, PMTiles migration) is documented in
[`docs/adr/0001-offline-maps.md`](docs/adr/0001-offline-maps.md).

## Quality gates

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
(cd web && pnpm lint && pnpm build)
```

## Status (v0.0.1)

- [x] Domain: vehicle profile, altitude-aware energy/fuel, trip tracker, hazards with TTL/dedupe/votes,
      charging plan, OBD-II telemetry application.
- [x] Seven-service backend (gateway + trips/charging/hazards/traffic/routing/search) with the full v0.0.1 contract,
      29 HTTP tests across the gateway and the four services.
- [x] In-memory storage and static charging data (works offline).
- [x] SQLite persistence for vehicle, hazards and flags (`SQLITE_DIR`, WAL, k3s PVCs).
- [ ] Open Charge Map live adapter.
- [x] WASM bindings of the domain for the browser (`crates/domain-wasm`).
- [x] Web PWA: live tracking, Leaflet map, hazards, traffic, place search, place search, route planner with energy and
      charging stops, offline tile download for the saved route corridor, offline queue, cached
      profile, WASM energy/coverage.
- [x] Android app: Compose UI, Android Auto templates, voice commands, Room cache + WorkManager sync,
      Bluetooth LE OBD-II, route/traffic/search (56 unit tests, debug APK builds).
- [x] iOS app: SwiftUI + MapKit, CarPlay templates, offline JSON store and queue, Bluetooth LE
      OBD-II, route/traffic/search (80 package tests, simulator build).
- [x] Offline: idempotent report queue, route coverage, sync rules in the domain.
- [x] Eight languages (en, pt, es, fr, de, nl, ru, zh) on the site, the web app, Android and iOS,
      with in-app language pickers.
- [x] Turn-by-turn and “next stops” (fuel/charging, sleep, food, restroom, planned stop) with click-to-add stop.
- [x] Peer-to-peer swarm signaling (WebRTC DataChannels, geohash cells that shrink in dense traffic).
- [x] Offline library with sizes, last use and dependency-aware deletion (web).
- [x] Alpha namespace, per-user A/B feature flags and HTTPS on pekwaab.com/.org/.net/.info.
- [x] Personal key-value store with quotas (SQLite, 64 KiB values, 1 MiB per owner).
- [x] Feature flags service for A/B rollouts (deterministic per device, allowlist) and alpha namespace.
- [x] OBD-II telemetry ingestion (`POST /v1/obd2/telemetry`) updates the vehicle SoC server-side.
- [x] Android real map (osmdroid) with route/hazard/traffic overlays and bounded offline tile download.
- [x] Spoken turn-by-turn guidance on Android and iOS (localized maneuvers, step warnings, arrival).
- [x] Navigation steps on `/v1/route` (maneuver enum + provider sentence) for future voice guidance.
- [x] Traffic: incidents in the domain, own service, web/iOS map layers and Android list, offline
      cache, preloaded with the route corridor.
- [ ] Auth, multi-user, push, full offline map tiles, routing/search services.

## Open questions for the owner

1. "Multi-repositório": keep one git repo with these components (current) or split `web/`, `android/`,
   `ios/` and `crates/` into separate repositories?
2. Naming: the brief says `pekwaab` in one place and `peewaab/AGENTS.md` in another; the folder is
   `pekwaab`.
3. "Capacidade de conversar" on Android: we implemented push-to-talk voice commands (report hazard,
   start/stop, read status). If you meant something else (e.g. chat with the car), say so before we
   evolve the domain.
4. Organic Maps scope: reimplementing its renderer/offline map engine is out of scope for v0.0.1; we
   reuse OSM data and expose routing/POI services. Confirm the intended boundary.
