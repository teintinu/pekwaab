# Pekwaab

Driving companion for electric and combustion cars: live trip tracking, altitude-aware energy and fuel
estimates, charging-stop planning and community road hazards.

**Version 0.0.1** — the first end-to-end cut. It becomes 1.0 after the owner's validation.

## What is here

| Path | What |
|---|---|
| `crates/domain` | **The specification**: entities, use cases and ports. No I/O. |
| `crates/adapters/storage` | In-memory repositories and clock. |
| `crates/adapters/ocm` | Charging-station provider (static data in v0.0.1; Open Charge Map next). |
| `crates/adapters/obd2` | ELM327 protocol client over a transport trait (Bluetooth lives in the apps). |
| `crates/services/api` | HTTP adapter (axum) mapping the API contract to use cases. |
| `crates/app` | Binary that wires adapters into the service. |
| `web/` | TypeScript + Tailwind client with browser GPS tracking. |
| `android/` | Native Android app, Android Auto and voice commands. |
| `ios/` | Native iPhone app with CarPlay. |

The rule that keeps this maintainable: **business logic only exists in `crates/domain`**. Adapters and
UIs translate; they never decide. See [`AGENTS.md`](AGENTS.md).

## Quick start

```bash
# backend (Rust 1.85+)
cargo run -p pekwaab-app          # http://127.0.0.1:8080

# web
corepack enable
cd web && pnpm install && pnpm dev   # http://127.0.0.1:5173
```

The API contract is in [`docs/API.md`](docs/API.md). The domain is browsable as documentation:
`cargo doc -p pekwaab-domain --no-deps --open`. A typical session: `PUT /v1/vehicle`, then stream
`POST /v1/trips/estimate` with GPS points while tracking.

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
- [x] HTTP service with the full v0.0.1 contract, 5 contract tests.
- [x] In-memory storage and static charging data (works offline).
- [ ] Open Charge Map live adapter, SQLite persistence.
- [x] WASM bindings of the domain for the browser (`crates/domain-wasm`).
- [x] Web client, Android app, iOS app scaffolds (see each folder's README).
- [x] Offline: idempotent report queue, route coverage, sync rules in the domain.
- [ ] Auth, multi-user, push, offline maps.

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
