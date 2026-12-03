# Pekwaab system architecture

Status: **draft for owner approval** — 2026-12-03.
Owner decisions: D1-D9 in [`docs/design/DECISIONS.md`](../design/DECISIONS.md) (D7 MapLibre, D8
self-hosted PostGIS POIs, D9 requirements prototype + Playwright).
Supersedes: [`docs/architecture.md`](../architecture.md) (pre-reset; kept as reference only).
Companions: [BACKEND.md](BACKEND.md), [FRONTEND.md](FRONTEND.md), [DATA.md](DATA.md),
[CROSS_PLATFORM.md](CROSS_PLATFORM.md).

This document is the top-level map. It states what runs, where the boundaries are, which direction
dependencies point, what crosses each trust boundary, and how the system degrades. It does not repeat
the crate, package or entity detail owned by the companion documents.

## 1. Scope and non-goals

Pekwaab is a driving companion: energy-aware route planning and live guidance, charging and fuel
planning with costs, community road hazards, vehicle telemetry, and a Waze-style driving surface on
three clients plus a server-side domain.

In scope for 0.0.1:

- one server backend written in Rust, deployed as a public gateway in front of internal services;
- three clients that are one product: PWA (Bun workspace, TypeScript), Android (Kotlin), iOS (Swift);
- one behavior contract (`spec/`) that every runtime executes in CI;
- offline as a first-class mode: reports queued at capture time, cached map/hazard data shown with a
  timestamp, and never presented as live;
- no schema migrations before 1.0.0.

Explicit non-goals (they are architecture decisions, not omissions):

| Non-goal | Why | Where it is enforced |
|---|---|---|
| A single shared runtime domain (WASM bridge) | D1/D3: one domain package per runtime, synchronized by fixtures | §4, [CROSS_PLATFORM.md](CROSS_PLATFORM.md) |
| A Bun/Node API server | D4: the backend is Rust | [BACKEND.md](BACKEND.md) |
| Business rules in UI components, adapters, HTTP handlers or SQL | Clean-architecture dependency rule | §5, §5.3 |
| Migrations, backfills, compatibility shims before 1.0.0 | Alpha data is disposable | [DATA.md](DATA.md) §9 |
| Real-time collaboration with Waze's private community data | Not obtainable; must not be invented | `docs/REQUIREMENTS.md` |
| User accounts and authentication | Device identifier only in 0.0.1; tracked TODO | §7, §11 |

### Path convention used by all five documents

The behavior contract lives at the **repository root** in `spec/` (`spec/behavior`, `spec/fixtures`,
`spec/scenarios`, `spec/tools`). It is not an npm workspace package, so the Kotlin, Swift and Rust
toolchains read it directly without Bun or npm resolution. Where `AGENTS.md` shows `packages/spec/`,
read `spec/`.

## 2. System context

Actors:

| Actor | What it needs | What it supplies |
|---|---|---|
| Driver | a route, ETA, energy and cost, hazard alerts, speed context | destination, vehicle profile, reports, votes, settings |
| Passenger / second device | ETA sharing (later) | read-only |
| Community | road hazard reports | reports and confirmations, on and offline |
| Operator | health, capacity, flag rollout, acceptance evidence | config, releases, approvals |

External systems (all behind adapters, never called from a domain):

| System | Used for | Failure behavior |
|---|---|---|
| OSM / PostGIS extract | amenities, stations, traffic controls, tolls | serve last import; mark data stale; features degrade to "unknown" |
| OSRM | route geometry, legs, alternatives, durations | `502 upstream failure`; clients keep the last route and show a retry |
| Nominatim (or self-hosted search index) | place search | empty result state; never a fabricated place |
| OCM | charging station catalogue (optional, import-time) | importer skips; catalog keeps last import |
| Tile / PMTiles origin + CDN | basemap, offline region packs | map shows cached tiles with a cached-data banner |
| Object storage (S3-compatible) | tile packs, offline route packs, build artifacts | download feature disabled with an explanation |

```text
        DRIVER  (touch · voice · glance)
                                │
                                ▼
  ┌─ TB1: device ────────────────────────────────────────────────┐
  │ PWA (browser)        Android app        iOS app              │
  │ ui-web + ui-domain   views + Auto       views + CarPlay      │
  │ domain: TypeScript   domain: Kotlin     domain: Swift        │
  └─────────────────────────────┬────────────────────────────────┘
                                │ HTTPS/JSON (Idempotency-Key on writes)
                                ▼
  ┌─ TB2: public edge ───────────────────────────────────────────┐
  │ gateway :8080   CORS · health · prefix proxy · limits        │
  └─────────────────────────────┬────────────────────────────────┘
                                │ route by path prefix
                                ▼
  ┌─ TB3: internal services (cluster network, plain HTTP) ───────┐
  │ :8081 trips      :8082 charging   :8083 hazards              │
  │ :8084 traffic    :8085 routing    :8086 search               │
  │ :8087 flags      :8088 kv         :8089 swarm (planned)      │
  └─────────────────────────────┬────────────────────────────────┘
                                │ reads and writes
                                ▼
  ┌─ TB4: data and third-party providers ────────────────────────┐
  │ PostGIS: amenities, prices, traffic controls, tolls          │
  │ SQLite per stateful service: trips, hazards, flags, kv       │
  │ object storage + CDN: PMTiles, offline route packs           │
  │ OSRM · Nominatim · OSM importers (origin, licence)           │
  └──────────────────────────────────────────────────────────────┘
```

The `swarm` signaling service (`:8089`, WebSocket) is planned and isolated: it relays SDP/ICE only and
stores no hazard or traffic payload.

## 3. Containers and runtimes

There are four code runtimes and one contract. "One product" means the clients share behavior; it does
not mean they share code.

| Runtime | Language | Domain package | Surface | Build artifact | Domain tests |
|---|---|---|---|---|---|
| Web / PWA | TypeScript (strict) | `packages/domain` | `packages/ui-domain` + `packages/ui-web` + `apps/web` | static bundle served from CDN | `bun test` |
| Android | Kotlin | `native/android/domain` | `native/android/app` + Android Auto | APK/AAB | JUnit |
| iOS | Swift | `native/ios/Domain` | `native/ios/App` + CarPlay | archive/TestFlight build | XCTest |
| Backend | Rust (stable) | `backend/crates/domain` | `backend/crates/services` | container image per role | `cargo test` |
| Contract | JSON + Gherkin | — | `spec/` | none (data) | every runtime runs it |

Each runtime owns its domain. No runtime imports another runtime's domain. Synchronization is
behavioral, not syntactic: the same fixtures produce the same expected outputs everywhere
([CROSS_PLATFORM.md](CROSS_PLATFORM.md)).

### 3.1 Adapter-first construction order

Every capability, in every runtime, is built in this order. A step may not start before the previous
one exists:

1. **Port** — with doc comments: inputs, outputs, units, errors, invariants, ordering guarantees.
2. **Fake + contract test** — the fake is deterministic (manual clock, seeded ids); the contract test
   is written once and invoked by both the fake and the real adapter.
3. **Use case** — depends only on the port.
4. **Real adapter** — passes the same contract test.
5. **UI or transport shell** — calls the use case; contains no rule.

No use case without a port and fake. No real adapter without a contract test. No UI state without a
UI-state port and fake. This is what keeps the whole product testable without a database, a screen, a
network or a real driver.

## 4. One domain per runtime, one behavior contract

```text
spec/behavior ──requirement IDs, rule registry, fixture schema, tolerance policy
spec/fixtures ──JSON input + expected output, one file per case
spec/scenarios ─Gherkin for user-visible flows
                                │
      ├──────────► packages/domain (TS)  ──► PWA
      ├──────────► native/android/domain (KT) ──► Android
      ├──────────► native/ios/Domain (SW) ──► iOS
      └──────────► backend/crates/domain (RS) ──► services
                        │
                        └── all four run the fixtures in CI; drift fails the build
```

Rules:

- A rule that exists in more than one runtime **must** have a fixture, and the fixture is the source
  of truth for its expected output. Divergence is a failing test, not a review opinion.
- A rule that only the server needs (price resolution, hazard dedupe, flag assignment) has a
  `server`-scope fixture and is never reimplemented on a client.
- A rule that a client needs while offline (hazard alert evaluation, offline queue ordering, coverage
  planning) is a `shared` rule: every client runtime that owns it runs the same fixtures, and the
  backend runs them too when it owns the same rule.
- Rounding, tolerance and tie-breaking are part of the contract. A runtime may not widen a tolerance
  on its own ([CROSS_PLATFORM.md](CROSS_PLATFORM.md) §5).

## 5. Dependency rule

### 5.1 Direction

Source code dependencies point inward, toward the domain. Nothing inside a domain may name an adapter,
a framework, a database, a platform module or a UI package.

```text
        backend                                         PWA
 ┌──────────────────┐                        ┌──────────────────────────┐
 │ app (binary)     │                        │ apps/web  (wiring)       │
 │  services (axum) │                        │  ui-web   (React, DOM)   │
 │   adapters (I/O) │                        │   adapters-web (browser) │
 │    domain (pure) │◄── ports ── adapters   │    ui-domain (state)     │
 └──────────────────┘                        │     domain (pure)        │
                                             └──────────────────────────┘
                     native Android / iOS
              app views ── ui-domain ── domain (pure)
                              ▲
                        ports implemented by platform adapters
```

Arrows are allowed only inward. `domain` has **no** outgoing workspace edge in any runtime. Ports are
declared by the domain (Rust traits, TS/Kotlin/Swift interfaces) and implemented outward; that
inversion is the only mechanism that lets adapters be swapped and faked.

### 5.2 Allowed edges

| From | May depend on | Must not depend on |
|---|---|---|
| `backend/crates/domain` | `thiserror` only (plus std/core) | axum, tokio, sqlx, reqwest, serde, any adapter/service/app crate |
| `backend/crates/adapters` | domain, sqlx/reqwest/osm parsers, tokio | services, app |
| `backend/crates/services` | domain, axum, tower, serde | sqlx, reqwest, any adapter module |
| `backend/crates/app` | all of the above | — |
| `packages/domain` | no workspace package | React, DOM/Node globals, fetch, IndexedDB, `Date`, `Math.random`, adapters |
| `packages/adapters-fake` | domain | React, ui packages |
| `packages/adapters-web` | domain | React, ui-domain, ui-web |
| `packages/ui-domain` | domain | React, DOM, adapters-web, adapters-fake |
| `packages/ui-web` | ui-domain, domain (types only) | adapters-web at import time (ports arrive by context) |
| `apps/web` | ui-web, ui-domain, adapters-web, adapters-fake (tests/demo only) | — |
| `native/*/domain` | platform base libraries only | platform UI frameworks, app module |
| `native/*/app` | its domain, platform UI | the other platform's domain |

### 5.3 How the rule is enforced

| Runtime | Mechanism | Failure mode |
|---|---|---|
| Rust | `backend/crates/domain/tests/dependency_rule.rs` reads the crate manifest and sources and asserts no forbidden import; CI also runs `cargo tree -p pekwaab-domain` | `cargo test` fails |
| TypeScript | `tsconfig` for `packages/domain` excludes the `DOM` lib; ESLint boundary rules ban forbidden imports and globals | `bun run lint` fails |
| Kotlin | Gradle module boundary: the `domain` module has no dependency on the `app` module; a `detekt`/ArchUnit-style test asserts no UI imports | `./gradlew test` fails |
| Swift | SwiftPM target dependency graph: `PekwaabDomain` does not depend on the app target | `swift test` fails |
| All | The domain is testable with fakes and no I/O; a test that needs a port with a real implementation is rejected in review | review |

### 5.4 What "business rule" means here

A business rule is a statement that would still be true with no software: how energy consumption
depends on grade, when a hazard is a duplicate, which price wins, how a queue orders reports, which
unit a distance is shown in. Anything that is only true because of a framework, a screen or a database
is a detail and belongs to an adapter.

## 6. Data flow

### 6.1 Plan a trip (online)

```text
driver selects destination
  └─ ui-domain SearchDestination ──► domain SearchPlaces ──► PlaceSearchProvider (adapter)
  └─ ui-domain PlanTrip
        ├─ domain PlanRoute ─────────► RoutingProvider (OSRM)      → geometry, legs, duration
        ├─ domain PlanTripForecast ──► ElevationProvider          → altitude gain/loss
        │      ├─ domain EstimateEnergy (per leg, per source)     → kWh / L / kg
        │      ├─ domain ResolveEnergyPrice ──► StationCatalog / RegionPriceCatalog
        │      └─ domain ConvertToReferenceCurrency ──► ExchangeRate (settings)
        └─ domain PlanOfflineCoverage (shared)  → bbox + 3 km corridor for prefetch
  └─ ui-domain RoutePreviewState ──► view model ──► map + sheet components
```

Every step returns a value or a typed state. Missing prices produce `price_source = unknown` and a
null cost; they never produce zero. Distance and duration are computed independently of price.

### 6.2 Drive with guidance

```text
GeolocationPort fix ──► domain UpdateDriverPosition (progress, off-route, next maneuver)
                          ├─ domain EvaluateHazardAlerts (shared rule, 800 m / 60° / max 5)
                          ├─ domain DecideRecalculationTarget (next stop vs main route)
                          └─ domain EvaluateSpeedLimit (shared rule)
ui-domain ──► MapPort.followVehicle · AudioPort.playInstruction · HapticsPort.vibrate
```

Timers come from `ClockPort`. Which instruction plays at which lead distance is a domain rule; the
audio adapter only plays what it is told.

### 6.3 Offline report and sync

```text
driver reports a hazard (possibly offline)
  └─ domain ReportHazard → OfflineReport { client_report_id, idempotency_key (at capture), attempts: 0 }
  └─ StoragePort.write("offlineQueue", …)
connectivity returns
  └─ domain SyncOfflineReports (shared rule)
        oldest-first by captured_at_ms → POST /v1/hazards with Idempotency-Key
        success → remove from queue; failure → attempts++, retry while attempts < 5
server
  └─ domain ReportHazard: idempotency replay returns the original hazard, adds no confirmation
        duplicate check (same kind, ≤ 50 m, within window) → confirm instead of create
```

### 6.4 Settings change

```text
SettingsScreen action SetVehicle(profile)
  └─ ui-domain ValidateVehicleProfile (shared rule) → view model error or accepted value
  └─ StoragePort.write("settings", …)                       (local-first)
  └─ domain SaveVehicle ──► PUT /v1/vehicle                 (when online; retried later otherwise)
```

Local-first writes are the rule for settings and the vehicle profile; the server copy is a mirror, not
the master, until multi-device sync exists ([DATA.md](DATA.md) §8).

## 7. Trust boundaries

| ID | Boundary | What crosses | In which form | Control |
|---|---|---|---|---|
| TB1 | Device | user input, GPS, clock, storage | typed use-case inputs | Client input is untrusted. GPS accuracy, heading and speed are advisory; the local clock is untrusted and echoed as `captured_at_ms` only. The server stamps its own time. |
| TB2 | Public edge | JSON over HTTPS | `application/json`, `Idempotency-Key` on writes | Only the gateway is exposed. CORS is permissive at the edge only. Request size and rate limits at the edge. Device identifier is an identifier, **not** a credential. |
| TB3 | Internal services | JSON over plain HTTP inside the cluster | internal URLs from env | No internal service is published. A downstream error is relayed with its status; a transport error becomes `502`. |
| TB4 | Third-party providers | OSM/OCM/OSRM/Nominatim/tiles | provider-specific, imported or proxied | Data is untrusted and licence-bound: validate coordinates and ranges, keep `source` and attribution, never render provider text as UI copy. |
| TB5 | Peer (planned, P2P) | signed hazard/traffic envelopes | ECDSA P-256 signed, verified before display | Off by default until the owner answers Q1/Q2; no payload is trusted before signature verification. |
| TB6 | Admin | flag administration, KPI panel | `x-admin-token`, internal DNS | Admin routes are not proxied by the public gateway. The KPI panel has no auth in v1 and is documented as a known risk. |
| TB7 | Secrets | provider credentials | environment variables only | No secret in code, fixtures, images or logs. A provider without its variable is disabled, not degraded silently. |

Client-supplied identifiers (`x-owner-id`, `user_id`) are 8-128 characters of an anonymous device id.
They select data; they do not authenticate a person.

## 8. Deployment shape

### 8.1 Environments

| Environment | Purpose | Backend | Clients | Data |
|---|---|---|---|---|
| local | development and domain tests | `cargo run -p pekwaab-app --role all` + compose PostGIS | `bun run dev` | local SQLite, disposable |
| CI | gates only | no deployment | domain tests + fixtures in all four runtimes | none |
| alpha | owner validation, S1 acceptance | one pod per service role, gateway with TLS | PWA on `alpha.app.…`, APK, TestFlight | alpha DB, recreated on schema change |
| beta | store rehearsal | same topology, separate namespace/DB | signed builds | separate |
| production | after 1.0.0 validation | same topology, HPA on the gateway only | stores + PWA | backed up |

### 8.2 Topology and state

- The gateway is the only public listener; internal services listen on cluster-local ports 8081-8089.
- Stateful services (`trips`, `hazards`, `flags`, `kv`) run **one replica** with a `ReadWriteOnce`
  volume and `Recreate` strategy. Two replicas against one SQLite file is a defect, not a tuning knob.
- Schema creation is `CREATE TABLE IF NOT EXISTS` at startup. There is no migration runner before
  1.0.0; a schema change recreates the alpha data.
- PostGIS is owned by the importer service and is read-only for services and clients.
- Static assets (PWA bundle, tiles, offline packs) are served from object storage through a CDN, never
  from the API.
- Build and release: backend image per role tag, PWA bundle hash, native store builds. The S1
  acceptance run precedes any deploy ([`docs/REQUIREMENTS.md`](../REQUIREMENTS.md) R44-R47).

### 8.3 Configuration

Providers are selected by environment: `DATABASE_URL`/`SQLITE_DIR` for storage, `OSRM_URL`,
`NOMINATIM_URL`, `OVERPASS_URL`, `TILE_URL`. Absent means the feature is disabled or the deterministic
demo adapter is used, and the response says so (demo routing, demo places) instead of pretending to be
real road data. `PEKWAAB_ROLE` selects the process role (`gateway`, `trips`, `charging`, `hazards`,
`traffic`, `routing`, `search`, `flags`, `kv`, `all`).

## 9. Capacity shape (estimates, alpha)

Assumptions: 100 weekly active drivers; at peak 10 % navigating concurrently; a position fix every 5 s
while navigating; a hazard bbox read every 30 s; one forecast per trip start; a photo-free payload.

| Quantity | Derivation | Estimate | Design headroom |
|---|---|---|---|
| Position writes | 10 drivers / 5 s | ~2 rps | 100× |
| Hazard reads | 10 drivers / 30 s | ~0.4 rps | 100× |
| Gateway peak | sum × peak factor 5 | < 20 rps | target 500 rps |
| Hazard rows | 20k active × 1 KiB | ~20 MB | 100 MB |
| Station/amenity rows | observed import | 17,636 | re-import, not incremental |
| SQLite per stateful service | hazards + flags + kv | < 100 MB | 1 GiB volume |
| Tile/offline egress | dominant cost | 50-300 MB per region pack | CDN, cache-aside |

Service targets (to be measured in alpha, not asserted here): forecast p95 ≤ 400 ms excluding the
routing provider; route p95 ≤ 1.5 s with a healthy OSRM; bbox hazard list p95 ≤ 150 ms; gateway
availability 99.5 % in alpha, 99.9 % target at 1.0.0.

This is deliberately one process per role on one node. The first scaling step is the gateway and the
stateless read services; the stateful SQLite services scale by moving to Postgres, which is a data
decision ([DATA.md](DATA.md) §8), not a rewrite, because no rule lives in SQL.

## 10. Failure and degradation

| Failure | Detected by | Behavior | User sees |
|---|---|---|---|
| No network | `NetworkPort`, request error | queue reports; serve cache with `fetched_at_ms`; policy blocks P2P on 3G/roaming | offline badge, "cached data" banner |
| No GPS fix | `GeolocationPort` timeout | keep last known position, mark it stale, stop progress updates | "waiting for GPS" state |
| Permission denied | `PermissionPort` | explain and offer app settings; never disable silently | actionable explanation |
| Routing provider down | 5xx/timeout | keep the last route session; retry with backoff; no fabricated route | "can't recalculate" with retry |
| Price missing | domain state | `price_source = unknown`, null cost | "cost unknown", never `R$ 0,00` |
| Exchange rate missing | domain state | cost unknown in reference currency | "cost unknown" |
| Downstream service down | gateway health aggregate | 502 for that prefix only | that feature degrades, others work |
| PostGIS unavailable | adapter error | search/stations return typed unavailability | empty state with explanation |
| Schema drift in alpha | startup fingerprint | store is recreated (alpha only) | fresh state, documented |
| Stale duplicate report | idempotency key | original hazard returned, no extra confirmation | "already reported" |

Degradation is explicit and typed. A domain never returns a fabricated zero, an empty success or a
silently clamped value.

## 11. Security and privacy posture (0.0.1)

- No accounts. An anonymous device id selects personal data (`kv`, flags, vehicle). This is documented
  as insufficient for multi-user use and is replaced before that.
- Personal data kept on the device: settings, vehicle profile, queue, saved places, telemetry samples.
  Labels the driver types are user data and stay local unless explicitly synced.
- Severed by design: no location history stored server-side; telemetry updates the current profile
  state only; hazard reports keep a hashed reporter reference, not an identity.
- Logs: structured, no coordinates at info level, no tokens, no user text.
- Secrets: environment only; a missing provider credential disables the provider.

## 12. Non-goals restated as review questions

A change is rejected when it:

- adds a business rule outside a domain package;
- adds a second implementation of a rule without a fixture;
- imports a framework, database or platform type into a domain;
- introduces a migration, backfill or compatibility shim before 1.0.0;
- hardcodes user-facing copy outside a localization catalog;
- adds an unsourced Waze community feature (must be a marked mock/TODO);
- ships a converted zero cost, a stale value presented as live, or a duplicate report.

## 13. Open questions for the owner

These have recommended defaults so the build can proceed; each is reversible at the stated cost.

| ID | Question | Default | Reversal cost |
|---|---|---|---|
| A1 | Is `spec/` at the repository root (this document) or inside `packages/spec`? | root `spec/` | move directories + update four runners (hours) |
| A2 | One `adapters` crate and one `services` crate with modules, or one crate per adapter/service? | one crate each with modules | split is mechanical, no rule moves |
| A3 | iOS persistence for 0.0.1: SwiftData or a single JSON file behind `StoragePort`? | single JSON file + in-memory index | replace one adapter |
| A4 | Is the `swarm` signaling service in 0.0.1 scope or deferred until after Marco 1? | deferred | one service + one adapter |
| A5 | Does the KPI/admin panel belong to the backend architecture or to a separate internal tool? | separate internal tool | remove one service |

## 14. Which document to change

| Change | Document | Also |
|---|---|---|
| A new runtime or a new container | this file | `docs/infra/PLAN.md` |
| A crate, use case, port, service or error mapping | [BACKEND.md](BACKEND.md) | `docs/API.md` when the wire shape changes |
| A package, UI port, component rule or adapter matrix row | [FRONTEND.md](FRONTEND.md) | `docs/ux/*` |
| An entity, unit, currency rule, storage choice or sync rule | [DATA.md](DATA.md) | `spec/behavior` |
| A fixture, runner, tolerance or parity rule | [CROSS_PLATFORM.md](CROSS_PLATFORM.md) | `spec/` |
| A hard-to-reverse technical choice | `docs/adr/NNNN-*.md` | this file when the shape changes |
