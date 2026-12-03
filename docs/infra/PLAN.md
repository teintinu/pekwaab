# Pekwaab infrastructure plan

Status: **draft for owner approval** (planning only).
Owner skill: `pekwaab-devops`. Author: `pekwaab-architect`, infrastructure hat.
Version target: 0.0.1, rebuilt from zero after the big-bang reset (D1).

This document plans what must run, where, with which data, how it is observed and recovered. It
contains **no manifests, no commands, no provisioning**. Nothing here is deployed or approved: every
item starts as `planned`, and only the owner can move an item to `approved` (D6: one coherent packet,
owner staging, exact word `approved`).

## How to read this document

### Status legend

| Status | Meaning |
|---|---|
| `planned` | Written here; not yet approved, not implemented. |
| `approved` | The owner approved this item as part of a coherent packet (`docs/approvals/<id>.md`). |
| `implemented` | Executed and evidenced in `docs/infra/EVIDENCE.md` (command, output, image digest, health). |

Every row carries an **ID**, a **status** and the **owner skill** (`pekwaab-devops`). The DevOps role
implements; it does not redesign product behavior. A row that needs a product or architecture decision
is flagged in [Open decisions](#open-decisions-for-the-owner) instead of being decided here.

### Rules this plan inherits

- The backend is **Rust services** (D4). No Bun API, no WASM backend. Bun is only the PWA workspace.
- One **domain package per runtime**; the shared `spec/` fixtures are the behavior contract (D3, D5).
  Infrastructure must run the fixture suite on every runtime, but must never encode a business rule in
  a manifest, init container, job or proxy rule.
- **Offline is a first-class mode**; the server side of it is listed in
  [Offline and P2P](#offline-and-p2p).
- **No schema migrations before 1.0.0.** Schema changes are applied directly and alpha data is
  recreated. Backups therefore restore *data*, they do not migrate *shape*.
- **Gate before deploy:** QA sign-off plus S1 evidence plus the owner's `approved`. A green CI is not a
  deploy approval.
- **Never commit secrets.** Variable names are documented; values live in the secret store.

### Sources read for this plan

`AGENTS.md`; `docs/design/DECISIONS.md` (D1-D12); `docs/design/RESET_PLAN.md`; `docs/architecture.md`
(legacy service shape and ports, reference only); `docs/STATUS.md`; `docs/TODO.md`;
`docs/REQUIREMENTS.md` (R11, R14, R19, R22, R23, R27, R44-R47, Q1-Q8); `docs/RELEASE_0.0.1.md`;
`docs/ACCEPTANCE_ALPHA.md`; `docs/STORAGE_S3.md`; `deploy/README.md`; `deploy/k8s-app/README.md`;
`deploy/dns/README.md`; `deploy/test/README.md`; `compose.yaml`; `docs/adr/0001`-`0004`.

### Assumptions

Each assumption is a statement this plan depends on. If one is wrong, the affected rows change.
Assumptions themselves are not provisioned items: they are owned by `pekwaab-devops` and are
revisited when this plan moves to `approved`.

| # | Assumption |
|---|---|
| A1 | The existing two-node k3s cluster stays the alpha/beta host: control plane `srv1550081` (187.124.248.88) and worker `srv1159895` (187.41.110.244). Legacy evidence lives in `deploy/k8s-app/` and is **reference only** after the reset; the manifests are rebuilt from this plan. |
| A2 | The v0.0.1 process shape is carried into the rebuilt backend: one Rust binary, `PEKWAAB_ROLE` selects gateway or a service, ports 8080-8089, and only the gateway is public. `docs/architecture/BACKEND.md` is authoritative and wins over this plan if it differs. |
| A3 | v0.0.1 has **no user accounts**. Identity is a device id plus a personal KV key; there is no authn/authz plane and no per-user billing. |
| A4 | Reference geodata (OSM, OSRM graph, Nominatim index, PMTiles) is derived data and may be shared between alpha and beta. Owned data (vehicle, hazards, flags, kv) must not be shared: separate databases per environment. |
| A5 | The object store is **MEGA S4** (S3-compatible, SigV4, path-style). It has **no bucket CORS**, so `pekwaab-maps` needs a CORS/Range-capable CDN in front, or the backend proxies range requests. |
| A6 | The k3s default CNI (flannel) does **not** enforce `NetworkPolicy`. Network policy is declarative only unless the owner approves a policy-capable CNI. |
| A7 | DNS for `pekwaab.com/.org/.net/.info` is delegated to the project BIND (`ns1/ns2.hoda5.com`) with inline DNSSEC signing; record changes are owner-controlled. |
| A8 | Native delivery: Android builds need JDK + SDK + a release keystore held outside git; iOS needs a macOS runner and an Apple Developer team. No signed iOS artifact exists today. |
| A9 | Only **S1** is enabled as acceptance. S2-S4/M1-M4/L1-L2 stay disabled until the owner validates S1. |
| A10 | Production is deferred to 1.0: no production namespace, DNS or capacity commitment is approved by this plan. |
| A11 | Cost figures are order-of-magnitude estimates from public list prices, not quotes. No spend is approved by this document. |
| A12 | Local development does not run the full Brazil OSRM/Nominatim import (see [Capacity](#capacity-and-cost)); it uses small extracts or fakes. Per D8, local development **does** run a small PostGIS + OSM extract for the POI service; the full Brazil import is alpha/later. |

## Environments

Five environments. Alpha, beta and production are separate namespaces, databases and TLS; alpha and
beta are **not** two replicas of the same data.

| ID | Environment | Purpose | Data | Deploy trigger | Status | Owner |
|---|---|---|---|---|---|---|
| ENV-1 | **local** | developer loop; walking skeleton; fake adapters; `bun run dev`; `cargo run`; optional compose for gateway + services | disposable SQLite/in-memory; fixtures; small OSM extract | manual | `planned` | `pekwaab-devops` |
| ENV-2 | **CI** | quality gates, spec verification, image build, native build, S1 acceptance | ephemeral; artifacts uploaded, never committed | every push/PR | `planned` | `pekwaab-devops` |
| ENV-3 | **alpha** | owner validation; real devices; S1 and later scenarios | disposable PostGIS/SQLite; real OSM import; separate namespace `pekwaab-alpha` | owner-approved, initially manual | `planned` | `pekwaab-devops` |
| ENV-4 | **beta** | second driver; pre-release channel; parity checks against alpha | separate namespace `pekwaab-beta`, separate owned databases, own TLS | owner-approved | `planned` | `pekwaab-devops` |
| ENV-5 | **production** | 1.0 only; persistent data; migrations become a requirement | persistent; backup + restore drill mandatory | owner-approved after 1.0 | `planned` | `pekwaab-devops` |

| ID | Item | Status | Owner | Notes |
|---|---|---|---|---|
| ENV-6 | Environment contract: every environment exposes the same public paths (`/v1/*`, `/health`, `/swarm`) behind one origin | `planned` | `pekwaab-devops` | Same PWA build works everywhere; only the origin differs. |
| ENV-7 | No cross-environment data calls (alpha never reads beta data) | `planned` | `pekwaab-devops` | Enforced by namespaces + separate DB users. |
| ENV-8 | Environment banner: alpha and beta builds show a non-production marker | `planned` | `pekwaab-devops` | Build-time flag, not a business rule. |

## Runtime

### Backend services

One image, one binary, `PEKWAAB_ROLE` per process (A2). Only `gateway` is reachable from the internet.

| ID | Workload | Port | Status | Owner | Notes |
|---|---|---|---|---|---|
| RUN-1 | `gateway` | 8080 | `planned` | `pekwaab-devops` | Single public edge: routing, CORS, rate limit, request id, `/health` aggregate. |
| RUN-2 | `trips` | 8081 | `planned` | `pekwaab-devops` | Vehicle profile; first stateful service with SQLite. |
| RUN-3 | `charging` | 8082 | `planned` | `pekwaab-devops` | Calls `trips` over HTTP; never reads the trips database. |
| RUN-4 | `hazards` | 8083 | `planned` | `pekwaab-devops` | Idempotent `POST /v1/hazards`; the gateway must preserve `Idempotency-Key` end to end. |
| RUN-5 | `traffic` | 8084 | `planned` | `pekwaab-devops` | Read-only provider; cache-friendly. |
| RUN-6 | `routing` | 8085 | `planned` | `pekwaab-devops` | OSRM adapter; needs the data plane (DATA-2). |
| RUN-7 | `search` | 8086 | `planned` | `pekwaab-devops` | Nominatim adapter; needs the data plane (DATA-3). |
| RUN-8 | `flags` | 8087 | `planned` | `pekwaab-devops` | A/B mechanism; admin route not publicly exposed (port-forward only). |
| RUN-9 | `kv` | 8088 | `planned` | `pekwaab-devops` | Personal key-value store with quotas; SQLite. |
| RUN-10 | `swarm` | 8089 | `planned` | `pekwaab-devops` | WebSocket signaling only; stores no hazard/traffic payload. Ingress path `/swarm`. |
| RUN-11 | Image build (multi-stage, distroless or minimal, non-root) | - | `planned` | `pekwaab-devops` | One image tagged with version + commit; digest recorded. |
| RUN-12 | Health contract: `GET /health` returns status + version; gateway aggregate when `GATEWAY_HEALTH_AGGREGATE=true` | - | `planned` | `pekwaab-devops` | Already the documented contract; keep it in the rebuilt tree. |
| RUN-13 | Graceful shutdown: drain in-flight requests on SIGTERM; readiness fails first | - | `planned` | `pekwaab-devops` | Prevents dropped hazard uploads during rollouts. |
| RUN-14 | Single writer per SQLite file: `replicas: 1`, `Recreate` strategy, `ReadWriteOnce` volumes | - | `planned` | `pekwaab-devops` | Two pods on one file corrupts data; this is a hard constraint, not a preference. |

### Client builds

| ID | Workload | Status | Owner | Notes |
|---|---|---|---|---|
| RUN-15 | PWA build job (`bun install --frozen-lockfile`, `bun run build`) producing static assets | `planned` | `pekwaab-devops` | Same artifact for all environments; origin injected at build time or runtime config. |
| RUN-16 | PWA static hosting behind the ingress, same origin as `/v1` and `/swarm` | `planned` | `pekwaab-devops` | Avoids cross-origin and CORS for the app itself; immutable caching + service worker. |
| RUN-17 | Android build job (Gradle debug + release AAB/APK), keystore from secret store, never git | `planned` | `pekwaab-devops` | Release signing key is a single point of failure: back it up offline. |
| RUN-18 | iOS build job (macOS runner, archive/TestFlight), signing via team credentials | `planned` | `pekwaab-devops` | Blocked until an Apple Developer team exists (A8). |
| RUN-19 | Native artifacts stored in `pekwaab-releases` + owner-visible download page | `planned` | `pekwaab-devops` | Private bucket, presigned access. |
| RUN-20 | Spec verification job: run `spec.fixtures` against TS, Kotlin and Swift domain runners and fail on drift (D5) | `planned` | `pekwaab-devops` | One job, three runners; drift is a red check, not a review opinion. |

### CI pipeline

| ID | Stage | Status | Owner | Notes |
|---|---|---|---|---|
| RUN-21 | Rust gate: `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace` | `planned` | `pekwaab-devops` | Shared cache for `target/` to stay under ~8 minutes. |
| RUN-22 | Bun gate: frozen install, lint, `bun test`, `bun run build` | `planned` | `pekwaab-devops` | Cache the Bun store, not `node_modules`. |
| RUN-23 | Language gate (`check-language.sh`) on code and docs | `planned` | `pekwaab-devops` | English-only policy is enforced, not advisory. |
| RUN-24 | Spec gate (`bun run spec:verify`) | `planned` | `pekwaab-devops` | Timeout guards so a bad fixture cannot hang CI. |
| RUN-25 | Image build job: amd64 backend image, artifact or registry push, digest recorded | `planned` | `pekwaab-devops` | Registry choice is an owner decision; artifact-only works today. |
| RUN-26 | S1 acceptance job (docker compose + browser + video + report) | `planned` | `pekwaab-devops` | Manual or nightly; needs Docker and a headless browser with video. Uploads `artifacts/S1/*`; git-ignored. |
| RUN-27 | Native builds on PR (Android always; iOS when a macOS runner is available) | `planned` | `pekwaab-devops` | Keeps parity honest (D3, AGENTS.md UI parity). |
| RUN-28 | Dependency and secret scanning on every PR | `planned` | `pekwaab-devops` | `cargo audit`, `bun audit`, secret scan of the diff. |
| RUN-29 | CI is a quality gate, never a deploy trigger | `planned` | `pekwaab-devops` | Deploy needs QA sign-off + S1 + owner `approved`. |

## Data

| ID | Store | Purpose | Status | Owner | Notes |
|---|---|---|---|---|---|
| DATA-1 | **PostGIS** (PostgreSQL 16 + PostGIS 3.4) | amenities: charging, fuel, lodging, food, restroom, toll plazas, traffic signals; regional prices | `planned` | `pekwaab-devops` | One instance in `pekwaab-data`; owned databases stay per environment. Read-only user for `routing`/`search`. |
| DATA-2 | **OSM import job** | download a Geofabrik extract, import amenity/toll/signal nodes with osm2pgsql | `planned` | `pekwaab-devops` | One-shot job, re-runnable; raw extract also written to `pekwaab-imports`. Brazil is the target; a state extract is enough for alpha. |
| DATA-3 | **OSRM** (Brazil car profile, MLD) | routing | `planned` | `pekwaab-devops` | Preprocessing is a one-shot job (tens of minutes); the service is read-only and stateless. |
| DATA-4 | **OSRM prepare/refresh job** | rebuild the graph on a new extract | `planned` | `pekwaab-devops` | Geofabrik publishes daily; refresh cadence is monthly, not daily, to protect the node. |
| DATA-5 | **Nominatim** (Brazil, no Wikipedia import) | geocoding and search | `planned` | `pekwaab-devops` | First import takes hours; readiness waits up to 60 minutes. Keep its volume across restarts. |
| DATA-6 | **SQLite** for `trips`, `hazards`, `flags`, `kv` | owned state | `planned` | `pekwaab-devops` | WAL mode, 5 s busy timeout, one writer, 1 GiB volume per service; `CREATE TABLE IF NOT EXISTS` only. |
| DATA-7 | Owned-data reset procedure (drop and recreate) | replace migrations before 1.0.0 | `planned` | `pekwaab-devops` | Documented one-liner for alpha/beta; never applied to production. |
| DATA-8 | **Object storage** `pekwaab-backups` (private, versioned, 30-day lock) | backups of SQLite and PostGIS | `planned` | `pekwaab-devops` | Encryption at rest + in transit; separate credentials from maps. |
| DATA-9 | **Object storage** `pekwaab-imports` (private) | raw OSM extracts and import snapshots | `planned` | `pekwaab-devops` | 14-30 day retention; large files never in git. |
| DATA-10 | **Object storage** `pekwaab-maps` (private bucket + CDN) | PMTiles and route packs | `planned` | `pekwaab-devops` | Must be fronted by a CDN with CORS + Range (A5). Never a public MEGA bucket. |
| DATA-11 | **Object storage** `pekwaab-releases` (private) | APK/AAB, iOS archives, web bundles | `planned` | `pekwaab-devops` | Presigned downloads; keep release history. |
| DATA-12 | **Tile / PMTiles CDN** | basemap delivery, cache-first, range requests | `planned` | `pekwaab-devops` | Cache key includes map version; old versions kept 30 days then purged. |
| DATA-13 | Tile generation pipeline (tilemaker/tippecanoe -> PMTiles per region) | offline basemap and route packs (ADR 0001/0003) | `planned` | `pekwaab-devops` | Not needed for Marco 1; needed before any public release that claims offline maps. |
| DATA-14 | Data retention: hazards expire by TTL; kv per device; no raw coordinates in logs | privacy | `planned` | `pekwaab-devops` | Coordinates may appear only in an explicit diagnostic mode. |
| DATA-15 | PostGIS migration policy: none before 1.0.0; re-import on schema change | schema policy | `planned` | `pekwaab-devops` | AGENTS.md rule; a migration runner is a 1.0 deliverable, not now. |

## Network

| ID | Item | Status | Owner | Notes |
|---|---|---|---|---|
| NET-1 | **DNS**: authoritative BIND primary/secondary for the four TLDs; apex, `www`, `app`, `alpha`, `alpha.app`, `beta.app`, `beta` records pointing at both ingress nodes; TTL 300 | `planned` | `pekwaab-devops` | DNSSEC inline signing on the primary, AXFR to the secondary; record edits are owner-controlled (A7). |
| NET-2 | **TLS**: cert-manager + Let's Encrypt (HTTP-01 through Traefik), one certificate per namespace | `planned` | `pekwaab-devops` | Parking records previously blocked issuance; verify resolution before applying. DNS-01 is the fallback if port 80 is filtered. |
| NET-3 | HSTS after 1.0.0; HTTP -> HTTPS redirect from day one | `planned` | `pekwaab-devops` | HSTS preload only when the domain set is final. |
| NET-4 | **Ingress**: one Traefik edge, class `traefik`, path routing per host; `/swarm` gets WebSocket timeouts, `/v1/*` a 30 s timeout, 1 MiB body limit | `planned` | `pekwaab-devops` | The gateway stays the only backend edge; the ingress only routes. |
| NET-5 | **CORS** at the gateway only: explicit origin allowlist per environment, methods GET/POST/PUT/OPTIONS, headers `content-type`, `idempotency-key`, `x-device-id`, `authorization` (when auth exists), max-age 600, no credentials in v0.0.1 | `planned` | `pekwaab-devops` | Internal services never emit CORS headers. The CDN sets its own CORS for `GET/HEAD` + `Range`. |
| NET-6 | **Rate limits** at the gateway: general 300/min per IP; `POST /v1/route` 30/min per device; `GET /v1/search` 60/min; `POST /v1/hazards` 10/min per device; hazard votes 30/min; `/v1/kv` 120/min; `/swarm/ws` 5 concurrent connections per IP | `planned` | `pekwaab-devops` | Token bucket, `429` with `Retry-After`; limits are config, not business rules. |
| NET-7 | Request ids and `traceparent` propagation at the gateway | `planned` | `pekwaab-devops` | `x-request-id` returned to the client; W3C trace context when tracing lands. |
| NET-8 | Egress control: only image pulls, the object store and (optionally) an Overpass mirror | `planned` | `pekwaab-devops` | No service needs broad internet access at runtime. |
| NET-9 | Outbound timeout policy: 3 s connect, 10 s total for downstream calls, circuit breaker per upstream | `planned` | `pekwaab-devops` | Prevents one slow downstream from exhausting the gateway. |
| NET-10 | WebSocket sizing for `swarm`: 1 MiB/min per connection, idle close at 90 s | `planned` | `pekwaab-devops` | Signaling only; no payload storage. |

## Observability

| ID | Item | Status | Owner | Notes |
|---|---|---|---|---|
| OBS-1 | Structured JSON logs: `ts`, `level`, `service`, `request_id`, `route`, `status`, `duration_ms`, `error_code`, hashed device id | `planned` | `pekwaab-devops` | No raw coordinates, no tokens, no request bodies in logs. |
| OBS-2 | Access log at the gateway and the ingress, with query strings scrubbed of coordinates | `planned` | `pekwaab-devops` | Privacy rule from AGENTS.md. |
| OBS-3 | Metrics endpoint per service (Prometheus format) with request rate, error rate, latency histogram, in-flight requests, downstream health, queue depth | `planned` | `pekwaab-devops` | Four golden signals per service. |
| OBS-4 | Platform metrics: node CPU/memory/disk, pod restarts, PVC usage, Postgres and SQLite size | `planned` | `pekwaab-devops` | Disk saturation is the most likely alpha outage. |
| OBS-5 | Dashboards: per-service golden signals, data-plane health (PostGIS/OSRM/Nominatim), capacity, S1 trend, egress | `planned` | `pekwaab-devops` | A dashboard is required; ad-hoc queries alone are not enough. |
| OBS-6 | Alerts: gateway 5xx > 1% for 5 min; any downstream `unavailable`; p95 > 500 ms for 10 min; disk > 80%; certificate expiring < 14 days; backup older than 26 h; S1 failing; CDN range errors > 5% | `planned` | `pekwaab-devops` | Each alert names its own runbook section. |
| OBS-7 | Health: liveness and readiness per workload; readiness fails before shutdown | `planned` | `pekwaab-devops` | Readiness gates rollouts and traffic. |
| OBS-8 | Traces: OpenTelemetry SDK, OTLP collector, 10% sampling, gateway -> service -> data plane | `planned` | `pekwaab-devops` | Deferred until Marco 5; at alpha QPS logs + metrics answer most questions. |
| OBS-9 | Log and metric retention: 7 days logs / 15 days metrics in alpha and beta; 30 days in production | `planned` | `pekwaab-devops` | Cost control; S1 evidence is kept separately. |
| OBS-10 | Uptime probe from outside the cluster for `app`, `alpha.app`, `beta.app` and the API health | `planned` | `pekwaab-devops` | Catches DNS/TLS/ingress failures that internal metrics cannot see. |
| OBS-11 | Error budget / SLO draft: 99.5% monthly availability for the API in alpha, 99.9% target in production (1.0) | `planned` | `pekwaab-devops` | Provisional; owner confirms before 1.0. |

## Security

| ID | Item | Status | Owner | Notes |
|---|---|---|---|---|
| SEC-1 | Secrets live only in the platform secret store; variable names documented, values never in git, logs or CI output | `planned` | `pekwaab-devops` | Secret names: `FLAGS_ADMIN_TOKEN`, `POSTGIS_PASSWORD`, `POSTGIS_URL`, `NOMINATIM_PASSWORD`, `OSRM_URL`, `NOMINATIM_URL`, `S3_ENDPOINT/REGION/ACCESS_KEY/SECRET_KEY`, `ALPHA_SSH_KEY`, `ALPHA_CONTROL_HOST`, `ALPHA_WORKER_HOST`. |
| SEC-2 | Separate object-store credentials per purpose (backups vs maps vs releases) | `planned` | `pekwaab-devops` | A leaked map key must not read backups. |
| SEC-3 | Rotation: DB passwords and S3 keys every 180 days or on suspicion; admin token on every environment rebuild | `planned` | `pekwaab-devops` | Rotation is recorded in the evidence file. |
| SEC-4 | Least privilege: one service account per workload, no cluster-admin, non-root UID, read-only root filesystem, dropped capabilities, `RuntimeDefault` seccomp | `planned` | `pekwaab-devops` | Pod security standards baseline or restricted. |
| SEC-5 | Database privileges: `routing`/`search` read-only; import job writes; owned-data services use their own SQLite files | `planned` | `pekwaab-devops` | No service gets a superuser. |
| SEC-6 | Network policy: default-deny ingress and egress per app namespace; allow ingress -> web/gateway/swarm, gateway -> services, charging -> trips, services -> data plane, DNS egress | `planned` | `pekwaab-devops` | Declarative only on flannel (A6); enforcement needs a policy-capable CNI. |
| SEC-7 | Admin surface (`/v1/admin/flags`) never exposed publicly; port-forward or in-cluster only | `planned` | `pekwaab-devops` | Admin token is compared in constant time. |
| SEC-8 | Backups: daily SQLite snapshot (file + WAL checkpoint) and PostGIS dump to `pekwaab-backups`, encrypted, versioned, 30-day object lock; 7 daily / 4 weekly retention | `planned` | `pekwaab-devops` | Back up owned data only. |
| SEC-9 | Restore drill: restore into a scratch namespace, verify row counts and one API flow, record RPO/RTO actuals | `planned` | `pekwaab-devops` | Quarterly, before 1.0, and after every schema change. Evidence in `docs/infra/EVIDENCE.md`. |
| SEC-10 | RPO/RTO targets: owned SQLite 24 h / 1 h; PostGIS reference data regenerate 4 h (state) or 12 h (Brazil); OSRM regenerate 3 h; Nominatim regenerate 8 h | `planned` | `pekwaab-devops` | Alpha may accept "recreate empty" as a declared exception. |
| SEC-11 | TLS everywhere public; private services speak plain HTTP inside the namespace | `planned` | `pekwaab-devops` | Certificate expiry is an alert (OBS-6). |
| SEC-12 | Mobile signing keys: Android keystore backed up offline; iOS certificates held by the owner's Apple team | `planned` | `pekwaab-devops` | Losing the Android key prevents Play updates. |
| SEC-13 | Dependency and image scanning; images pinned by digest, no `latest` in any environment | `planned` | `pekwaab-devops` | `latest` breaks rollback. |
| SEC-14 | Privacy: no raw coordinates in normal UI or logs; diagnostic mode is explicit and time-boxed | `planned` | `pekwaab-devops` | Applies to access logs, traces and crash reports. |

## Capacity and cost

Order-of-magnitude only (A11). Load is tiny in v0.0.1: one to a few drivers, no accounts, no media
uploads. The data plane, not the API, controls the sizing.

### Load estimate

| Quantity | alpha | beta | production (1.0 placeholder) |
|---|---|---|---|
| Concurrent drivers | 1-2 | 1-5 | 100 (planning number) |
| API requests | < 2 req/s average, < 10 req/s peak | < 5 / < 20 req/s | ~50 req/s average, 250 req/s peak |
| Hazard reports | tens per day | hundreds per day | ~1k per day |
| PWA bundle | ~1-2 MB gzipped per client | same | same |
| Map traffic | almost none | almost none | dominant: 0.5-6 GB per region download |

Derivation: 100 drivers x 3 hours of navigation x ~60 requests/hour ≈ 18k requests/day ≈ 0.2 req/s
average; the peak column already carries a 25x safety factor. The API is not the constraint.
This table is an estimate for the CAP items below: status `planned`, owner `pekwaab-devops`.

### Sizing per environment

| ID | Environment | CPU (requests) | RAM (requests/limits) | Storage | Egress | Status | Owner |
|---|---|---|---|---|---|---|---|
| CAP-1 | local | 4 cores | 8-16 GiB | 40 GiB (images, caches) | ~0 | `planned` | `pekwaab-devops` |
| CAP-2 | CI (per job) | Rust 2-4 vCPU; Bun 2 vCPU; native macOS 3 vCPU | 8 GiB; 4 GiB; 7 GiB | ephemeral | build downloads only | `planned` | `pekwaab-devops` |
| CAP-3 | alpha app plane | ~230m requests, ~2.3 vCPU limits | ~0.5 GiB requests, ~2.5 GiB limits | 3 x 1 GiB SQLite PVCs | 1-5 GB/month | `planned` | `pekwaab-devops` |
| CAP-4 | beta app plane | same as alpha | same as alpha | 3 x 1 GiB SQLite PVCs | 1-5 GB/month | `planned` | `pekwaab-devops` |
| CAP-5 | data plane (shared reference data) | PostGIS 100m; OSRM 1 vCPU; Nominatim 2 vCPU | PostGIS 256Mi/1Gi; OSRM 4Gi/8Gi; Nominatim 8Gi/12Gi | PostGIS 20 GiB; OSRM 30 GiB; Nominatim 80 GiB | OSM extract download ~1-2 GB per refresh | `planned` | `pekwaab-devops` |
| CAP-6 | object storage | - | - | maps ~5-10 GB per region version; imports ~2-5 GB transient; backups < 1 GB; releases ~1-2 GB | CDN egress, see CAP-8 | `planned` | `pekwaab-devops` |
| CAP-7 | cluster total (alpha + beta + data) | ~4-6 vCPU reserved | ~13-16 GiB reserved | ~130-140 GiB usable | - | `planned` | `pekwaab-devops` |
| CAP-8 | CDN egress estimate | - | - | - | 10 region downloads/day x 3 GB ≈ 30 GB/day ≈ 900 GB/month at 1.0 | `planned` | `pekwaab-devops` |
| CAP-9 | production (provisional, not approved) | 2-3 nodes, 4-8 vCPU each | 16-32 GiB each | 200 GiB + object storage | dominated by map delivery | `planned` | `pekwaab-devops` |

Sizing notes:

- The controlling constraint is **CAP-5**: about 12 GiB RAM and 120 GiB disk for OSRM + Nominatim.
  Duplicating the data plane for beta would double it for reference data that is identical (A4), so
  the plan keeps **one data plane** in `pekwaab-data` shared by alpha and beta, with separate owned
  databases. This is an owner decision (INF-1).
- Local development must not run CAP-5 (A12): use a state extract, a recorded fixture, or a remote
  alpha data plane. A full Brazil import is a server task, not a laptop task.
- Because each SQLite service is single-writer (RUN-14), horizontal scaling does not apply. Scaling
  out is not planned; the first lever is vertical and the second is splitting state, not replicas.
- Egress is the only cost that grows with success (CAP-8). The mitigations are region-sized packs,
  CDN caching, and never serving PMTiles from the origin per request.

### Rough monthly cost

| Bucket | alpha + beta | production (provisional) |
|---|---|---|
| 2 VPS (k3s) | €30-60 | €80-160 (larger nodes) |
| Object storage (~20 GB) | €1-3 | €5-15 |
| CDN egress | €0-5 | €20-100 |
| Domains + certificates | ~€5 (renewals; TLS free) | same |
| Mobile distribution | Android €0; Apple $99/year when needed | same |
| **Total (order of magnitude)** | **≈ €40-80/month** | **≈ €120-300/month** |

No spend is approved by this table. The owner confirms a budget before CAP-9 or any paid resource.
The cost table is an estimate for the CAP items above: status `planned`, owner `pekwaab-devops`.

## Failure and rollback

### What breaks, how it is detected, what happens

| ID | Failure | Impact | Detection | Mitigation / rollback | Status | Owner |
|---|---|---|---|---|---|---|
| FAI-1 | Gateway pod down or crashing | total API outage; PWA shows offline mode | readiness failing, 5xx alert, external probe | previous image digest rolled out; PWA keeps working from cache | `planned` | `pekwaab-devops` |
| FAI-2 | One downstream unavailable (e.g. `charging`) | that feature returns `502`; other features fine | health aggregate `unavailable`, 5xx per route | restart or roll back the single service; gateway keeps serving others | `planned` | `pekwaab-devops` |
| FAI-3 | SQLite volume lost with its node (`local-path` pinning) | owned data (vehicle, hazards, kv) unavailable | pod pending, PVC error, write errors | restore the latest backup to a new PVC; alpha may recreate empty (declared) | `planned` | `pekwaab-devops` |
| FAI-4 | SQLite write contention / `SQLITE_BUSY` | failed writes, duplicated retries | busy-timeout logs, 5xx on writes | single writer already enforced; roll back the offending deploy | `planned` | `pekwaab-devops` |
| FAI-5 | PostGIS down | station/amenity data missing; forecast degrades | health check, query errors | restart; routing falls back to a documented degraded dataset | `planned` | `pekwaab-devops` |
| FAI-6 | OSRM down or graph corrupt | no routing; preview and navigation stop | route 5xx, `/health` of routing | restart; re-run preprocessing from the extract | `planned` | `pekwaab-devops` |
| FAI-7 | Nominatim down or import incomplete | search unavailable; no destination selection | search 5xx, readiness | restore the volume; re-import if needed | `planned` | `pekwaab-devops` |
| FAI-8 | Certificate expired or DNS parked again | HTTPS unreachable; clients fail closed | cert alert, external probe, cert-manager events | recreate the certificate; fix records; DNS TTL is 300 s so recovery is fast | `planned` | `pekwaab-devops` |
| FAI-9 | Object-store credentials rotated or revoked | backups fail; map uploads fail | backup-age alert, S3 errors | roll credentials; backups are additive so nothing is lost | `planned` | `pekwaab-devops` |
| FAI-10 | CDN misconfigured (no CORS/Range) | offline maps fail to download; app still works online | CDN range errors, client errors | serve from the origin proxy temporarily; revert the CDN config | `planned` | `pekwaab-devops` |
| FAI-11 | Bad image deployed | wrong behavior or crash loop | smoke and S1 fail; health red | roll back to the recorded previous digest; alpha data is disposable | `planned` | `pekwaab-devops` |
| FAI-12 | Node loss (single worker) | pods reschedule; pinned volumes unavailable | node NotReady, pods pending | move or restore the volume; capacity is 2 nodes so this is a real risk | `planned` | `pekwaab-devops` |
| FAI-13 | Native signing key lost | cannot publish updates to Play | build/signing failure | restore the offline keystore backup; no technical workaround | `planned` | `pekwaab-devops` |
| FAI-14 | S1 acceptance fails after a change | deploy blocked, not an outage | CI red, report deviation | fix or owner-waived; never deployed on red | `planned` | `pekwaab-devops` |
| FAI-15 | CI runner or Docker unavailable | gates cannot run, work blocks | pipeline failure | local gates + owner-run acceptance; no deploy without gates | `planned` | `pekwaab-devops` |

### Rollback protocol

Every deploy records, in `docs/infra/EVIDENCE.md`:

- environment, version and commit;
- image digest(s) deployed and the **previous** digest;
- data impact: `none`, `recreate alpha data`, or `restore backup <id>`;
- health and smoke result;
- the exact rollback procedure and who approved it.

Rules:

| ID | Rule | Status | Owner |
|---|---|---|---|
| FAI-16 | No rollback line, no deploy | `planned` | `pekwaab-devops` |
| FAI-17 | Rollback target is a digest, never a floating tag | `planned` | `pekwaab-devops` |
| FAI-18 | Rollback of a stateful service also states whether the database is compatible; before 1.0.0 the answer is "recreate", after 1.0.0 it needs a migration review | `planned` | `pekwaab-devops` |
| FAI-19 | Alpha is deployed before beta; production only after 1.0 with its own approval | `planned` | `pekwaab-devops` |

## Offline and P2P

Offline behavior is a domain rule, not an infrastructure rule. Infrastructure only provides the
server side: durable, idempotent endpoints and deliverable map data.

| Capability | Server side | Client side | v0.0.1 | Status | Owner |
|---|---|---|---|---|---|
| Hazard report queue | idempotent `POST /v1/hazards`; gateway preserves `Idempotency-Key`; replays return the original hazard | queue with a key created at capture time, oldest-first, max 5 attempts | **in scope** | `planned` | `pekwaab-devops` |
| Cached coverage (route bbox + 3 km corridor) | none; the rule lives in each domain | caches map area, hazards and traffic; shows cached-data state | **in scope** | `planned` | `pekwaab-devops` |
| Map data for offline use | PMTiles/route packs in object storage behind a CORS/Range CDN | explicit download, size shown, resumable, clearable | **not in v0.0.1** (planned P1) | `planned` | `pekwaab-devops` |
| Route pack generation | tile/PMTiles pipeline per region, versioned | progressive download, rolling window | **not in v0.0.1** | `planned` | `pekwaab-devops` |
| P2P swarm signaling | `swarm` WebSocket rooms by geohash cell; no payload stored | WebRTC DataChannels, deterministic offerer, dedupe | **experimental in v0.0.1** (web only) | `planned` | `pekwaab-devops` |
| TURN relay | none (STUN only) | direct connections only; backend fallback | **not in v0.0.1**; needs an owner cost decision (Q2) | `planned` | `pekwaab-devops` |
| Backend as P2P seed/fallback | rust-libp2p seed is a later architecture decision (ADR 0004) | native libp2p is not started | **not in v0.0.1** | `planned` | `pekwaab-devops` |
| Signed hazard/traffic messages | signature verification would be a domain + adapter concern | device key storage | **not in v0.0.1**; open question Q3 | `planned` | `pekwaab-devops` |
| Cross-environment hazard propagation (alpha -> beta) | would need a shared relay or federation | - | **not in v0.0.1**; blocked test assertion in `docs/ACCEPTANCE_ALPHA.md` | `planned` | `pekwaab-devops` |

Explicitly out of scope for infrastructure in v0.0.1: TURN, federation, a message broker, a job queue,
multi-region, autoscaling, and any offline sync service beyond the idempotent hazard endpoint.

## Phased plan (aligned with Marco 1)

The milestones are the Waze-style ladder from `docs/claude/PROMPT_APP_GPS_ESTILO_WAZE.md`, adopted by
D2. **D8 changed the first slice:** Marco 1 uses a self-hosted PostGIS POI source from the start, so the
walking skeleton needs a local data plane (PostGIS + a small OSM import + a Rust POI service) even
though the client tests still use fakes.

| ID | Phase | Milestone content | Infrastructure needed | Status | Owner |
|---|---|---|---|---|---|
| PH-1 | **Phase 0 - skeleton** | Marco 1: fullscreen map, vehicle marker, recenter, day/night, POI layers, Settings for vehicles/units/POI visibility; fakes first | **Local only:** Bun workspace, Rust workspace, `spec/` fixtures, `bun run dev`, a dev tile source, and the **D8 POI data plane**: PostGIS + a small OSM extract + osm2pgsql + the Rust POI service, all in local compose. Unit tests still use `FakePoiProvider`; the real `PoiProvider` contract test runs against this seeded PostGIS. No alpha cluster, no OSRM/Nominatim, no object storage, no DNS yet. | `planned` | `pekwaab-devops` |
| PH-2 | Phase 1 - search and preview | Marco 2 (search, favorites, recents, autocomplete) and Marco 3 (route options, ETA bubbles, bottom card, Go) | Local compose adds `search` + `routing` services, OSRM and Nominatim with a **small** extract (one state). The PostGIS + POI service from PH-1 stays. CI stays ephemeral. Alpha still not required; no deploy. | `planned` | `pekwaab-devops` |
| PH-3 | Phase 2 - stops and navigation | Marco 4 (add/reorder/remove stops, recalculation) and Marco 5 (maneuver banner, lanes, ETA bar, follow polyline, off-route reroute) | First real deploy: alpha namespace, TLS, ingress, PWA hosting, gateway + trips + routing + search, SQLite for trips, external health probe, logs and the four-golden-signal dashboard. Beta is not needed yet. | `planned` | `pekwaab-devops` |
| PH-4 | Phase 3 - speed, voice, hazards | Marco 6 (speedometer, speed limit, speeding states), Marco 7 (voice, ducking), Marco 8 (report grid, "still there?", radar alert, faster route) | `hazards`, `traffic`, `swarm` (WebSocket path and timeouts), rate limits, idempotency end to end, hazard TTL retention, S1/S2 acceptance job in CI, alerting on gateway 5xx and downstream health. | `planned` | `pekwaab-devops` |
| PH-5 | Phase 4 - arrival and settings | Marco 9 (arrival, share ETA, planned trips, settings) | `kv` and `flags`, PostGIS data plane with the OSM import job, object storage buckets, backups + first restore drill, beta namespace, beta TLS, native build jobs and release artifacts. | `planned` | `pekwaab-devops` |
| PH-6 | Phase 5 - offline maps | PMTiles migration (ADR 0001/0003), route packs, offline library on all three clients | Tile/PMTiles generation pipeline, CDN with CORS/Range, `pekwaab-maps` versioning, egress budget, route-pack download UX evidence. | `planned` | `pekwaab-devops` |
| PH-7 | Phase 6 - 1.0 | Owner validates 1.0; production becomes real | Production namespace and hosts, persistent data, migration tooling introduced for the first time, production alerts/on-call, restore drill with measured RPO/RTO, capacity review, cost approval. | `planned` | `pekwaab-devops` |

Phase gates:

| ID | Gate | Status | Owner |
|---|---|---|---|
| PH-8 | No deploy before QA sign-off + S1 evidence + owner `approved` | `planned` | `pekwaab-devops` |
| PH-9 | No history/DB/OSM dump in git; artifacts and extracts go to object storage | `planned` | `pekwaab-devops` |
| PH-10 | No production data or spend before PH-7 approval | `planned` | `pekwaab-devops` |
| PH-11 | Plan status moves to `implemented` only with evidence in `docs/infra/EVIDENCE.md` | `planned` | `pekwaab-devops` |

## Open decisions for the owner

The architect converts these into decision cards; the DevOps role does not decide them alone. Each has
a recommendation and a default so work can continue.

### INF-1 - Share the reference data plane between alpha and beta?

**Why now:** it is the difference between ~120 GiB and ~240 GiB of disk and ~12 vs ~24 GiB of RAM, on a
two-node cluster.
**Options:** A. one `pekwaab-data` data plane shared by alpha and beta, separate owned databases.
B. duplicate the data plane per environment. C. data plane in alpha only; beta borrows it read-only.
**Recommendation:** **A**, because OSM/OSRM/Nominatim are derived reference data (A4) and owned data
still stays separate.
**Default:** A. **Impact:** ~120 GiB saved, one more shared failure domain.

### INF-2 - Enforce network policy with a policy-capable CNI?

**Why now:** the cluster's default CNI (flannel) silently ignores `NetworkPolicy`, so SEC-6 would be
declarative only.
**Options:** A. keep flannel, document the gap, revisit at 1.0. B. add Cilium/Calico now (a cluster
change with downtime risk). C. rely on namespace separation alone.
**Recommendation:** **A** for v0.0.1, with the gap recorded and revisited in PH-7.
**Default:** A. **Impact:** no cluster rework now; SEC-6 is a documented limitation, not a claim.

### INF-3 - Alpha deploy automation (open question Q6)

**Why now:** automatic alpha deploys need cluster credentials in CI; manual deploys keep the credential
on the owner's machine.
**Options:** A. manual, owner-run, until Marco 5. B. automatic on `main` with a health gate and
automatic rollback. C. automatic on tags only.
**Recommendation:** **A** until Marco 5 (PH-3), then B with the S1 gate.
**Default:** A. **Impact:** slower feedback, smaller blast radius.

## What must not happen

- No provisioning, no `kubectl`, no cloud call in this planning round.
- No manifests, compose files or workflow files until this plan is `approved` (RESET_PLAN deletes the
  legacy `deploy/` and rebuilds it from here).
- No business rule in a manifest, init container, import job, ingress rule or rate-limit policy.
- No migration, backfill or compatibility shim before 1.0.0.
- No secret in git, in a log line, or in a CI artifact.
- No public MEGA bucket; no `latest` tag; no deploy without a rollback digest.
- No production namespace, DNS or spend before the PH-7 packet.

## Approval

This document is planning only. To move it to `approved`:

```text
Approval packet INFRA-PLAN-001
Changed files:
- docs/infra/PLAN.md: infrastructure plan for local/CI/alpha/beta/production
Summary: environments, runtime, data, network, observability, security, capacity,
         failure/rollback, offline/P2P and the Marco 1 phased plan; every item is
         `planned` and owned by pekwaab-devops.
Checks: docs-only; no manifests, no provisioning, no cloud calls.
Please run: git add docs/infra/PLAN.md
Then reply with exactly: approved
```

After approval, DevOps implements rows in phase order, one coherent packet at a time (D6), and records
evidence in `docs/infra/EVIDENCE.md` before changing any row to `implemented`.
