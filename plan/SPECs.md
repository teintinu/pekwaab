# Pekwaab — SPECs

**Single document for product, features, plans and tests.**
Plan version: `0.0.1-plan.1` · Baseline: 2026-12-03 · Language: English
Identifiers, code names, commands and requirement IDs stay in English (repository convention).

> **This file is the source of truth.** It consolidates the vision, the scope, the decisions, the
> architecture, the features per milestone, the domain rules, the acceptance criteria, the test
> strategy, the acceptance and the delivery plan. The appendices (`GLOSSARY.md`, `DATA_MODEL.md`,
> `API.md`, `DESIGN_TOKENS.md`, `CONTRACT.md`, `assets/`) detail specific points and **cannot
> contradict** this document. In case of conflict, `SPECs.md` wins; the correction is made here first.

**Contents**

| § | Section | § | Section |
|---|---|---|---|
| [0](#0-how-to-use-this-plan) | How to use this plan | [7](#7-data-model) | Data model |
| [1](#1-product) | Product | [8](#8-api) | API |
| [2](#2-decisions-and-constraints) | Decisions and constraints | [9](#9-test-strategy) | Test strategy |
| [3](#3-target-architecture) | Target architecture | [10](#10-acceptance-and-evidence) | Acceptance and evidence |
| [4](#4-behavior-contract) | Behavior contract | [11](#11-delivery-plan) | Delivery plan |
| [5](#5-features-per-milestone) | Features per milestone | [12](#12-how-to-work) | How to work |
| [6](#6-cross-cutting-features) | Cross-cutting features | [13](#13-appendices) | Appendices |

---

## 0. How to use this plan

### 0.1 What it is for

This plan is the **single normative reference** for Pekwaab v0.0.1. It gathers product, features,
architecture, rules and tests into a self-contained document.

For each delivery, it answers:

1. **What** the product does and what it deliberately does not do.
2. **Why** each decision exists (traceable to `D<n>`, `R<n>` or `ADR`).
3. **How** the behavior is specified (domain rule + fixture + port contract).
4. **Where** the code lives (runtime, package, layer).
5. **How to prove** it is ready (tests per level + acceptance criteria + evidence).

### 0.2 Recommended reading order

| Order | Section | When to read |
|---:|---|---|
| 1 | §1 Product | before any scope decision |
| 2 | §2 Decisions and constraints | before proposing architecture or a feature |
| 3 | §3 Target architecture | before creating a package, crate or module |
| 4 | §4 Behavior contract | before writing a business rule |
| 5 | §5 Features per milestone | when planning and when implementing each milestone |
| 6 | §6 Cross-cutting features | when touching vehicle, money, offline, audio, data |
| 7 | §9 Test strategy | before opening the first PR |
| 8 | §10 Acceptance | before any deploy |
| 9 | §11 Delivery plan | to sequence the work |
| 10 | §12 How to work | branch rules, approval and DoD |

### 0.3 Normative appendices

| File | Content | How often it changes |
|---|---|---|
| [`GLOSSARY.md`](GLOSSARY.md) | vocabulary, canonical units, naming rules | rarely |
| [`DATA_MODEL.md`](DATA_MODEL.md) | entities, value objects, storage per runtime, offline/sync | together with the fixture |
| [`API.md`](API.md) | HTTP contract, error codes, headers | together with the DTO |
| [`DESIGN_TOKENS.md`](DESIGN_TOKENS.md) | day/night colors, typography, spacing, motion, icons | together with the UI |
| [`CONTRACT.md`](CONTRACT.md) | fixture format, complete rule registry, tolerances, runners, parity | together with the rule |
| [`assets/`](assets/) | logo, app icons and the semantic icon library | together with the brand/UI |

### 0.4 Identifier conventions

| Prefix | Meaning | Example | Note |
|---|---|---|---|
| `D<n>` | owner decision | `D7` | recorded in §2.1 |
| `ADR nnnn` | architecture decision that is hard to reverse | `ADR 0003` | §2.2 |
| `R<n>` | inherited and preserved product requirement | `R32` | §13.A |
| `M<n>-<AREA>-<NNN>` | ID of a **rule of Milestone n** | `M1-THEME-001` | **not** a medium scenario |
| `S<n>` / `M<n>` / `L<n>` | acceptance scenario (small/medium/large) | `S1`, `L1` | only `S1` enabled |
| `FX-...` | fixture | `FX-HAZ-004` | see `CONTRACT.md` |
| `F<nnn>` | work item | `F001` | linked to a milestone |
| `PH-<n>` | infrastructure phase | `PH-3` | §11.1 |
| `Q<n>` / `INF-<n>` / `O<n>` | open question | `Q1` | §2.4 |

> Permanent caution: `M1-THEME-001` is a **rule of Milestone 1**. `M1` alone is the **medium scenario
> 1**. When there is a risk of ambiguity, write "Milestone 1" and "scenario M1".

### 0.5 What this plan does NOT carry

- No product code: the implementation is built from this plan (§11.3).
- No database migration, backfill or compatibility shim (forbidden before 1.0.0).
- No real user data, private coordinate, secret or key.
- No dependency on a paid API, on Waze proprietary data or on an asset copied from a third party.

---

## 1. Product

### 1.1 Vision

Pekwaab is a **driving companion** for anyone who needs to answer, before and during the trip,
questions that an ordinary navigator ignores:

- can the vehicle complete the route with its current energy?
- where to charge or refuel, and how much it costs?
- what happens if the connection or the GPS disappears in the middle of the road?
- which hazards have other drivers already seen?
- is the experience the same on the phone and on the car screen?

Navigation apps optimize time. Pekwaab optimizes the **whole trip**: energy, cost, offline, community
and parity across platforms.

### 1.2 The promise

Before departure, Pekwaab reports **distance, duration, energy per source and approximate cost**.
During the trip, it gives **turn-by-turn guidance** that respects the vehicle and the data actually
available, keeps working when the connection or the GPS degrades, and warns about reported hazards.
On arrival, it ends navigation cleanly and returns to the map.

The promise only holds if the numbers are honest. **A missing price, exchange rate, speed limit or
GPS appears as `unknown`, never as zero, an invented estimate or live data.**

### 1.3 Differentiators

| Differentiator | What it means in the product |
|---|---|
| **Energy-aware** | Forecast and navigation per source: kWh for electricity, liters for liquids, kg for CNG. Consumption, altitude gain/loss, station price, regional average, connectors and current level enter the plan. Cost is displayed in the driver's reference currency. |
| **Offline first** | The route area is cached (route bbox + 3 km corridor) with hazards and traffic when available. Every screen shows the age of the cached data. Offline reports keep the idempotency key and are uploaded from oldest to newest. |
| **Community hazards** | Drivers report police, accident, pothole, road closure, speed camera and similar items; whoever is nearby receives an alert and can confirm or deny it. Pekwaab uses its own reports and open data — not the Waze private network. |
| **Native surfaces in the car** | Android Auto and CarPlay are first-class navigation surfaces, not a mirror of the phone. The behavior contract is shared; the platform chrome is not. |

### 1.4 Principles

1. **The vehicle is the planning unit.** Every plan starts from a vehicle profile: energy sources,
   consumption per source, current level and connectors. A plan that ignores the vehicle is not a
   Pekwaab plan.
2. **Unknown is a state.** A missing price, rate, GPS, limit or connection produces an explicit
   `unknown` or `cached`. The product never fabricates a zero, a limit or a live reading.
3. **Offline is a mode, not an error.** Losing the connection changes what is available, not whether
   the app works. The driver sees what is cached and for how long.
4. **Driver attention comes first.** Controls reachable with one hand, scannable text, no popup
   covers the maneuver banner, the speedometer or the limit. Typing happens before driving or by
   voice.
5. **Rules live in the domain, once per runtime.** A shared rule has a fixture in `spec/`; every
   runtime that implements it runs the same fixture. Drift is a failing test.
6. **Evidence over claim.** A milestone ends when the fixtures pass and the demo is recorded. A
   release ends when S1 passes and the owner validates the evidence.
7. **One product, three clients.** PWA, Android and iPhone share flows, labels, validations and
   empty/error states. The platform chrome may differ; the behavior does not.
8. **Alpha is disposable.** Until 1.0.0 the databases are disposable: change the schema directly,
   recreate the alpha data, do not write a migration.
9. **English in the repository, localized copy in the catalogs.** Identifiers, comments and
   technical documents in English; interface text only in each platform's catalogs.
10. **Open and own data.** Pekwaab consumes OSM and its own data. It neither scrapes nor resells a
    competitor's private data.

### 1.5 Reference personas

Personas are test archetypes, **not accounts**. They derive acceptance scenarios and demo scripts.

| Persona | Context | What it validates |
|---|---|---|
| **Ana — urban electric** | MG4, city and coast, battery at the end of the day | kWh forecast, charger search by connector, cost per kWh |
| **Carlos — flex-fuel on the highway** | Kwid 1.0 flex, long trip, sporadic station | consumption per source, shared tank, regional vs. station price |
| **Marina — corridor without signal** | long trip, 3G/roaming, unstable GPS | offline, report queue, cached data with timestamp |
| **Rui — passenger/second device** | shared ETA, not driving | share ETA, reading without location permission |

Scenarios S/M/L derive from these personas and are in §10.

### 1.6 Scope of v0.0.1

- **Minimal server (Rust)** behind a public gateway: federated identity, node directory, self-hosted
  SDP signaling, Cloudflare ICE STUN/TURN and **independent community services** always-on, each with
  its own Postgres/Redis.
- **First-class P2P**: hazards, traffic signals, traffic and shares travel over WebRTC data channels;
  the BE pods are durable peers, cover every region and also ingest external sources.
- **Static seed in read-only S3**: tiles, catalogs and assets; native reads directly and the PWA
  through a proxy; boot proves that the credential does not write.
- **Static P2P seed**: content-addressed objects are cached and redistributed by peers; S3 is
  origin/fallback. Hazard/traffic/traffic signal do not go to S3.
- **Mandatory login** (Google, Apple or Microsoft) for identity, node and P2P; only an authenticated
  node sees peers' `peer_ref`/IP. The S3 seed is public read and local mode remains account-free.
- **Three clients that are one product**: PWA (Bun + TypeScript), Android (Kotlin), iOS (Swift).
- **One behavior contract** (`spec/`) executed by every runtime in CI.
- **First-class offline**: reports queued at capture time; map/hazards cached with a timestamp; no
  stale data presented as live.
- **No migration before 1.0.0.**
- **One delivery ladder** in 9 vertical milestones, each with a fixture, a demo and evidence.

### 1.7 Out of scope

| Excluded | Why it waits |
|---|---|
| Feature HTTP APIs on the server (vehicle, route, forecast, stations, search, OBD-II, KV, flags) | product capabilities live in the client; hazard/traffic signal/traffic are served by the community pods over P2P, not over HTTP. |
| Social network: friends, chat, feed, ranking, avatar and points | not needed for the promise; the community surface is hazard report and alert. |
| Paid plans, subscription, advertising and sponsored place | no monetization in v0.0.1; the product does not sell attention. |
| Waze real-time traffic, proprietary data and scraped feeds | no license; it cannot be a dependency. |
| Automatic exchange rate update | the driver sets the rate manually; automatic refresh is a tracked `TODO` (R38). |
| Content fallback on the server when P2P fails | the server is not a feature proxy; with no peer, the client uses local/cached data. |
| Regions-of-interest API on the server | the regions are local; the server stores no interests/location. |
| Live OBD-II telemetry, trip history and dashboards | forecast and navigation work without telemetry; OBD-II comes later. |
| Fleet management, dispatch and multi-driver session | the product is one driver and one active vehicle per session. |
| Progressive generation of route packs and CDN | route-area cache is in scope; progressive packs are postponed (PH-6). |
| Conversation with a general assistant/LLM | voice is limited to navigation commands and search. |
| Migration, backfill and compatibility shim | alpha databases are disposable until 1.0.0. |

### 1.8 Success signals

v0.0.1 ends when **a driver can**: open Pekwaab, see the vehicle on a fullscreen map, plan an
energy-aware route, drive it with turn-by-turn guidance, receive hazard alerts and arrive — and repeat
the same flow on the web, on Android and on iPhone, with navigation on Android Auto and on CarPlay.
The S1 evidence proves the driven route and the GPS/speed comparison. The owner then validates 0.0.1
as 1.0.0.

Product metrics (not vanity metrics) for alpha:

| Signal | Alpha target | How to measure |
|---|---|---|
| Forecast with known vs. unknown cost | ≥ 80% of the S1–S4 routes with known cost | `forecast_unknown_total{source}` counter and `report.json` |
| Driven trip without leaving the route | ≤ 5% of off-route samples in S1 | `report.json` (`off_route_samples`) |
| Offline report completed | 100% of the reports with ≤ 5 attempts | queue log + reconciliation |
| Flow parity | 3/3 clients for each milestone flow | checklist in `docs/approvals/` |
| Accessibility | 100% of the targets ≥ 44×44 and accessible names | `ui-web` test + manual audit |

---

## 2. Decisions and constraints

### 2.1 Owner decisions (D1–D12)

| ID | Decision | Practical consequence |
|---|---|---|
| **D1** | **0.0.1 scope**: the product is Pekwaab 0.0.1 as defined in this plan; the domain is implemented from it. | The plan is the only reference. |
| **D2** | Follow the Waze-style milestones, guaranteeing the requirements. **Milestone 1** = fullscreen map, marker, recenter, day/night; already foresee POIs and Settings with vehicles, units and POI visibility. | The first slice is not "just the map": it includes the POI contract and Settings. |
| **D3** | Rules synchronized between PWA/Android/iPhone; native code per platform; **Bun workspace** for the web; domain with unit tests and fake adapters; UI with properties = inputs/displayed values and methods = UI actions; domain names are business names. | One domain per runtime, shared fixtures, no UI term in the domain. |
| **D4** | **No Bun API.** Minimal server in **Rust** (auth/directory/signaling). The backend does not run WASM. | `backend/` Rust; `packages/` PWA only; no shared WASM domain. |
| **D5** | **Spec + fixtures; native domain per platform.** | `spec/` is the contract; each runtime implements and runs the same fixtures; drift fails CI. |
| **D6** | **Coherent approval package**: one package per coherent change (docs, red tests, green implementation, deploy), with every path listed; the owner does the staging. | No commit without the exact token `approved`. |
| **D7** | **MapLibre GL JS + vector tiles** in the PWA. | Map behind `MapPort`; day/night are vector styles; PMTiles offline. |
| **D8** | **POI in the client since Milestone 1**, with a local/offline extract; **PostGIS does not serve POI**. | Milestone 1 uses `PoiProvider` + fake + a small extract; the server does not serve a POI catalog. |
| **D9** | **Prototype gate**: requirements creates a disposable PWA prototype + Playwright tests per feature, before the programmers; then the programmers implement PWA + Android + iOS + backend. | `prototype` and `prototype-approved` states on the board; the prototype never enters `apps/web`. |
| **D10** | Vehicle form with an **explicit Save + validation + toast**. | Errors in the form; deletion still has a separate confirmation. |
| **D11** | POI layer visibility **in the map sheet and in Settings, a single persisted state**. | A single `PoiVisibility`; two views. |
| **D12** | **Auto / Day / Night** theme. | `map_theme` is a three-value enum; the automatic rule is the default. |
| **D13** | **Mandatory login** with Google, Apple or Microsoft for identity, node, rendezvous and signaling. The S3 seed is public read; local mode uses seed/cache. | OIDC + session; the account is the only identity the server knows. |
| **D14** | **P2P WebRTC is the main transport; the BE is a set of independent always-on services.** The BE gathers gateway/auth/directory/signaling/turn/seed/admin and the hazard/traffic/traffic_signal pods; there is no feature HTTP API. | Data channels with STUN/TURN; each pod is a peer and persists in its own store. |
| **D15** | **Account anonymity:** rotating `peer_ref` and session key; IP visible only on a direct connection; Cloudflare TURN hides the peer IP. The server is the only one that links account↔node. | Peers never see account, e-mail, name, provider or `node_id`; they see a direct IP or the relay. |
| **D16** | **Feature providers in the client.** Tiles, route, search and POI are client adapters (public/licensed provider or local data); the server neither proxies nor stores. | Key restricted per platform; license/attribution in the client; PostGIS only for community; no OSRM on the server. |
| **D17** | **Static seed in read-only S3.** Tiles, catalogs and assets stay in S3 buckets; native reads directly with a read-only key, the PWA reads through the server proxy. | Boot proves that the credential does not write; if it writes, the server does not start. |
| **D18** | **Regions of interest are local.** The client computes the cells and queries the rendezvous; the server stores no interests. | No regions API; cross-device sync is optional P2P. |
| **D19** | **The static seed also travels over P2P.** S3 is origin/fallback; clients cache and serve hash-verified blobs. | Reduces MEGA egress; P2P-first; serving is opt-in outside Wi-Fi. |
| **D20** | **Independent community services.** `hazard`, `traffic` and `traffic_signal` are always-on pods, each with its own Postgres/Redis; they are **just more nodes** in the network. | No shared database and no replication; clients ask any peer for a snapshot/delta, with no leader. |
| **D24** | **Database-per-service.** No service reads the other's store; traffic signal uses Postgres for the catalog (URL/point/timing) and Redis only for the current state. | Independent pods; if one goes down, the P2P cache covers the window and there is no data failover. |
| **D25** | **Global pod coverage.** Each pod covers every `cell` of its `topic`; the set covers every `topic`; `radius_m`/`priority` are query/ordering, not partitions. | No pod is limited to one region; the rendezvous returns it for any cell of its topic. |
| **D26** | **External source ingestion.** Each responsible pod downloads/updates, validates, normalizes and writes to its own DB or to S3 + object index; then it distributes over WebRTC. | S3 write separate from read; a failure keeps the last valid version and marks it `stale`. |
| **D21** | **Authenticated access and enumeration defense.** Only an authenticated node sees `peer_ref`/IP; a repeated invalid `peer_ref` gets exponential backoff and a 24 h IP ban. | No anonymous discovery; ban by IP HMAC, with admin revocation. |
| **D22** | **Self-hosted SDP; ICE on Cloudflare.** Offer/answer and candidates go through the own `signal`; Cloudflare only provides STUN/TURN. | Cloudflare does not see SDP and does not operate the signaling. |
| **D23** | **IPv6-first.** The client prioritizes IPv6 candidates/pairs; IPv4 and TURN are fallback. | Without IPv6, it falls back to IPv4 without failing; metrics per family. |

### 2.2 ADRs

| ADR | Decision | Status in the plan |
|---|---|---|
| `0001` | Offline basemap: own vector map/PMTiles; pre-downloaded OSM raster does not go to production (tile usage policy). | accepted; implementation in PH-6 |
| `0002` | P2P swarm for traffic/hazards: signaling + domain policy; no payload stored on the server. | accepted; direct connection; **in scope in v0.0.1** |
| `0003` | Offline route packs: `X km` corridor, progressive download, graduated detail, moving window over PMTiles. | proposed; implementation in PH-6 |
| `0004` | **WebRTC** P2P with the server as an always-on seed; Cloudflare STUN/TURN, direct first. | accepted |
| `0005` | Tolls and prices on the route: own database, editable by the community, optional paid adapters. | proposed; **out of v0.0.1** |
| `0006` | Route session: main route + active sub-route, ordered stops, alternatives, recalculation 3 min / 3 h. | accepted; implementation in Milestones 4–5 |
| `0007` | Alpha simulator with "advance time" (+1 h), stopping at a stop/destination/traffic control. | accepted; alpha only |

### 2.3 Non-negotiable technical constraints

1. **Pure domain.** No import of a framework, database, HTTP, DOM, platform or UI package in a
   domain. Rust: only `thiserror` (+ std). TS: `lib: ["ES2022"]`, without `DOM`.
2. **No rule in a component, hook, HTTP handler, SQL, manifest or import job.**
3. **No migration/backfill/shim before 1.0.0.** `CREATE TABLE IF NOT EXISTS` + schema fingerprint;
   divergence recreates the alpha store.
4. **No interface text in the code.** Only localization catalogs; a missing key fails the build.
5. **No raw coordinate in the normal UI.** Everything by name (place, address, saved, vehicle,
   station); a coordinate only on an explicit debug/simulator surface.
6. **No invented number.** Missing price/rate/limit/GPS = `unknown`; cache = `cached` with a
   timestamp.
7. **No mixing.** Energy sources do not add up; currencies do not add up; canonical units inside,
   display only at the edge.
8. **No secret in the repository, the log or the CI artifact.** A provider without its variable stays
   disabled.
9. **Determinism in tests.** No wall clock, network, randomness or implicit locale; time, IDs and
   permissions are explicit inputs.
10. **Language.** Identifiers/comments/technical docs in English; user text in the catalogs. The
    intentional exception is the speech recognition vocabulary (localized phrases are data, not an
    ID).
11. **No account identity on the P2P wire.** The envelope has only `peer_ref`, session key and
    signature; no e-mail, name, provider, `account_id` or `node_id`.
12. **Cloudflare STUN/TURN.** The client uses `host`/`srflx` and, when needed, `relay`; the server
    does not discard candidates. On a direct connection the peer sees the IP; on TURN, it sees the
    relay.

### 2.4 Open questions (with a default to avoid blocking)

| ID | Question | Default | Reversal cost |
|---|---|---|---|
| `Q1` | Is P2P the default transport for community content? | **yes** (D14); local mode without an account when offline | local toggle |
| `Q3` | Envelope signing key? | **Ed25519 per node**, rotated with `peer_ref` | key storage + recovery |
| `Q4` | Demo amenity list until there is an own extract? | **no** — local provider/extract in the client | already decided (D8/D16) |
| `Q5` | Offline manager on Android/iOS before PMTiles? | **yes**, list/removal first | storage adapter |
| `Q6` | Automatic alpha deploy on every push? | **manual** until Milestone 5; automatic afterwards with an S1 gate | runner + credential |
| `Q7` | WebRTC data channels or libp2p? | **WebRTC** (D14) | rewrite the transport |
| `Q8` | Toll categories? | **captured in the vehicle registration**; currency follows the country | price table |
| `A1` | `spec/` at the root or in `packages/spec`? | **root** `spec/` | move + 4 runners |
| `A2` | One adapters/services crate with modules, or one per item? | **one of each with modules** | mechanical split |
| `A3` | iOS persistence: SwiftData or JSON behind `StoragePort`? | **JSON + in-memory index** | swap one adapter |
| `A4` | `signal`/`directory` services in v0.0.1? | **yes**, part of the minimal server | one service + adapters |
| `A5` | KPI/admin panel in the backend or an internal tool? | **separate internal tool** | remove one service |
| `INF-1` | Do alpha and beta share the reference data plane? | **yes**, separate own databases | duplicate the data plane |
| `INF-2` | `NetworkPolicy` enforcement with a capable CNI? | **no** in v0.0.1; document the gap | swap the CNI (downtime) |
| `O4` | Orientation in Milestone 1? | **portrait only**, parity note | support landscape |
| `O5` | Where does POI visibility live in Settings? | **own tab "Map and POI"** | move the panel |
| `O6` | How to present a denied permission? | **bottom card + top bar, no modal** | redesign the state |

Any owner answer enters §2.1 (if it is a product decision) or §2.2 (if it is an ADR), with the date
and the owner's words, before the implementation changes.

---

## 3. Target architecture

### 3.1 Four runtimes and one contract

| Runtime | Language | Domain package | Surface | Artifact | Domain test |
|---|---|---|---|---|---|
| Web/PWA | TypeScript strict | `packages/domain` | `packages/ui-domain` + `packages/ui-web` + `apps/web` | static bundle on CDN | `bun test` |
| Android | Kotlin | `native/android/domain` | `native/android/app` + Android Auto | APK/AAB | JUnit |
| iOS | Swift | `native/ios/Domain` | `native/ios/App` + CarPlay | archive/TestFlight | XCTest |
| Server | Rust stable | `backend/crates/domain` (auth, peer policy, community, ingest, seed) | `backend/crates/services` (auth, directory, signaling, turn, hazard, traffic, traffic_signal, ingest, seed) | image per role | `cargo test` |
| Contract | JSON + Gherkin | — | `spec/` | none (data) | all run |

**One product** means shared behavior, **not shared code**. No runtime imports another's domain.
Synchronization is behavioral: the same fixtures produce the same values everywhere.

### 3.2 Dependency rule

```text
backend                                    PWA
┌──────────────────┐              ┌──────────────────────────┐
│ app (binary)     │              │ apps/web  (wiring)       │
│  services (axum) │              │  ui-web   (React, DOM)   │
│   adapters (I/O) │              │   adapters-web (browser) │
│    domain (pure) │◄─ ports ──    │    ui-domain (state)     │
└──────────────────┘              │     domain (pure)        │
                                  └──────────────────────────┘
            Android / iOS
      views ── ui-domain ── domain (pure)
                 ▲
           ports implemented by platform adapters
```

Arrows point **inward**. The domain has no outgoing edge to an adapter, framework, database, UI or platform.
Ports are declared by the domain and implemented outward — that inversion is what allows swapping and faking
adapters.

| From | May depend on | May not depend on |
|---|---|---|
| `backend/crates/domain` | `thiserror` + std | axum, tokio, sqlx, reqwest, serde, adapter/service/app |
| `backend/crates/adapters` | domain, sqlx/reqwest/parsers, tokio | services, app |
| `backend/crates/services` | domain, axum, tower, serde | sqlx, reqwest, adapter module |
| `backend/crates/app` | all of the above | — |
| `packages/domain` | nothing from the workspace | React, DOM/Node, fetch, IndexedDB, `Date`, `Math.random`, adapters |
| `packages/adapters-fake` | domain | React, UI packages |
| `packages/adapters-web` | domain | React, ui-domain, ui-web |
| `packages/ui-domain` | domain | React, DOM, real adapters |
| `packages/ui-web` | ui-domain, domain (types only) | adapter implementation in the import; ports come through context |
| `apps/web` | all of the above | another app |
| `native/*/domain` | platform base libraries | UI frameworks, app module |

**How it is enforced:** dependency test in Rust + `cargo tree`; `tsconfig` without `DOM` + ESLint
`no-restricted-imports`/`no-restricted-globals` + dependency-cruiser; Gradle module boundary + an
ArchUnit/detekt-style test; SwiftPM target graph. Failure = red build.

### 3.3 Adapter-first construction

Every capability, in every runtime, is built in this order. A step does not start before the previous one
exists:

1. **Port** with a doc comment: inputs, outputs, units, errors, invariants, ordering.
2. **Fake + contract test** deterministic (manual clock, sequential IDs). The test is written once and invoked
   by the fake and by the real adapter.
3. **Use case** depending only on the port.
4. **Real adapter** passing the same contract test.
5. **UI/transport** calling the use case; no rules.

No use case without a port and a fake. No real adapter without a contract test. No UI state without a UI port
and a fake. This keeps the product testable without a database, screen, network or driver.

### 3.4 Target repository structure

```text
pekwaab/
├─ backend/
│  ├─ Cargo.toml                  [workspace] resolver = "2"
│  ├─ rust-toolchain.toml
│  └─ crates/
│     ├─ domain/                  entities, value objects, use cases, ports, policies, errors
│     ├─ adapters/                oidc, postgres/postgis, redis, s3, s3-writer, source-http, cloudflare-turn, webrtc, clock, ids
│     ├─ services/                gateway, auth, directory, signaling, turn, hazard, traffic, traffic_signal, ingest, seed, admin, http
│     └─ app/                     main.rs, config.rs, wiring.rs, role.rs
├─ packages/
│  ├─ domain/                     @pekwaab/domain
│  ├─ adapters-fake/              @pekwaab/adapters-fake
│  ├─ adapters-web/               @pekwaab/adapters-web
│  ├─ ui-domain/                  @pekwaab/ui-domain
│  └─ ui-web/                     @pekwaab/ui-web
├─ apps/web/                      @pekwaab/web (shell, SW, manifest)
├─ native/
│  ├─ android/                    domain (Kotlin) + app + Android Auto
│  └─ ios/                        Domain (Swift) + App + CarPlay
├─ spec/
│  ├─ behavior/                   requirements.md, rules.json, fixture.schema.json, tolerance.md
│  ├─ fixtures/                   shared/, client/, server/
│  ├─ scenarios/                  Gherkin for the visible flows
│  └─ tools/                      lint.ts, verify.ts
├─ docs/                          product, architecture, UX, infra, approvals
├─ assets/                        icons and static data
├─ brand/                         brand
├─ .agents/                       role skills
├─ prototypes/                    disposable prototypes (D9)
└─ artifacts/                     test/acceptance evidence (git-ignored)
```

### 3.5 Trust boundaries

| ID | Boundary | What crosses | Control |
|---|---|---|---|
| TB1 | Device | input, GPS, clock, storage | client input is untrusted; GPS/heading/speed are advisory; local clock only as `captured_at_ms`; the server stamps its own time. |
| TB2 | Public edge | JSON/WS over TLS | only the gateway is exposed; CORS/Origin restricted; size/rate limit; the OIDC session is the credential; HttpOnly cookie + CSRF or Bearer. |
| TB3 | Internal services | JSON HTTP in the cluster | no internal service is published; a downstream error preserves status; a transport error becomes `502`. |
| TB4 | Third-party providers | OIDC (Google/Apple/Microsoft), Cloudflare STUN/TURN | validate `iss`/`aud`/`exp`/`nonce`; never trust e-mail; Cloudflare only ICE, never SDP; ephemeral credential; error becomes `502`/`503` without payload. |
| TB5 | Peer (P2P) | SDP + data channels + signed envelopes | `peer_ref`/session key and IP (IPv6/IPv4 direct) or TURN relay; verify Ed25519 and shape; local block by peer. |
| TB6 | Admin | abuse, revocation, health | `x-admin-token`, internal DNS; admin routes do not go through the gateway; no feature content. |
| TB7 | Secrets | provider credentials | environment variable only; no secret in code/fixture/image/log; a provider without a variable stays disabled. |
| TB8 | S3 seed | static (tiles/catalog/assets) | **read-only** credential; boot proves it does not write; proxy only `GET`/`HEAD`; key never in the browser; no community data. |
| TB9 | Community pods | envelopes + own store | each pod validates Ed25519/rule before writing; dedupe `(key,id)`; TTL; no account in the payload; no cross-database reads. |
| TB10 | External sources | provider HTTP/file | download with timeout/limit; validate schema/license; never execute content; failure keeps the last valid version. |

### 3.6 Configuration

Selection per environment; absence means **feature disabled** or a deterministic demo adapter, and the reply
says so (demo route, demo places) instead of faking road data.

| Variable | Role | Absent |
|---|---|---|
| `PEKWAAB_ROLE` | `gateway`, `auth`, `directory`, `signaling`, `turn`, `hazard`, `traffic`, `traffic_signal`, `ingest`, `seed`, `all` | `all` |
| `PORT` / `*_PORT` | port of one role | 8080–8089 |
| `AUTH_DATABASE_URL` | accounts/sessions | auth does not start |
| `DIRECTORY_REDIS_URL` | nodes/presence | directory does not start |
| `SIGNALING_REDIS_URL` | signaling presence | signaling does not start |
| `HAZARD_DATABASE_URL` / `HAZARD_REDIS_URL` | hazard pod store | pod does not start |
| `TRAFFIC_DATABASE_URL` / `TRAFFIC_REDIS_URL` | traffic pod store | pod does not start |
| `TRAFFIC_SIGNAL_DATABASE_URL` / `TRAFFIC_SIGNAL_REDIS_URL` | catalog (PG) + state (Redis) | pod does not start |
| `SOURCE_*` / `INGEST_INTERVAL_S` | external sources and periodicity | ingestion disabled |
| `S3_WRITE_*` | object publisher (ingestion) | S3 write disabled |
| `SEED_INDEX_DATABASE_URL` | seed object index | seed/proxy without an index |
| `SERVICE_TOKEN` | authenticates community pods as a service | pod does not start |
| `ABUSE_REDIS_URL` | rate limit/ban | in-memory fallback (alpha) |
| `OIDC_GOOGLE_CLIENT_ID` / `_SECRET` | Google login | provider disabled |
| `OIDC_APPLE_*` | Apple login (team/key/private key) | provider disabled |
| `OIDC_MICROSOFT_*` | Microsoft login | provider disabled |
| `SESSION_SECRET` | session hash/rotation | startup fails |
| `PEER_REF_SECRET` | HMAC of `peer_ref` | startup fails |
| `IP_HASH_SECRET` | HMAC of the IP in the ban | startup fails |
| `ABUSE_WINDOW_S` / `ABUSE_BAN_THRESHOLD` / `ABUSE_BAN_TTL_S` | 600 s / 5 / 86400 s | safe default |
| `CLOUDFLARE_TURN_KEY_ID` / `_API_TOKEN` | Cloudflare TURN credential | login/node still work; TURN disabled |
| `IPV6_FIRST` / `ICE_CANDIDATE_POLICY` | `true` / `ipv6-first`; IPv4 fallback | default |
| `TURN_TTL_S` / `TURN_CACHE_SKEW_S` | TTL and margin (600/60) | default |
| `ALLOWED_ORIGINS` | CORS/WS | no origin (fail closed) |
| `S3_ENDPOINT` / `S3_REGION` | S3-compatible endpoint | seed disabled |
| `S3_READONLY_ACCESS_KEY` / `_SECRET` | read-only credential | seed disabled |
| `S3_DATASETS` | `dataset=bucket` map (tiles/catalog/assets) | proxy responds `503` |
| `S3_PROBE_OBJECT` | object for boot | startup fails |
| `RUST_LOG` | filter | `info` |

Startup fails fast and names the path/variable when a store does not open. It never falls back to memory after
an invalid configuration, because that would silently lose state. Shutdown: stops accepting, drains in-flight
requests, flushes the WAL, exits non-zero if a listener did not come up.

### 3.7 Observability

| Signal | Form | Rule |
|---|---|---|
| Logs | JSON: `ts`, `level`, `service`, `version`, `request_id`, `event`, fields | no P2P/SDP payload, no token, no cookie, no e-mail/name, no full IP; pseudonymous `account_id` |
| Traces | one span per request, a child per port call, provider as an attribute | OIDC/ICE latency separable from the domain |
| Metrics | `http_requests_total{route,status}`, `nodes_online`, `signals_relayed_total{outcome}`, `p2p_ice_failures_total`, `auth_failures_total{provider}`, `invalid_peer_ref_total`, `ip_bans_total`, `community_snapshot_p2p_total`, `community_snapshot_be_total`, `turn_credentials_total`, `ice_selected_pair_family_total{family}` | product signal: connected peers and active sessions, not content |
| Health | `GET /health` → `{"status","version"}`; optional `services` map on the gateway | readiness = port open and stores open |
| Acceptance | `artifacts/S1/*` | evidence before any deploy |

### 3.8 Failure and degradation

| Failure | Detected by | Behavior | Driver sees |
|---|---|---|---|
| No network | `NetworkPort`, request error | serves local cache; P2P queue waits; no server fallback | offline badge + "cached data" |
| No session | `AuthPort` | local mode (map, vehicle, settings); does not become a node, does not discover peers | "sign in to connect" |
| OIDC provider down | 5xx/timeout on login | existing session continues; new login `502 provider_error` | "could not sign in now" |
| Signaling down | WS closed | existing data channels survive; no new peers | "no new peers" |
| NAT/firewall blocks ICE | `peer_unreachable` timeout | tries Cloudflare TURN; if that fails, tries another peer/cache | "could not connect" |
| TURN unavailable | `503 turn_unavailable` | direct IPv6/IPv4 continues; local cache; retry | "limited secure connection" |
| IPv6 unavailable | ICE without an IPv6 candidate | prefers IPv4; TURN as fallback; no fatal error | silent |
| Peer left | `peer_unavailable` | tries another peer in the cell; otherwise local | silent / "peer unavailable" |
| Node expired | `410 node_expired` | recreates the node and resigns | silent |
| Rate limit | `429` + `Retry-After` | exponential backoff | silent; diagnostics |
| Invalid `peer_ref` | attempt on `to`/epoch/cell | 429 with backoff 1,2,4,8,16 s; 5 in 10 min → 403 `ip_banned` for 24 h | generic |
| IP banned | `ban:ip:<hmac>` in Redis | 403 `ip_banned` + `retry_after_s`; admin revokes | generic |
| Account revoked | `401` | clears the session, returns to local mode | "session ended" |
| Invalid envelope | signature/shape | discards and records a local metric | nothing changes |
| Duplicate envelope | `(key,id)` | ignores | nothing changes |
| GPS without fix | `GeolocationPort` timeout | keeps the last position, marks stale | "waiting for GPS" |
| S3 unavailable | S3 adapter error | proxy `502/503 seed_unavailable`; native uses cache | "seed unavailable" |
| S3 credential writes | boot `PutObject`/`DeleteObject` accepted | aborts with `s3_not_read_only`; does not start | operational error |
| Missing seed object | `404` from S3 | proxy `404`; client treats it as absent | empty state |
| Pod store unavailable | DB/Redis adapter error | the pod stops serving; the other peers and the cache continue | "community unavailable" |
| External source down | provider timeout/5xx | keeps the last valid version, marks `stale` and backs off | "data may be delayed" |
| Invalid ingestion | schema/limit/license | rejects the whole batch, logs and keeps the previous one | nothing changes |
| Pod down | heartbeat/health | rendezvous does not advertise it; the other peers/cache take over | "no new data" |
| Missing native S3 key | build config | native uses cache/PWA proxy; no writes | "seed offline" |

Degradation is explicit and typed. A domain never returns a fabricated zero, an empty success or a silently
limited value.

## 4. Behavior contract

### 4.1 What is shared

`spec/` is the **source of truth for behavior**, not a runtime. The runtimes in scope implement the rule in
their own domain and run the same fixture. There is no shared runtime library.

```text
spec/behavior/requirements.md      what the product must do (REQ-*)
spec/behavior/rules.json           registry: scope, authority, binding per runtime
spec/behavior/fixture.schema.json  schema of every fixture
spec/behavior/tolerance.md         float rounding and comparison
spec/fixtures/{shared,community,client,server}/<rule>/<case>.json
spec/scenarios/*.feature           Gherkin for the visible flows
spec/tools/{lint,verify}.ts        lint and orchestrator (no network, no product dependency)
```

The complete registry, the schema, the tolerances and the report format are in
[`CONTRACT.md`](CONTRACT.md). It is normative and must be read before writing any rule.

### 4.2 Scope and authority

| Scope | Who implements | Who does **not** implement |
|---|---|---|
| `shared` | the three clients | product rule that must be identical on PWA/Android/iOS |
| `community` | community pods + three clients | hazard/traffic signal/traffic persisted and served |
| `client` | PWA, Android, iOS | backend does not reimplement |
| `server` | Rust only | auth, node, rendezvous and signaling; clients consume the API |

Possible authorities: `shared-rule`, `server-rule`, `display-rule`. The dividing line: **catalog, route and
POI rule belongs to the client; hazard/traffic signal/traffic runs in the community pods and in the clients;
identity, node, discovery and signaling rule belongs to the server. The server has no feature HTTP API.**

### 4.3 Addition rule (mandatory)

1. Write `REQ-<AREA>-<NNN>` in `spec/behavior/requirements.md` (one sentence + required ports).
2. Register it in `spec/behavior/rules.json` with `scope`, `authority` and `bindings`.
3. Write fixtures: one happy path, one edge case (absent/zero/limit) and, when the rule fails, an error case.
4. Add a Gherkin scenario if the rule is visible to the driver.
5. Implement in the TypeScript domain with a unit test per fake; run `bun run spec:ts` and `spec:lint`.
6. **Stop for approval** of the spec + domain package (diff + red/green evidence).
7. After approval, implement in Kotlin, Swift and (for `shared`/`server`) Rust; add bindings.
8. Wire the UI: command in `ui-domain` + port method if needed. The UI action is translated **once**.
9. Prove parity: `bun run spec:verify`, attach `artifacts/spec/verify.json`, walk the §4.5 checklist.

### 4.4 Drift and CI

- **No silent skip**: a runtime that does not report a fixture in its scope fails the gate.
- **No missing binding**: `spec:lint` checks the file and the declared symbol; a stub that throws is `error`.
- **No scope smuggling**: a `server` fixture cannot have a client binding.
- **No fixture mutation in the same commit as the implementation** without an approval package visible to the
  owner.
- **Determinism**: `now_ms`, IDs and permissions are inputs; a runner that reads the clock/network is
  fixed, not rerun.
- **The matrix is the evidence**: `verify.json` + a PR comment attached to the QA report.

`bun run spec:verify` runs `spec:lint`, each runner and merges the reports into `artifacts/spec/verify.json`.
A pre-push hook runs the same command; the real gate is CI.

### 4.5 Parity and exceptions

Mandatory checklist before declaring a cross-platform change ready (full version in `CONTRACT.md`):

- [ ] Rule registered with the correct scope/authority; fixtures valid against the schema.
- [ ] Every runtime in scope reports `pass`; no `missing`/`error`.
- [ ] Cases include an edge and, when applicable, an error.
- [ ] Money compared as an integer; no float equality on money.
- [ ] Floats within tolerance; no tolerance widened locally.
- [ ] Ordering and tie-break identical (queue, alerts, stops).
- [ ] `unknown` has the same shape (null cost, `price_source: "unknown"`), never zero.
- [ ] The same validation produces the same message **key** and the same field path.
- [ ] Canonical units inside; display conversion only at the edge.
- [ ] Requirement ID in the comment/test that implements it.
- [ ] Screen, labels and empty/error/offline/permission states in the three clients.
- [ ] i18n keys in all locales; no literal copy.
- [ ] UI action maps to the same business command in the three clients.
- [ ] Android Auto/CarPlay expose the equivalent surface or there is a registered exception.
- [ ] Offline identical: queue order, attempt cap, cache range.
- [ ] Telemetry and permissions degrade to the same documented states.
- [ ] Day/night, reduced motion and accessibility minimums in all.
- [ ] Acceptance scenario re-run when the driven flow changes.
- [ ] `bun run spec:verify` and per-runtime gates green, with evidence attached.
- [ ] Owner approved the spec + domain package before adapters and UI.

**Accepted platform exceptions** (anything else is drift):

| ID | Platform | Real constraint | Permitted difference | Still mandatory |
|---|---|---|---|---|
| `PX-1` | Android Auto | template forbids map overlay and free list | hazard list limited to the template; no layer toggle in the car | same alerts, order and voice |
| `PX-2` | CarPlay | no free typing while moving | destination by list, recents, saved or voice | same results and validation |
| `PX-3` | Web | no background location with the tab closed | guidance pauses; no fake keep-alive | "guidance paused" state |
| `PX-4` | Web | speech recognition varies per browser | `speechAvailable: false` shows a text/list path | same resolution after the text |
| `PX-5` | iOS | background execution limits | position may be sparse | stale marked, never live |
| `PX-6` | All | OBD-II hardware may be missing | port reports `unsupported` | manual level entry always available |

### 4.6 Prototype is not a runtime (D9)

The requirements prototype:

- lives in `prototypes/<work-id>/`, **never** enters `apps/web`;
- is not the fourth implementation of the behavior and receives no binding in `spec/`;
- validates interaction, states and criteria before coding;
- produces Playwright tests that become the UI contract for PWA, Android and iOS.

If the prototype reveals a rule change, the rule goes back to the spec + fixture + approval cycle. The
prototype never becomes the source of truth.

---

## 5. Features per milestone

The nine milestones are **vertical slices**, not phases of a big design. Each one follows the same delivery
cycle (§11.2) and the same definition of done (§12.4).

### 5.1 Milestone 1 — Map and position

**Goal.** Prove that the new tree renders the map, follows a scripted position, switches theme and
persists the settings that the following milestones depend on. It does **not** include search, route or
navigation.

**Prerequisites.** Ports + fakes; real `PoiProvider` reading a local extract/provider (D8/D16); Settings with
vehicles/units/POI; auto/day/night theme (D12); visibility on the map and in Settings (D11).

#### Features

| ID | Feature | Delivery |
|---|---|---|
| `F1-01` | Fullscreen map | map fills the viewport, no title bar, respects safe areas; camera keeps center/zoom/bearing; pan, pinch, rotation and reset north |
| `F1-02` | Vehicle marker | active vehicle icon, heading, accuracy circle; comes from `LocationPort`, never a direct GPS call; interpolates between readings; no fix = hidden/grey |
| `F1-03` | Recenter | appears only after pan; returns to the vehicle and resumes follow; no-op if already following; reduced motion = instant transition |
| `F1-04` | Day/night | follows local sunset; Auto/Day/Night choice; swaps tokens, not layout; transition respects reduced motion |
| `F1-05` | POI layers | category registry (station, charger, parking, food, traffic signal, hazard…), toggle per category; only enabled layers draw; empty ≠ error |
| `F1-06` | POI source | real `PoiProvider` reads a local extract/provider on the client; fake in tests; the server does not serve POI |
| `F1-07` | Settings — General | language (first step), distance and consumption units, reference currency, theme, offline corridor |
| `F1-08` | Settings — Vehicles | list, select active, add, edit, remove; explicit Save + validation + toast (D10) |
| `F1-09` | Settings — Map and POI | one row per category with a toggle; same state as the map sheet (D11) |
| `F1-10` | Location permission | explanatory pre-prompt, recoverable denial, "open settings", never a disabled button without explanation |
| `F1-11` | Degraded states | waiting for GPS, offline, stale layer, storage full — all with a bar and timestamp |
| `F1-12` | Base accessibility | targets ≥ 44×44, visible focus, accessible name, day/night contrast, focus order |

#### Behavior and states

Milestone 1 state machine (detail in `CONTRACT.md` §7):

```text
BOOT
 ├─ permission granted ─────────────────────────► HOME_READY
 ├─ permission undetermined ─► PERMISSION_EXPLAIN ─► OS_PERMISSION ─grant─► HOME_READY
 │                                                └─deny──► HOME_NO_PERMISSION
 └─ permission denied ───────────────────────────► HOME_NO_PERMISSION ─► PERMISSION_RECOVERY ─► HOME_READY
```

On top of `HOME_READY` there are **orthogonal flags** (not new screens): `position` (fresh/stale/none),
`network` (online/offline), `theme` (day/night), `garage` (empty/active), `layers`, `camera`
(following/free). Possible overlays: `LAYERS_SHEET`, `VEHICLE_PICKER`, `SETTINGS_SHEET` (sheets
`GENERAL`, `VEHICLES`, `VEHICLE_EDIT`, `POI_VISIBILITY`), `PERMISSION_SHEET`, `CONFIRM`.

Invariants (hold in every state):

1. At most **one active vehicle**, or none. Removing the active one picks a replacement in the same transaction.
2. Position freshness is explicit; nothing renders stale as live.
3. The map is never blocked; no overlay removes pan, zoom or recenter.
4. A preference persists on change; only forms (vehicle, language) have an explicit commit.
5. Unit is display; the canonical value is stored.
6. A hidden layer remains known; re-enabling restores exactly the previous state.
7. Every degraded mode is recoverable without a restart.
8. Theme is derived; `AUTO` resolves at render, `DAY`/`NIGHT` are overrides.
9. No transition depends on a toast or animation finishing.
10. "Back" has a defined meaning in every state; a destructive action never happens with a single back.

Mandatory screen states (all designed, not improvised): empty, loading, error, offline, permission denied, no
GPS, stale cache, storage full.

#### Rules and fixtures (`client` scope, unless stated)

| Rule | What it specifies |
|---|---|
| `M1-THEME-001` | day/night choice by local time, sunset and hysteresis; manual override |
| `M1-UNITS-001` | conversion of canonical distance to display (km/mi/auto) |
| `M1-UNITS-002` | conversion of consumption to display (L/100 km, L/km, km/L, mi/100 mi) |
| `M1-POI-001` | return only POIs from an enabled layer inside bbox/zoom |
| `M1-POI-002` | deterministic declutter by zoom, layer priority and stable id |
| `M1-POI-003` | POI query requires bbox/zoom/limit; empty returns coverage, not a fabricated point (`client`) |
| `M1-VEHICLE-001` | validate profile: ≥ 1 source, consumption ≥ 0, level 0–100, capabilities and connectors (`shared`, 3 clients) |
| `M1-VEHICLE-002` | shared tank (flex-fuel): group capacity and split by use (`shared`) |
| `M1-CAMERA-001` | recenter resumes follow; no-op if already following |
| `M1-LOC-001` | fresh/stale/absent classification with explicit thresholds |
| `M1-SETTINGS-001` | settings normalization (corridor 1–50, enums, language fallback) |

#### Acceptance criteria

- [ ] Unit conversion, POI visibility, day/night decision and vehicle validation fixtures pass.
- [ ] `PoiProvider` contract passes on the fake **and** on the seeded local extract (small).
- [ ] UI tests with the fake cover the recenter rule, theme transition, denied permission, missing GPS
      and cached offline data.
- [ ] Mock demo shows the marker moving on a scripted track, recenter appearing after a pan, day and
      night, every POI toggle, and adding/editing/selecting a vehicle.
- [ ] No deploy before S1 is executable (§10).
- [ ] No raw coordinate in the normal UI.

#### Mandatory tests

| Level | What |
|---|---|
| Domain (fake) | theme, units, vehicle validation, freshness, declutter, settings |
| Port contract | `PoiProvider` (fake + local extract), `StorageStore`, `GeolocationPort`, `Clock`, `NetworkProbe` |
| `ui-domain` | state transitions, order of effects, view models |
| `ui-web` | accessible names, keyboard flow, empty/error/offline states, theme without layout change |
| Fixtures | `M1-*` on the 3 clients (and Rust on the `shared` ones) |
| Manual/demo | approved Playwright prototype (D9) + 3-line demo |

#### Milestone risks

- A local extract that is too large can delay the skeleton; mitigate with a minimal extract and the
  contract before the adapter.
- Declutter can become a UI rule; keep it in the domain with a fixture.
- Map/WebGL can break on an old device; detect it and fall back to raster behind the same `MapPort`.

---

### 5.2 Milestone 2 — Search

**Objective.** Find a destination **by name**, without a coordinate, with Home/Work, recents, favorites,
categories and "choose on the map".

**Prerequisites.** Milestone 1 green; search provider on the client (Nominatim/local index) behind
`PlaceSearchProvider`.

#### Features

| ID | Feature | Delivery |
|---|---|---|
| `F2-01` | Search screen | fullscreen, field with automatic focus, clear, keyboard with a Search action |
| `F2-02` | Home and Work | fixed rows; "Set" when empty; save with toast; tap goes straight to the preview |
| `F2-03` | Recents | last 20, deduplicated, swipe to delete, long-press to add to favorites |
| `F2-04` | Favorites | list with name and address; edit/remove |
| `F2-05` | Quick categories | chips (station, food, cafe, parking, grocery store, pharmacy, hospital, hotel, bank, shopping mall) |
| `F2-06` | Autocomplete | 250 ms debounce, minimum 2 characters, cancels the old request, sorts by relevance × proximity × history |
| `F2-07` | Choose on the map | map with a central crosshair and a Select button |
| `F2-08` | States | empty, loading (skeleton), no result, network error, offline limited to saved/recents |
| `F2-09` | Rich input | accepts address, name, ZIP code, `lat, lng` and Plus Code (coordinate only as an explicit search input, never displayed) |

**Out of Milestone 2:** voice (Milestone 7), route (Milestone 3), stops (Milestone 4).

#### Rules

| Rule | Scope | What it specifies |
|---|---|---|
| `M2-SEARCH-001` | `shared` | `q` 2–120, `limit` 1–20, optional lon-first bbox; ranking by relevance × proximity × history; an empty result is empty, never a fabricated place |
| `M2-SEARCH-002` | `shared` | query normalization (trim, case, accents) and acceptance of coordinate/Plus Code |
| `M2-RECENT-001` | `client` | ordering by `used_at_ms` desc, dedupe by place, prune at 20 |
| `M2-SAVED-001` | `client` | label 1–40, `kind` home/work/custom, valid point, soft delete |

#### Acceptance criteria

- [ ] Search by city, street and station name returns ordered, located results.
- [ ] Home/Work persist and appear on the home screen; with no entry, they show "Set".
- [ ] Recents survive a restart, deduplicate and prune at 20.
- [ ] Autocomplete cancels an obsolete response (test with a delayed, out-of-order response).
- [ ] No invented result when the provider fails; error state with "try again".
- [ ] No raw coordinate displayed in the normal flow.
- [ ] The prototype's Playwright covers happy-path search, no result, offline and keyboard.

#### Tests

| Level | What |
|---|---|
| Domain | normalization, ranking (fixture), recents, saved-place validation |
| Contract | `PlaceSearchProvider` (fake + real), `StorageStore` for `places`/`recents` |
| Provider | `PlaceSearchProvider` (fake + real): ranking, empty, error/timeout, no coordinate |
| UI | focus, keyboard, aria, list, swipe, states |
| Fixtures | `M2-*` |

---

### 5.3 Milestone 3 — Route preview

**Objective.** Choose a destination and see **alternatives with time, distance, energy per source and
approximate cost**, with a Go button and real route options.

**Prerequisites.** Milestone 2 green; `RoutingProvider` on the client (OSRM/licensed or local provider);
station/price catalog on the client; local/provider elevation.

#### Features

| ID | Feature | Delivery |
|---|---|---|
| `F3-01` | Route calculation | origin = current position, destination, up to 3 alternatives, current traffic, preferences |
| `F3-02` | Preview map | camera frames origin+destination with padding (80 top, 280 bottom); lines draw animated |
| `F3-03` | Time bubbles | pill at the midpoint of each route; selected one blue; others with a delta "+4 min" |
| `F3-04` | Bottom card | 3 heights (collapsed/medium/expanded); large time, distance, arrival time, list of alternatives |
| `F3-05` | Alternative selection | tapping a line or bubble switches the selection in 200 ms without moving the camera |
| `F3-06` | Route options | avoid toll/highway/ferry/dirt road; immediate recalculation; only offer what the adapter honors |
| `F3-07` | Forecast | one line per source: amount, unit, unit price, cost, `price_source` |
| `F3-08` | Cost and currency | total cost in the reference currency via a manual rate; unknown when data is missing |
| `F3-09` | Offline route map | option that caches the coverage area (bbox + corridor) and reports the size |
| `F3-10` | Go | starts navigation (Milestone 5); until then, the button is present with an explicit gate |
| `F3-11` | Error states | no route, distant destination, no internet, weak GPS, stop off the road network |
| `F3-12` | Leave later / arrive by | time picker + duration-by-time chart; saves a planned trip |

#### Rules

| Rule | Scope | What it specifies |
|---|---|---|
| `M3-ROUTE-001` | `shared` | valid, normalized waypoints; a route has distance/duration ≥ 0, bounds and provider |
| `M3-ALT-001` | `client` | alternative labels and differences (fastest, shortest, no toll, delta) |
| `M3-ENERGY-001` | `shared` | energy per leg/source with altitude gain and loss (road-load + grade) |
| `M3-PRICE-001` | `shared` | station on the route → regional average → `unknown`; known currency; never zero |
| `M3-FORECAST-001` | `shared` | builds lines per source, an `unknown` set, total cost; distance/time independent of price |
| `M3-CURRENCY-001` | `shared` | conversion to the reference currency; missing/stale = unknown |
| `M3-COST-001` | `shared` | cost = amount × price in micros, single half-away-from-zero rounding |
| `M3-TRAFFIC-001` | `client` | traffic/free-flow ratio → light (<1.15), moderate (1.15–1.40), heavy (>1.40) and color |
| `M3-ETA-001` | `client` | ETA = now + remaining duration (with traffic) + dwell of future stops |
| `M3-COVERAGE-001` | `shared` | route bbox + 3 km corridor (configurable 1–50) |
| `M3-PLANNED-001` | `client` | validation of "leave at"/"arrive by" and departure window |

#### Acceptance criteria

- [ ] The preview shows 1–3 alternatives; switching the selection updates the card without moving the camera.
- [ ] The forecast has **one line per source**; an unknown cost appears as "unknown", never `0`.
- [ ] Station price wins over the regional average; with neither, unknown.
- [ ] A foreign currency with no rate is not converted at 1.0 nor summed with BRL.
- [ ] Options appear only when the adapter honors them; "avoid dirt road" is disabled with a tooltip.
- [ ] No raw coordinate in the header; origin and destination by name.
- [ ] Error states cover the 5 situations of the table and offer an action.
- [ ] Energy/altitude and cost fixtures pass on the 3 clients.

#### Tests

| Level | What |
|---|---|
| Domain | energy with grade, price precedence, conversion, rounding, ETA, coverage |
| Contract | `RoutingProvider`, `StationCatalog`, `RegionPriceCatalog`, `ElevationProvider` |
| Provider | `RoutingProvider`/`StationCatalog`/`ElevationProvider` (fake + real): alternatives, error, timeout, no fabricated route |
| UI | bubbles, 3-height sheet, selection, error, offline, tabular figures |
| Fixtures | `M3-*`; `FX-*` for energy and exchange rate |

---

### 5.4 Milestone 4 — Stops

**Objective.** Add, reorder and remove stops during the preview and during the trip, recomputing legs
without losing the main route.

**Prerequisites.** Milestone 3 green; `RouteSession` in the client domain; recalculation per leg.

#### Features

| ID | Feature | Delivery |
|---|---|---|
| `F4-01` | Add stop | search in stop mode; "along the route" with deviation in min/km; card with Add |
| `F4-02` | Ordered list | fixed origin, stops numbered in visit order, fixed destination |
| `F4-03` | Reorder | ≡ handle, drag with haptic feedback, recalculation on release |
| `F4-04` | Remove | ✕ or swipe; removing the last stop does not cancel the route |
| `F4-05` | Legs and totals | total highlighted (time, distance, arrival); each leg computed separately |
| `F4-06` | Dwell | stop time 0/5/10/15/30 min enters the ETA |
| `F4-07` | Optimize order | nearest neighbor + 2-opt up to 5 points; shows "saves X min" before applying |
| `F4-08` | Stop reached | ~40 m or stopped ≥ 20 s within 100 m; Continue/End card; auto-continues in 15 s |
| `F4-09` | Insert during the trip | inserts after the current stop, recalculates without leaving navigation |
| `F4-10` | Limit | maximum of 5 stops; toast when reached |
| `F4-11` | Nearby stops | up to 4 recommendations by distance in the vehicle category (cargo or fuel), lodging, food and restroom; the planned stop is always kept |

#### Rules

| Rule | Scope | What it specifies |
|---|---|---|
| `M4-STOPS-001` | `shared` | fixed origin/destination; stable order; maximum; moving/removing does not corrupt indices |
| `M4-STOPS-002` | `client` | adding inserts after the current stop and preserves the main route |
| `M4-DWELL-001` | `client` | dwell adds to the ETA and to the total; per-leg ETA does not anticipate a future stop |
| `M4-OPTIMIZE-001` | `client` | deterministic 2-opt with tie-break by id; only up to 5 points |
| `M4-REACH-001` | `client` | detects a reached stop and applies a 15 s auto-continue |

#### Acceptance criteria

- [ ] Adding a stop recalculates the route through it and keeps the destination.
- [ ] Reordering recalculates the affected legs, not the entire route from scratch.
- [ ] Removing all stops keeps origin→destination.
- [ ] Dwell changes the final ETA; test with 3 different dwells.
- [ ] Optimization is deterministic (same input → same order) and shows the saving before applying.
- [ ] Stop reached: 40 m triggers; 20 s stopped within 100 m triggers; ignoring continues in 15 s.
- [ ] Limit of 5 with a clear message.
- [ ] Inserting during navigation does not end the session.

#### Tests

| Level | What |
|---|---|
| Domain | order invariants, legs, dwell, optimizer, stop detection |
| Contract | `RoutingProvider` for replanning; `Clock` for the 15 s |
| UI | drag, haptics, list, stop card, confirmation |
| Fixtures | `M4-*` |
| E2E | full flow from the preview to the insertion during navigation (prototype) |

### 5.5 Milestone 5 — Navigation

**Objective.** Drive the active route with a maneuver banner, lanes, ETA bar, a camera in the direction
of travel and recalculation on deviation. It is the milestone in which **S1 becomes executable**.

**Prerequisites.** Milestone 4 green; `RouteSession`; progress and map-matching in the domain;
`AutomationPort` for the alpha simulator.

#### Features

| ID | Feature | Delivery |
|---|---|---|
| `F5-01` | Maneuver banner | 48 dp arrow, large distance, road name, progress bar; pulse < 100 m; animated switch |
| `F5-02` | Mini-banner | "Then: ↰ 1.2 km" when the next maneuver is < 500 m |
| `F5-03` | Lanes and exit | correct lanes in white, the others at 40%; green exit sign when data exists |
| `F5-04` | ETA bar | protected X to end, arrival time, time/distance, next stop |
| `F5-05` | Expanded sheet | overview, share, add stop, alternatives, avoid segment, details, sound, report, end |
| `F5-06` | Camera | heading up with smoothed rotation, pitch 45–60°, vehicle at ~35% from the bottom, zoom by speed |
| `F5-07` | Route line | blue over the front, the traveled segment fades, traffic painted inside the line |
| `F5-08` | Follow and recenter | dragging pauses follow and shows recenter; returns automatically in 10 s during navigation |
| `F5-09` | Progress | snap to the polyline when the error is < 25 m; interpolation at 60 fps; never "jumps" |
| `F5-10` | Recalculation | deviation > 40 m for > 3 s (or 60 m of corridor); target = next stop; cadence 3 min / 3 h (ADR 0006) |
| `F5-11` | Wake lock | keeps the screen on while navigating; releases on end/arrival |
| `F5-12` | Approaching arrival | at ~300 m the banner becomes "Destination on the right" with a flag |

#### Rules

| Rule | Scope | What it specifies |
|---|---|---|
| `M5-PROGRESS-001` | `shared` | progress on the route, remaining distance, off-route threshold and map-matching |
| `M5-REROUTE-001` | `shared` | target (next stop vs. main route), cadence 3 min/3 h and manual bypass |
| `M5-MANEUVER-001` | `shared` | choice of the next maneuver and instruction (no UI text) |
| `M5-ARRIVE-001` | `shared` | arrival at < 50 m or stopped within 100 m |
| `M5-CAMERA-001` | `client` | zoom by speed band (0–20→18, 20–60→17, 60–90→16, >90→15) and maneuver zoom-in |
| `M5-ETA-002` | `client` | remaining ETA with traffic and dwell, updated every 60 s and on event |

#### Acceptance criteria

- [ ] The banner shows the maneuver, distance and road; the mini-banner appears at the right moment.
- [ ] Lanes and the exit sign appear only when there is data; with no data, no invented placeholder.
- [ ] The camera follows heading-up without shaking; pan pauses follow; recenter resumes.
- [ ] A deviation of 40 m for 3 s triggers recalculation; before that, it does not.
- [ ] Recalculation to the next stop keeps the main route for later.
- [ ] Wake lock is acquired and released at the right moments.
- [ ] Progress/off-route/maneuver fixtures pass; the first S1 run is recorded.
- [ ] The scripted track moves the marker and the progress without jumping.

#### Tests

| Level | What |
|---|---|
| Domain | progress, off-route, maneuver selection, ETA, arrival, cadence |
| Contract | `MapPort` (camera/overlay), `GeolocationPort`, `AutomationPort`, `Clock`, `WakeLock` |
| `ui-domain` | `Navigating` state, camera/audio/wake lock effects in order |
| E2E | S1 with the simulator; the video shows the journey (see §10.4) |
| Fixtures | `M5-*` |

#### Risks

- Naive map-matching produces a false off-route; fixture with GPS noise.
- P0 risk: the video recorder may capture only the first screen; the harness must film the journey.
- A demo route provider cannot be presented as a real road (`is_demo`).

---

### 5.6 Milestone 6 — Speedometer and limit

**Objective.** Show speed and limit with correct speeding states, configurable tolerance and
sound/haptics — without ever inventing a limit.

**Prerequisites.** Milestone 5 green; limit source (`maxspeed`) in the provider/local extract.

#### Features

| ID | Feature | Delivery |
|---|---|---|
| `F6-01` | Speedometer | GPS speed with a moving average of 3 readings, integer, 0 below 3 km/h; tabular figures |
| `F6-02` | Limit sign | BR/EU style (white circle, red ring) or US; unknown = hidden |
| `F6-03` | States | normal, warning (L < v ≤ L+T), speeding (v > L+T), severe speeding (v > L+20), no limit |
| `F6-04` | Tolerance | 0, 5, 10 km/h or 10%; default 5 km/h |
| `F6-05` | Transitions | enters after 2 s above; leaves after 1 s below; 5 s grace period when the limit drops |
| `F6-06` | Sound | double beep ~1 kHz; repeats every 10 s (severe: 3 s); stops immediately on return |
| `F6-07` | Haptics | one medium vibration when entering speeding |
| `F6-08` | Speed camera + speeding | the speed camera card also turns red and the voice warns (with Milestone 7) |

#### Rules

| Rule | Scope | What it specifies |
|---|---|---|
| `M6-SPEED-001` | `shared` | smoothing, rounding and a 3 km/h floor |
| `M6-SPEED-002` | `shared` | speeding state machine (2 s/1 s, tolerance, severe) |
| `M6-SPEED-003` | `client` | an unknown limit never turns red and never plays a sound |
| `M6-SPEED-004` | `shared` | 5 s grace period after a limit reduction |

#### Acceptance criteria

- [ ] State table implemented and covered by fixture, including hysteresis.
- [ ] Unknown limit: hidden sign, white speedometer, no sound.
- [ ] Tolerance 0/5/10/10% changes the entry point as expected.
- [ ] A limit drop does not alert in the first 5 s.
- [ ] Sound respects the mode (mute plays nothing; alerts only plays).
- [ ] S1 re-run.

#### Tests

| Level | What |
|---|---|
| Domain | states, hysteresis, mph units, no limit |
| UI | sign, pulse, color, accessibility (not relying on color alone) |
| Audio | beep pattern and cancellation |
| Fixtures | `M6-*` |

---

### 5.7 Milestone 7 — Voice and sounds

**Objective.** Instructions by distance/time, short sounds, sound modes, ducking and voice search.

**Prerequisites.** Milestone 6 green; `AudioPort`/`SpeechPort`; localized phrase catalog.

#### Features

| ID | Feature | Delivery |
|---|---|---|
| `F7-01` | Instructions | time trigger (~30 s, 12 s, 4 s before) converted into distance by speed |
| `F7-02` | Phrases | localized short templates (≤ ~12 words); road name in the 1st announcement, not in the 2nd |
| `F7-03` | Speech queue | one voice at a time; priority recalculating > maneuver > speed camera/hazard > speeding > faster route > informational |
| `F7-04` | Discard | obsolete speech (> 5 s and the maneuver has already passed) is discarded |
| `F7-05` | Sounds | `go`, `ping`, `ping_up`, `ping_down`, `alert_soft`, `alert_radar`, `reroute`, `route_better`, `stop_reached`, `arrive`, `speeding`, `toggle` |
| `F7-06` | Modes | Normal / Alerts only / Mute with a 1.5 s toast |
| `F7-07` | Ducking | lowers music by 70% during voice/alert and restores in 400 ms; sounds < 300 ms do not duck |
| `F7-08` | Voice search | overlay with a wave, "You can speak…", transcription, commands ("go home", "nearest station") |
| `F7-09` | Availability | without recognition, a text/list path (PX-4) |

#### Rules

| Rule | Scope | What it specifies |
|---|---|---|
| `M7-VOICE-001` | `shared` | instruction selection by time/distance and priority |
| `M7-VOICE-002` | `shared` | filtering by sound mode |
| `M7-VOICE-003` | `client` | ducking and restore policy |
| `M7-VOICE-004` | `shared` | discarding of obsolete speech |

#### Acceptance criteria

- [ ] The instruction triggers at the 3 expected points for each speed band.
- [ ] Two utterances never overlap; higher priority interrupts lower.
- [ ] Mute silences voice and sounds; Alerts only keeps speed camera/hazard/speeding.
- [ ] Ducking lowers and restores on time; a short sound does not duck.
- [ ] Voice search resolves "home", "work" and "nearest station" in pt-BR.
- [ ] Without `speechAvailable`, the microphone disappears and the alternative path works.
- [ ] S1 re-run.

#### Tests

| Level | What |
|---|---|
| Domain | instruction selection, priority, discard, mode |
| Contract | `AudioPort` (one instruction at a time; mute does not lose the queue), `SpeechPort` |
| UI | overlay, transcription, microphone permission |
| Fixtures | `M7-*` |

---

### 5.8 Milestone 8 — Hazards and popups

**Objective.** Report hazards, alert by proximity, confirm "still there?", prioritize popups and capture
offline with an idempotent upload.

**Prerequisites.** Milestone 7 green; session + node; hazards P2P contract; offline queue; popup policy.

#### Features

| ID | Feature | Delivery |
|---|---|---|
| `F8-01` | Report grid | 3×3 (traffic, police, accident, hazard, speed camera, road closure, map problem, station/price, weather) |
| `F8-02` | Subtypes | second grid per category (e.g.: hazard → object, pothole, animal, stopped vehicle, slippery road, broken traffic signal) |
| `F8-03` | Capture | records type + position + heading + time; closes with an animation; toast "Thank you!"; 5 s undo |
| `F8-04` | Proximity alert | 800 m, 60° cone, maximum 5, nearest first; card with a countdown distance |
| `F8-05` | "Still there?" | when passing at < 300 m; 6 s; yes/no; the vote updates confidence |
| `F8-06` | Speed camera | 500/300/150 m; icon blinks; card turns red if above the limit |
| `F8-07` | Popups | one at a time, priority queue, never covers the banner/speedometer/limit, at most 3 in 30 s |
| `F8-08` | Safe default action | expiry keeps the current route; never confirms a destructive action on its own |
| `F8-09` | Offline | the capture generates an `Idempotency-Key` at that moment; the queue uploads from the oldest; max. 5 attempts; manual retry/discard |
| `F8-10` | Faster route | offer when it saves ≥ 2 min or ≥ 5%; expires keeping the route |
| `F8-11` | Heavy traffic | entry into a red segment ahead with "+X min" and "see alternatives" |

#### Report taxonomy in v0.0.1

The domain represents only what the P2P contract can create idempotently. The UI grid maps to these
types:

| Grid item | Domain type | Note |
|---|---|---|
| Police (visible/hidden/on the other side) | `police` | subtype is a UI attribute; the type sent is `police` |
| Accident (minor/severe/on the other side) | `accident` | — |
| Hazard: object, pothole, animal, stopped vehicle, slippery road, broken traffic signal | `pothole`, `animal`, `stopped_vehicle`, `hazard` | the subtypes map to the closest type |
| Speed camera (fixed/mobile/speed bump/red light) | `speed_camera` | alert and camera icon |
| Road closure | `road_closure` | — |
| Construction | `construction` | — |
| Flooding, debris | `flooding`, `debris` | — |
| Traffic (moderate/heavy/stopped) | **does not create a `Hazard`** | traffic is the provider's `TrafficIncident`; traffic reports are **out of v0.0.1** |
| Map problem, station/price, rain/weather | **out of v0.0.1** | the UI shows the item disabled with an explanation; it does not fake success |

This table is the source of truth for the taxonomy. An unsupported item appears disabled, with a reason
— it never creates a generic record that the peer cannot interpret.

#### Rules

| Rule | Scope | What it specifies |
|---|---|---|
| `M8-HAZARD-001` | `community` | TTL per type (table in `DATA_MODEL.md`) |
| `M8-HAZARD-002` | `community` | duplicate: same type, ≤ 50 m, active, created ≤ 10 min ago → becomes a confirmation |
| `M8-HAZARD-003` | `community` | confidence and removal (tie-break and limits) |
| `M8-ALERT-001` | `shared` | alert geometry, look-ahead, cone, maximum 5, order |
| `M8-QUEUE-001` | `shared` | ordering by `captured_at_ms`, tie-break by id, attempts, cap, manual retry |
| `M8-IDEMPOTENCY-001` | `community` | the same envelope (`key,id`) does not create a second hazard nor add a confirmation |
| `M8-VOTE-001` | `community` | confirm/deny updates counters and confidence |
| `M8-POPUP-001` | `client` | priority, queue, expiration, default action and a cap of 3/30 s |
| `M8-STILL-001` | `client` | passing trigger and 6 s window |
| `M8-RADAR-001` | `client` | warning distances and coupling with speeding |
| `M8-FASTER-001` | `client` | offer threshold and default action on expiry |
| `M8-REPORT-001` | `shared` | report validation (type, point, heading, time, note size) |

#### Acceptance criteria

- [ ] An online report publishes a signed envelope; peers receive it; offline it queues and publishes later,
  without duplicating.
- [ ] Replay of the same envelope (`key,id`) is ignored and does not count as a confirmation.
- [ ] A duplicate at ≤ 50 m within 10 min becomes a confirmation; at 60 m it creates a new one.
- [ ] The alert respects 800 m/60°/5 and sorts by distance.
- [ ] Popups never cover the banner/speedometer/speed limit; a higher priority interrupts a lower one.
- [ ] "Is it still there?" appears when passing and expires after 6 s without voting.
- [ ] The speed camera warns at 3 distances and turns red when speeding.
- [ ] The faster route expires while keeping the route; accepting redraws it and updates the ETA.
- [ ] The queue stops after 5 failures and offers retry/discard.
- [ ] S1 re-run.

#### Tests

| Level | What |
|---|---|
| Domain | TTL, dedupe, confidence, cone, queue, popups |
| Contract | `HazardSource`, queue `StorageStore`, `P2PTransport` with errors/signature |
| P2P | signed envelope, `(key,id)` dedupe, rate, offline peer, direct connection |
| UI | grid, subtypes, toast/undo, alert banner, popup |
| Fixtures | `M8-*`, including error and replay |
| E2E | two devices: report on A, alert on B (alpha/beta per §10) |

---

### 5.9 Milestone 9 — Arrival, share, planned trips and Settings

**Objective.** End navigation with dignity, share the ETA, plan the departure and consolidate Settings —
closing the owner's validation package.

**Prerequisites.** Milestones 1–8 green; notifications; share deep link/URL.

#### Features

| ID | Feature | Delivery |
|---|---|---|
| `F9-01` | Arrival | "You have arrived!" banner, animated flag, Finish / Find parking / Share card |
| `F9-02` | Return | finishing returns to the map, north up, zoom 16, `HOME` state |
| `F9-03` | Summary | 3 lines: time, distance, average/maximum speed |
| `F9-04` | Share ETA | link/text with destination and live ETA |
| `F9-05` | Planned trips | "leave at" / "arrive at"; list; "time to leave" notification |
| `F9-06` | Expanded Settings | sound, tolerance, offline corridor, privacy, advanced diagnostics |
| `F9-07` | End | destructive confirmation, no timeout, requires a tap |
| `F9-08` | Owner package | demo evidence on the 3 clients + S1 approved + 1.0.0 checklist |

#### Rules

| Rule | Scope | What it fixes |
|---|---|---|
| `M9-ARRIVAL-001` | `client` | transition to `Arrived` and clean shutdown |
| `M9-SHARE-001` | `client` | content and validity of the ETA link |
| `M9-PLANNED-002` | `client` | notification lead time = updated duration + margin (default 10 min) |
| `M9-SUMMARY-001` | `client` | summary metrics and rounding |

#### Acceptance criteria

- [ ] Arrival changes the banner, shows the card and ends without leaving timers/wake lock.
- [ ] Share generates a valid link with the ETA; opening the link shows the destination and the arrival.
- [ ] A planned trip is saved, appears in the list and notifies at the scheduled time.
- [ ] Expanded Settings persists everything; diagnostics only on an explicit surface.
- [ ] End requires confirmation; one back press does not end.
- [ ] End-to-end demo on the 3 clients recorded; S1 approved by the owner.

#### Tests

| Level | What |
|---|---|
| Domain | arrival, summary, departure window |
| Contract | `NavigationPort`, `AudioPort`, `NotificationPort` |
| UI | arrival card, share sheet, settings |
| Fixtures | `M9-*` |
| E2E | cross-client demo + S1 |

---

### 5.10 Milestones and dependencies

```text
M1 Map/position
 └─► M2 Search
      └─► M3 Preview + forecast
           └─► M4 Stops
                └─► M5 Navigation  ◄── S1 runnable
                     ├─► M6 Speed/speed limit
                     ├─► M7 Voice/sounds
                     └─► M8 Hazards/popups
                          └─► M9 Arrival/share/planned/Settings ◄── 1.0
```

Cross-cutting technical dependencies: providers on the client (M1–M3), auth/signaling/ICE (M8), P2P queue
(M8), notifications (M9). A milestone can have parts brought forward, but **it cannot be declared done**
before the previous one.

## 6. Cross-cutting features

These capabilities cut across milestones and **cannot be treated as "later"**. Each one has its own rule,
fixture and tests.

### 6.1 Vehicles

**Model.** A profile has `id`, `name` (1–40), `carriers` (1–4 unique sources), `connectors`, `mass_kg`
(100 < x ≤ 40,000), `drag_area_m2` (0.2 < x ≤ 3.0), `icon` (car/truck/bus/motorcycle), `color` (token,
not raw hex), `toll_category`, timestamps.

**Energy source (`carrier`).** `source` (electric, gasoline, ethanol, diesel, cng), `capacity`,
`level`, `consumption_per_100km` (0 < x < 100), optional `tank_group`. `kind`
(electric/combustion/hybrid) is **derived**, never stored.

**Rules.**
- Energy is computed per source and **never summed across sources**.
- Shared tank (flex-fuel): the capacity belongs to the group; the split per source follows usage.
- Telemetry sets `level = percent × capacity / 100`, rounded at the canonical resolution.
- Validation runs on the client before persisting/publishing; an invalid value returns `Validation`, never a
  silently clamped value. The server does not store vehicle profiles.
- One active vehicle per session; removing the active one picks a replacement in the same transaction.
- Form: the chosen model stays visible, editable name, free SVG glyphs, level per source, labels distinguish
  consumption from current level. Explicit save (D10).

**Reference catalog.** JSON with `id`, `make`, `model`, `year`, `kind`, `battery_kwh`, `wh_per_km`,
`l_per_100km`, `tank_l`, `mass_kg`, `cda`, `connectors`, provenance note ("reference figures").
Reference data is not a promise of real consumption.

**Fixtures.** `M1-VEHICLE-001`, `M1-VEHICLE-002`, `X-TELEMETRY-001`.

### 6.2 Units and money

| Quantity | Canonical | Wire | Display (client only) |
|---|---|---|---|
| Position | WGS84 degrees | `lat`, `lon` (7 decimals) | name/address |
| Distance | meter (`f64`) | `distance_m` (0.1 m) | km/mi/auto |
| Duration | second (`f64`) | `duration_s` (0.1 s) | min/h |
| Speed | m/s (`f64`) | `speed_mps` | km/h, mph |
| Electrical energy | kWh (`f64`, 0.001) | `kwh` | kWh, Wh |
| Fuel | liter (`f64`, 0.01) | `l` | L, gal |
| CNG | kg (`f64`, 0.01) | `kg` | kg |
| Consumption | per 100 km (`f64`) | `per_100km` | L/100 km, L/km, km/L, mi/100 mi |
| Money | integer minor unit (`i64`) | `amount_minor` | local currency |
| Unit price | micros of the major unit (`i64`) | `unit_price_micros` | currency per kWh/L/kg |
| Exchange rate | target units per 1 source × 1e6 | `rate_micros` | ratio |
| Confidence | basis points 0–10000 | `confidence_bp` | — |
| Time | ms since UTC epoch (`i64`) | `*_ms` | local |
| Currency | uppercase ISO 4217 | `currency` | symbol/locale |

**Money rules.**
- `Money = { amount_minor: i64, currency }`. No float; no summing across currencies.
- Unit price in micros to represent BRL 0.679/kWh exactly.
- Cost = `round_half_away(quantity × price_micros / (1e6 × minor_per_major))`, with integer multiplication
  before the division.
- Exchange rate = `round_half_away(amount_minor × rate_micros / 1e6)`.
- Only the domain rounds. The adapter passes through; the component formats and **never re-rounds for
  storage**.
- Alpha reference currencies: BRL + USD, EUR, GBP, ARS, CLP, PYG, UYU, BOB, PEN, COP. Adding a code is
  data, not code.
- Missing/stale rate = unknown cost. A converted cost of zero is a defect.

**Display units.** Distance (auto, km, mi) and consumption (L/100 km, L/km, km/L) in Settings; the same
set on Android and iOS. Conversion only at the edge.

### 6.3 Offline and synchronization

1. Every report receives an envelope `id` and a signing key **at capture time**, before any network; they are
   never regenerated on retry.
2. Pending items publish from oldest to newest; success leaves the queue; failure increments `attempts`;
   after `MAX_UPLOAD_ATTEMPTS = 5` automatic retry stops and the UI offers retry/discard.
3. Before a route, the client caches the coverage (route bbox + 3 km corridor, configurable 1–50) plus the
   last P2P snapshot received, and shows the timestamp. Tiles/catalogs come from the P2P cache or from the
   versioned S3 seed; the manifest validates `sha256`/signature before use.
4. Every offline screen says it is showing cached data; stale is never presented as live.
5. Freshness windows: hazards 60 s, traffic 120 s, tiles until eviction.
6. No write disappears silently: what does not reach a peer stays in the queue or is marked as pending.
7. Storage exposes `fetched_at_ms`; a cache without a timestamp is invalid.
8. Soft delete on user data (`deleted_at_ms`), purge after 30 days; a queue item is hard-deleted on
   success/discard. The server has no feature cache to clear.

#### 6.3.1 Offline manager (R13)

The downloads library shows, per pack:

| Field | Rule |
|---|---|
| Name/area | readable label (route, region), never a coordinate |
| Description | what is included: map, hazards, traffic |
| Size | downloaded bytes and total; visible progress |
| Last use | local timestamp |
| Dependencies | what the pack covers and which routes/resources depend on it |
| Status | planned, downloading, ready, stale, failed |
| Total | sum of bytes of all packs and available quota |

Rules:

- Removing requires a confirmation that names what will be lost and the affected routes.
- A pack is never removed silently for lack of space; the app warns and offers a choice.
- Offline "stale" appears with its age and the refresh action.
- Empty, loading, error and offline states are designed.
- The same set of fields and labels on the three clients (apps ship together with parity, §11.4).
- The manager reads from `StoragePort`/`CoverageRegion`; the coverage rule is `M3-COVERAGE-001`.

### 6.4 Location and GPS

- `GeolocationPort` delivers a fix with `lat`, `lon`, `accuracy`, `heading`, `speed`, `altitude`, `atMs`.
- Freshness: `fresh` inside the window, `stale` after it, `absent` without a fix. The window is a rule with a
  fixture (`M1-LOC-001`), not a component constant.
- Without permission: an actionable explanation + recovery; without a fix: a "waiting for GPS" strip; the
  position is never invented.
- Accuracy is drawn as a circle; when accuracy is not reported, the circle is absent (not zero).
- Waze-style dead reckoning is optional; if implemented, it is explicit state and expires (≤ 30 s).
- A coordinate only appears on an explicit debug/simulator surface — never in the normal flow (P0).

### 6.5 Localization (i18n) and accessibility

**Alpha languages:** pt-BR (product reference), en (catalog reference), es, fr, de, nl, ru, zh.
The initial language follows the system/browser with a fallback to English; the choice is the **first
action** of a new driver, before vehicle onboarding.

**Selector:** shows only the flag; the menu shows flag + endonym + name in the current language.

**Rules.**
- Every interface string lives in the platform catalog (`en.json`, `pt-BR.json`, …); semantic key
  (`route.preview.go`, `hazard.alert.pothole`). A missing key fails `bun run lint`.
- Numbers, durations, distances and money use `Intl` with explicit locale and time zone; bare
  `toLocaleString()` is forbidden.
- Text is never compared in a fixture; the key and the code are compared.

**Minimum accessibility.**

- Touch target ≥ 44×44 CSS px, with 56 dp recommended in navigation.
- Accessible name on every interactive element; visible focus; coherent focus order.
- Contrast ≥ 4.5:1 for text and ≥ 3:1 for a semantic element over the map.
- Color is never the only code (POI category and speeding state use shape/pulse/label).
- `prefers-reduced-motion`: pulses and loops become a static change; instant transitions.
- `aria-live` only for alerts relevant to direction.
- The map never blocks the screen reader: controls have accessible equivalents.

**Driver attention.**

- One primary action per surface, inside the zone reachable with one hand.
- No typing while moving: the path is voice or a list of recents/saved places.
- If the driver tries to type above ~15 km/h, ask "Are you the passenger?" with
  **[I am the passenger]** / **[Cancel]**; only then unlock the keyboard. The answer holds for the session.
- A destructive action always requires confirmation and never happens with a single back.
- No popup covers the maneuver banner, the speedometer or the speed limit sign.

### 6.6 Audio, voice and haptics

- Two logical channels: **voice** (TTS) and **effects** (short sounds), with their own volume.
- Modes: Normal, Alerts only, Mute (1.5 s toast on change).
- One utterance at a time; priority: recalculating > imminent maneuver > speed camera/hazard > speeding >
  faster route > informational. An utterance in progress is only interrupted by a higher priority; a stale
  utterance is discarded.
- Short phrases (≤ ~12 words), pt-BR, speed 1.0–1.1×.
- Time-based triggers (~30 s, 12 s, 4 s), converted into distance by the current speed.
- Ducking: music −70% during voice/alert; restores in 400 ms; sounds < 300 ms do not duck.
- Haptics: imminent maneuver, speeding (80 ms), speed camera (2 pulses), report (1 tap), dragging a stop
  (tick), arrival (ascending pattern). Can be turned off in Settings.
- Sounds are generated (Web Audio or mono 44.1 kHz WAV, ≤ 600 ms, peak −3 dB); do not copy third-party
  assets.

### 6.7 OBD-II telemetry

- `TelemetryPort` delivers a sample (`speed`, `level_percent`, `rpm`, `voltage`, `atMs`, `source`).
- Only the last sample is kept in memory; the vehicle's current level is persisted; **no location history**
  and **no telemetry leaves the device in v0.0.1**.
- An invalid sample is rejected with a typed error and **does not** mutate the last valid value.
- Bluetooth may be missing (PX-6): manual level entry is always available.
- ELM327/PID parsing is a shared rule with a fixture; SoC-specific PIDs are profile data.
- OBD-II informs energy and tracking; it is **not** a workshop tool nor a fleet console.

### 6.8 Local configuration and experiments

There are no flags or KV on the server. The server only knows account, session, node and signaling.

- **Feature flags** are build-time (build variable) or local per device; they do not depend on the network and
  are not used for authorization.
- **Personal KV** is local storage (IndexedDB/DataStore/files), behind `StoragePort`, with a local quota
  defined in the adapter. There is no KV sync in v0.0.1.
- Configuration that must vary per account (e.g., language, units) lives on the device; if it ever needs
  sync, it enters as a signed P2P envelope, not as a KV endpoint.
- A flags panel/admin is out of v0.0.1. The server admin covers only abuse/revocation.

### 6.9 P2P (primary transport)

Decision: D14 + D15 + D17 + D19 + D20 + D24 + ADR 0002. The server is the network seed/rendezvous, a static
S3 origin and **independent community pods**; data and cached seed travel over WebRTC data channels.

- **Discovery:** `GET /v1/rendezvous` by geohash 5–6 `cell` and `topic` (`hazard`, `traffic`, `signal`,
  `route`, `seed`); the response carries only `peer_ref`, public key, capabilities and TTL. No account,
  `node_id` or coordinate; the IP appears in the ICE of the direct connection.
- **SDP signaling:** a self-hosted WebSocket forwards offer/answer and candidates; it does not store payload,
  does not queue offline, does not retransmit. Cloudflare does not take part.
- **Transport:** WebRTC data channels; one channel per topic; DTLS; self-hosted SDP, ICE with Cloudflare
  `host`/`srflx`/`relay` and IPv6 preference.
- **Authenticity:** canonical JSON envelope signed with Ed25519; the receiver verifies it against the
  `peer_ref` key received in signaling; an invalid signature is discarded.
- **Account anonymity:** `peer_ref` and public key rotate per epoch (10 min) and per cell; peers never see
  account, e-mail, name or `node_id`. On a direct connection they see the IP; on TURN they see the relay.
  Only an authenticated node enters rendezvous/signaling; there is no anonymous peer list.
- **Community pods:** `hazard`, `traffic` and `traffic_signal` are always-on `seed: true` peers; each pod
  covers every `cell` of its `topic`, validates, deduplicates and persists in its own store. They are just
  more nodes: clients request `snapshot`/`delta` from any eligible peer, with no leader or priority. Without
  its store, the pod stops serving and clients continue on P2P/cache; there is no replication between pods.
- **External ingestion:** each pod downloads/validates the source, writes to its own DB or S3 + index and
  publishes `delta`/`snapshot` over WebRTC; a failure preserves the previous version and marks it `stale`.
- **No peers and no BE:** the client uses local/cached data; the server has no feature HTTP API.
- **Static P2P seed:** seed objects (tiles, catalog, assets) are content-addressed (`sha256`), transferred
  in 16 KiB chunks, verified against a signed manifest and cached; the client tries peers before S3 and falls
  back to S3 after 2 failures/a 2 s timeout. Serving outside Wi-Fi is opt-in.
- **Natives:** WebRTC (not libp2p); same discovery/signaling.
- **Abuse:** rate limit, local per-peer blocking and `POST /v1/abuse` with an evidence hash. A repeated
  invalid `peer_ref` suffers exponential backoff and a 24 h IP ban; no central content moderation.
- **Known limits:** Sybil/traffic analysis; reputation is local, not global.

### 6.10 Traffic, signals and tolls

**Traffic (v0.0.1, display).** `TrafficIncident` with `kind` (jam, accident, construction,
road_closure, hazard, weather), `severity` 1–3, `delay_s`, timestamps, `source`. The snapshot arrives over
P2P (`traffic.snapshot`) and is persisted by the `traffic` pod; a local provider can also feed it.
Expired data is never returned.
`source` travels in the envelope/payload for attribution/license. Traffic is classified by the ratio
`duracao_com_transito / duracao_livre` (`M3-TRAFFIC-001`).

**Signals.** `SignalCatalog` (point/URL/timing) in Postgres and `SignalState` (current color) in Redis on the
`traffic_signal` pod; upcoming traffic signals and status within a corridor (e.g., 80 m) when there is data;
without data, nothing.

**Tolls (out of v0.0.1, ADR 0005).** `TollPlaza` with a table per vehicle category and country currency;
editable own database, signed P2P synchronization, optional paid adapters. An unknown toll cost
is `unknown`, never zero.

### 6.11 Android Auto and CarPlay

First-class surfaces, not a mirror. The behavior contract is the same; the native template dictates the
layout.

- Navigation: maneuver banner, next maneuver, ETA, alert and voice.
- Destination: list, recents, saved places or voice (no free typing in CarPlay, PX-2).
- Hazards: list limited to the template (PX-1), same order and same alerts.
- No layer toggle in the car; Settings is on the phone.
- Entitlements: CarPlay Maps requires Apple approval and the corresponding provisioning; Play automotive has
  its own review.
- Test: scripted template via a fake `CarSurfacePort` + manual checklist on device when available.

### 6.12 Simulator (alpha)

`AutomationPort` with `mode` (real/simulated), `scenarioId`, `simulatedSpeedKmh`, `simulatedNowMs`,
`isPaused`, `isFastForwardAvailable`. Actions: advance time, set speed, pause/resume, run, reset.

- "Advance +1 h" **stops** at a stop, destination or traffic control (ADR 0007).
- When stopping at a stop, speed = 0.
- The simulator only appears in alpha; **never** in beta/production.
- It is the basis of the acceptance harness; the video must show the journey, not just the planning screen.
- No acceleration/braking modeled in v1; document it as a limitation.

### 6.13 Security and privacy (v0.0.1)

- **Account only on the server.** OIDC Google/Apple/Microsoft; opaque `account_id`; no e-mail, name or photo.
  The server is the only one that links account ↔ node.
- **No account identity on the peer.** Rotating `peer_ref` + session key; no account, e-mail, name, provider
  or `node_id` identifier on the P2P wire. The IP is visible by design on the direct connection.
- **Self-hosted SDP + Cloudflare ICE.** Offer/answer and candidates stay on our own `signal`; Cloudflare only
  STUN/TURN. IPv6 first, IPv4 and TURN as fallback; if the TURN fails, the local cache remains.
- **Authenticated access.** Only a node with a session sees the `peer_ref`/IP of peers; the rendezvous does
  not return an IP; the IP appears in the connection's ICE. A visitor cannot enumerate peers.
- **Enumeration defense.** Invalid `peer_ref` (format/epoch/cell/nonexistent): backoff 1,2,4,8,16 s;
  5 violations in 10 min → `403 ip_banned` for 24 h, key `HMAC(IP_HASH_SECRET, ip)`, revocable in the admin.
  A valid peer that is offline is `peer_unavailable` and does not count toward the ban.
- Personal data on the device: settings, vehicle, queue, saved places, telemetry samples. A typed label is
  user data and stays local.
- No location history of the driver; each pod keeps the **community event point** (hazard/traffic
  signal/traffic) and the coarse `cell`, with a TTL.
- Each pod keeps its topic and the signed envelope in its own store; private route, telemetry, settings and
  queue do not go to the BE. Logs without payload, SDP, token, e-mail or full IP.
- Retention: account/session/node while active; IP for 24 h for rate limiting/abuse; then aggregated.
- Deletion: `DELETE /v1/auth/account` deletes account, sessions, nodes and public key; community reports are
  not linked to the account and follow the TTL.
- Community retention: hazard 30 min–7 days, traffic signal 10 min (state) and 24 h (short history), traffic
  5–60 min; expiration job on the pod.
- Secrets only in the environment; a provider without a credential is disabled, not degraded silently.
- Known limits: the server is trusted for availability, account↔node mapping and community data; it does not
  decrypt DTLS. Sybil, timing and traffic analysis remain possible and are documented.

---

## 7. Data model

The normative detail is in [`DATA_MODEL.md`](DATA_MODEL.md). Summary of the entities:

| Entity | Role | Authority |
|---|---|---|
| `Account` / `Session` | OIDC identity and server session | server |
| `SeedDataset` / `SeedObject` | static object published on S3 (tiles, catalog, assets) and manifest | S3 read-only (pipeline) |
| `SeedCacheEntry` | verified object in the local cache and peers that announce it | client (local) |
| `InterestRegion` | cell/topic the driver follows | client (local) |
| `Node` / `PeerRef` | online instance, ephemeral identifier and session key | server (private) |
| `IceServer` | Cloudflare STUN/TURN with ephemeral credential and IPv6/IPv4 URLs | server broker |
| `CommunityNode` | always-on WebRTC pod of `hazard`/`traffic`/`traffic_signal`, with its own store | server |
| `P2PEnvelope` | signed message between peers | peer (author) / receiver |
| `Source` | external provider, license, URL, interval and last success | ingesting pod |
| `IngestRun` | source, start/end, status, counts, error | ingesting pod |
| `ObjectIndex` | `dataset`, `key`, `sha256`, `bytes`, `version`, `bbox/cell`, `source`, `license`, `fetched_at`, `expires_at` | Postgres of the `seed` service |
| `Vehicle` / `EnergyCarrier` | planning profile, sources, consumption, level, connectors | client (local-first) |
| `Station` / `StationPrice` | station and price per unit/currency | client (local provider) |
| `Place` / `SavedPlace` | search result; Home/Work/favorite | client (local provider) / client (saved) |
| `Route` / `Step` | geometry, legs, maneuvers, distance, duration | client (local provider) |
| `RouteSession` / `Stop` | main + active route, ordered stops, alternatives | client |
| `Hazard` / `HazardVote` | community hazard, votes and confidence | Postgres of the `hazard` pod + signed author |
| `SignalCatalog` | traffic signal point/URL/timing | Postgres of the `traffic_signal` pod |
| `SignalState` | current color, source, confidence and validity | Redis of the `traffic_signal` pod (TTL 10 min) |
| `TrafficIncident` | incident with severity, delay and expiry | store of the `traffic` pod + signed author |
| `OfflineReport` | local P2P publication queue | client |
| `TripForecast` / `EnergyEstimate` | forecast per source, cost, `unknown` | client |
| `CoverageRegion` / `CacheEntry` | offline area and cache with timestamp | client |
| `TelemetrySample` | last OBD-II sample | client (memory) |
| `FeatureFlag` / `KvEntry` | local build/device configuration | client |
| `Settings` | language, units, currency, corridor, theme, visibility | client (local-first) |

Principles: the domain defines the shape; canonical unit inside and display outside; absent is a state; no
mixing of unit/currency; deterministic arithmetic; local-first where the data belongs to the driver; the
server stores identity, node, signaling and **community data** (hazard/traffic signal/traffic) in the pods'
stores; disposable alpha.

---

## 8. API

The detailed contract is in [`API.md`](API.md). v0.0.1 surface (gateway `:8080`):

| Method | Path | Role |
|---|---|---|
| GET | `/health` | status + version (public) |
| GET | `/v1/auth/providers` | enabled OIDC providers (public) |
| POST | `/v1/auth/start` | starts login (PKCE/state) |
| GET | `/v1/auth/callback/{provider}` | OIDC callback → `login_code` |
| POST | `/v1/auth/exchange` | exchanges `login_code` for a session |
| GET | `/v1/auth/session` | account, expiry and `csrf_token` |
| POST | `/v1/auth/refresh` | rotates the session |
| POST | `/v1/auth/logout` | revokes session and nodes |
| DELETE | `/v1/auth/account` | deletes account and metadata |
| POST | `/v1/nodes` | registers a user or service node (seed), `peer_ref` and key |
| PATCH | `/v1/nodes/{node_id}` | updates `cell`/capabilities |
| POST | `/v1/nodes/{node_id}/heartbeat` | renews TTL and epoch |
| DELETE | `/v1/nodes/{node_id}` | ends the node |
| GET | `/v1/rendezvous` | cell peers by `cell` + `topic` |
| WS | `/v1/signal` | self-hosted SDP + ICE candidates |
| POST | `/v1/turn` | Cloudflare STUN/TURN credentials |
| POST | `/v1/abuse` | reports a peer by `peer_ref` + hash |
| GET/HEAD | `/v1/seed/{dataset}/{key}` | public read-only proxy of the static S3 datasets (PWA) |

Community pods expose no HTTP route: they join the rendezvous as `kind=seed`, `seed: true`, each with its
own capacity, and serve `snapshot`/`delta` over a data channel. Ingestion of external sources is an
internal job; there is no feature HTTP endpoint to trigger or read a batch.

General rules: JSON; error `{"error": "...", "code": "...", "request_id": "..."}` (the `code` is additive);
OIDC session required outside `/health`, `/auth/providers` and `/v1/seed/*`; a write by cookie requires
CSRF; rotating `peer_ref` and `node_id` never go to peers; Cloudflare STUN/TURN; no feature HTTP API;
community pods each pod keeps its own topic and serves over P2P; ephemeral route/telemetry payload does
not go to the BE; absence is a state (`404`/`410`/`peer_unavailable`), not a generic error; 400
validation, 401 session, 403 permission, 409 conflict, 409 `peer_unreachable` (NAT/firewall), 429 rate
limit, 502 provider.

---

## 9. Test strategy

### 9.1 Pyramid

| Level | Where | Uses | Proves |
|---|---|---|---|
| Domain unit | `*/domain/**/*_test.*` | fakes | the rule, edges and errors |
| Port contract | `domain/ports/contract` + `adapters/tests` | fake **and** real adapter | the adapter fulfils the port |
| `ui-domain` | `packages/ui-domain/**/*.test.ts` (and equivalents) | fake UI ports | transitions, view models, effect order |
| HTTP service | `backend/crates/services/**` with `oneshot` | domain fakes, no listener | HTTP mapping, DTO, status |
| Shared fixtures | scope runtime runners | JSON from `spec/` | agreement across runtimes |
| Component/UI | `ui-web/**/*.test.tsx`, native tests | rendered view model | aria, keyboard, states |
| E2E | PWA + Playwright | real browser | prototype and S1 |
| Acceptance | harness + containers | real images | the whole journey (S1) |

**Golden rule:** no UI test proves a rule; no rule is proved by a UI test. When the rule matters, there
is a domain test **and** a fixture.

### 9.2 Domain tests

Recipe:

1. Assemble the use case with fakes.
2. Arrange the fake's state explicitly (no defaults that hide the case).
3. Execute.
4. Check the returned value **and** the recorded calls (order and arguments), because ordering is part
   of the contract.
5. One test per failure mode documented in the port.

Forbidden in a unit test: reading the wall clock, sleeping/depending on timing, opening a
socket/database/env, using randomness without a seed, asserting on `HashMap` order, widening the
tolerance so the float passes.

Minimum coverage per use case: happy path + each edge (absent, zero, limit) + each typed error. Special
focus on the five families historically prone to drift: energy with altitude, charger compatibility,
price precedence, TTL/dedupe/hazard alert and OBD-II parsing.

### 9.3 Contract tests

One generic function per port, written once, called twice:

```rust
#[test]
fn sqlite_vehicle_repository_satisfies_the_contract() {
    vehicle_repository_contract(|| SqliteVehicleRepository::new_in_memory());
}
```

The contract declares units, nullability, ordering and failure. Assertion examples:

| Port | Assertion |
|---|---|
| `StorageStore` | write→read round-trip; quota error typed, not a generic `throw` |
| `GeolocationPort` | fix has every field with a unit; denial is a state, not an exception |
| `MapPort` | per-layer visibility survives a camera change |
| `PoiSourcePort` | query returns only the enabled layer; stale cache marked with timestamp |
| `AudioPort` | one instruction at a time; mute suppresses without losing the queue |
| `AutomationPort` | fast-forward stops at stop/destination/control |
| `TelemetryPort` | invalid sample rejected and does not mutate the last value |
| `CarSurfacePort` | template does not exceed `maxListItems`; banner does not block |
| `ApiTransport` | HTTP error becomes a typed `DomainError`, without leaking `fetch` |

### 9.4 Shared fixtures

Format (detail in `CONTRACT.md`):

```json
{
  "fixture_id": "FX-HAZ-004-cone-60deg-in-range",
  "requirement": "REQ-HZ-004",
  "rule": "EvaluateHazardAlerts",
  "scope": "shared",
  "authority": "shared-rule",
  "input": { "driver": { "point": { "lat": -4.16, "lon": -38.10 }, "heading_deg": 90, "speed_mps": 13.0 },
             "hazards": [ { "id": "h1", "kind": "pothole", "point": { "lat": -4.16, "lon": -38.098 }, "confidence_bp": 6000 } ],
             "now_ms": 1730000000000 },
  "expected": { "alerts": [ { "hazard_id": "h1", "distance_m": 222.4, "bearing_deg": 90.0, "eta_s": 17.1 } ] },
  "tolerance": { "distance_m": 0.5, "eta_s": 0.5, "bearing_deg": 0.2 },
  "unordered": ["alerts"],
  "notes": "h2 behind the cone does not alert."
}
```

**Maximum tolerances:** distance 0.5 m; duration 0.5 s; speed 0.05 m/s; bearing 0.2°; energy
0.001 kWh; fuel 0.01 L/kg; money and price **exact** (integers). Widening a tolerance inside a test is
a defect, not a correction.

**Prohibitions:** a fixture that reads the clock/network/locale/randomness; a secret, personal data or
private coordinate; comparing formatted text; renumbering an existing case.

### 9.5 UI and `ui-domain` tests

- `ui-domain`: state machine, pure view model, effect order, guards and error messages by key.
- `ui-web`/native: accessible name, focus, keyboard, targets, empty/loading/error/offline/permission
  states.
- A snapshot asserts **structure and accessibility**, never a pixel; a token change does not break the
  suite.
- A component test does not compute a rule: it receives a ready view model.
- The prototype's Playwright (D9) becomes the UI contract and is reused by QA.

### 9.6 HTTP service tests

- `tower::ServiceExt::oneshot` with domain fakes, no listener; each pod uses a fake repository, without
  real Postgres/Redis.
- Cover: status, DTO shape, error `code`, headers (`Idempotency-Key`, `X-Node-Id`, CSRF), rate limit,
  OIDC callback (state/nonce/PKCE), node expiry, rendezvous and signaling.
- **Privacy:** explicit assertion that rendezvous/WS do not return `account_id`, `node_id`, e-mail, IP
  or coordinate; `signal` is not logged with payload.
- **Static S3 seed:** boot with a writing credential fails `s3_not_read_only`; the proxy accepts only
  `GET`/`HEAD`, range and dataset allowlist; no write verb; no hazard/traffic.
- **Independent stores:** no pod reads another pod's store; traffic signal catalog in Postgres and
  state in Redis; no replica/failover; pod down → P2P cache.
- **External ingestion:** a valid source writes DB/S3 + index; an invalid batch is rejected whole;
  failure preserves the previous version and marks `stale`; `source`/`license` travel with the data.
- **Community pods:** a valid envelope writes; invalid signature and duplicate `(key,id)` are rejected;
  TTL removes; `snapshot`/`delta` reflect the DB; with no peers the node still responds; DB down →
  `community_unavailable`.
- **Regions:** the client computes cells; no endpoint receives a list of interests.
- **P2P seed:** `announce`/`want`/`chunk`/`done`, 16 KiB chunk, `sha256` verification and S3 fallback.
- **`peer_ref` abuse:** invalid does not forward; backoff 1, 2, 4, 8, 16 s; 5/10 min → `ip_banned` 24 h;
  a valid but offline peer is `peer_unavailable`; ban by IP HMAC, revocable.
- **SDP/ICE:** SDP only in the self-hosted `signal`; Cloudflare only STUN/TURN; IPv6-first with IPv4
  fallback; Cloudflare credential with TTL/cache/rate limit and `503 turn_unavailable`; no own relay.
- Gateway: preserves method/path/query/status, removes hop-by-hop, recomputes `Host`/`Content-Length`,
  502 on transport error, 404 on unknown path, CORS/Origin only at the edge.

### 9.7 E2E and acceptance

- **Prototype (D9):** every feature has a disposable PWA prototype + Playwright, approved before
  programming.
- **S1:** the simulator drives the real route; video + `.log` + `.txt` + `report.json` must depict the
  same run. Only S1 enabled until approval.
- **Cross-client:** manual/scripted demo in the 3 clients for each milestone; evidence in the package.
- **Two devices:** report in A and alert in B (alpha/beta), when the infrastructure allows.
- **Flaky:** a test that depends on real time is fixed with a fake clock, not retried.

### 9.8 Accessibility

Automated + manual checklist per milestone:

- [ ] Every control has an accessible name and the correct role.
- [ ] Targets ≥ 44×44; spacing does not overlap targets.
- [ ] Visible focus and logical order; no focus trap.
- [ ] Text and semantic element contrast per the tokens.
- [ ] Color is not the only channel (category, speeding, alert).
- [ ] Reduced motion respected in all animations/loops.
- [ ] The screen reader announces a relevant alert without interrupting too much.
- [ ] Text zoom without layout breakage on the critical screens.

### 9.9 Performance budgets

| Item | Alpha target | Note |
|---|---|---|
| Map frames | 60 fps on a mid-range device; 30 fps on the rest | loops limited to the active screen |
| Interaction | feedback < 100 ms | touch → visible change |
| PWA cold start | < 2.5 s on average 4G | bundle + cache |
| Forecast (client) | p95 ≤ 100 ms after the route | §3.2 |
| Route (provider) | p95 ≤ 1.5 s with a healthy provider | depends on the provider |
| P2P hazards | p95 ≤ 150 ms from the local cache | local index by bbox/type |
| Gateway | availability 99.5% alpha; 99.9% target 1.0 | measured, not claimed |
| Battery | no animation loop outside the active screen | reduce to 30 fps outside the speedometer |

### 9.10 Data and prohibitions in tests

- No real user data, private location, token or PII.
- Test coordinates are public and documented; use the same ones in every fixture.
- Fixtures are small: 2–8 cases per rule, one behavior per file.
- Acceptance reports may contain public route coordinates; product logs may not.
- No test depends on `HashMap`/dictionary order.

### 9.11 Coverage matrix per feature

| Area | Domain | Contract | Fixtures | UI | E2E/S1 |
|---|---|---|---|---|---|
| Theme, units, settings | ✅ | — | ✅ | ✅ | demo |
| Vehicle | ✅ | ✅ storage | ✅ | ✅ | demo |
| POI/layers | ✅ | ✅ `PoiSource` | ✅ | ✅ | demo |
| Search/saved/recent | ✅ | ✅ search/storage | ✅ | ✅ | demo |
| Route/alternatives | ✅ | ✅ routing | ✅ | ✅ | S1 |
| Forecast/energy/price | ✅ | ✅ catalogs | ✅ | ✅ | S1 |
| Stops/route session | ✅ | ✅ routing | ✅ | ✅ | M1/M4 |
| Navigation/recalculation | ✅ | ✅ map/geo/clock | ✅ | ✅ | S1 |
| Speed/limit | ✅ | ✅ clock | ✅ | ✅ | S1 |
| Voice/sounds | ✅ | ✅ audio/speech | ✅ | ✅ | S1 |
| Hazards/queue/popups | ✅ | ✅ hazard/storage | ✅ | ✅ | S1 + 2 devices |
| Arrival/share/planned | ✅ | ✅ nav/notify | ✅ | ✅ | demo |
| OBD-II | ✅ | ✅ telemetry | ✅ | ✅ | device/manual |
| Flags/KV | ✅ | ✅ local storage | ✅ | ✅ | local |
| P2P (auth/node/signaling) | ✅ | ✅ direct WebRTC | ✅ | ✅ | M8 |
| Tolls | deferred | deferred | deferred | deferred | deferred |

### 9.12 CI gates

```text
job lint          cargo fmt --check · clippy -D warnings · bun run lint · spec:lint
job test-rust     cargo test --workspace
job test-ts       bun test
job test-native   ./gradlew :domain:test · swift test
job spec          scope runtimes → artifacts/spec/<runtime>.json
job spec-gate     bun run spec:verify --reports-only  (fails on fail/missing/error)
job build-web     bun run build
job e2e           prototype Playwright; S1 before deploy
job a11y          axe/aria checks + component contracts
```

### 9.13 Quality commands

```bash
# Backend
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# PWA (Bun)
bun install --frozen-lockfile
bun run lint
bun test
bun run build

# Shared contract
bun run spec:lint
bun run spec:verify

# Acceptance (before any push/deploy)
bun run acceptance -- --scenario S1
```

---

## 10. Acceptance and evidence

### 10.1 S1 — the only enabled one

| Item | Definition |
|---|---|
| Route | Praia das Fontes → Morro Branco, Beberibe-CE, same country |
| Vehicle | `car-mg4` (electric), full battery, no stops |
| Reference length | ~2.6 km |
| Proof | video **of the journey**, `.log`, `.txt` and `report.json` consistent |
| Gate | no push/deploy without a green S1 |

S1 proves route, energy forecast and driven execution, including GPS and speed comparison. Historical
limit not to repeat: a video showing only the planning screen. **Acceptance requires that the four
artifacts tell the same run.**

### 10.2 Scenario ladder

| ID | Scenario | Complexity | What it proves |
|---|---|---|---|
| **S1** | Praia das Fontes → Morro Branco, full MG4, no stop | simple | route, energy, execution, GPS/speed |
| S2 | same corridor, one charging stop | simple | charging planning and ETA with dwell |
| S3 | combustion car, full tank, no stop | simple | energy in liters and consumption |
| S4 | flex car, consumption and price check | simple | shared tank, price per source |
| M1 | one planned stop | medium | stop insertion/ordering |
| M2 | toll plaza on the route | medium | toll and additional cost |
| M3 | cross-border route with currency exchange | medium | currency per country, without summing currencies |
| M4 | low battery + specific connector | medium | compatibility and charging plan |
| L1 | Umuarama → Parati → Niterói, electric + flex, two cars | large | multiple vehicles and stops |
| L2 | multiple stops, hazards, tolls and currencies | large | full integration |

S2–S4, M1–M4 and L1–L2 are **planned and disabled**. They only come in after the owner approves S1,
one at a time. The routes and vehicles of S2–L2 still have details to define; once defined, they come
here and into the harness before running.

### 10.3 Artifacts and `report.json`

Per run, in `artifacts/<CENARIO>/` (files flattened per car):

```text
artifacts/S1/car-mg4.webm      journey video
artifacts/S1/car-mg4.log       structured log (JSONL)
artifacts/S1/car-mg4.txt       readable transcript (text)
artifacts/S1/report.json       GPS/speed comparison and result
artifacts/last-run/            previous run (only one)
```

Minimum report schema (stable keys; adding is allowed, renaming is not):

```json
{
  "scenario": "S1",
  "run_id": "uuid",
  "started_at_ms": 1730000000000,
  "finished_at_ms": 1730000120000,
  "ok": true,
  "provider": "simulator",
  "cars": [
    {
      "car": "car-mg4",
      "vehicle_profile_id": "mg4-urban-luxury",
      "route_km": 2.6,
      "progress_km": 2.6,
      "avg_deviation_m": 4.2,
      "max_deviation_m": 5.0,
      "off_route_samples": 0,
      "planned_duration_s": 104.0,
      "simulated_duration_s": 104.0,
      "avg_speed_kmh": 90.0,
      "stopped_s": 0,
      "stops": [],
      "controls_seen": 0,
      "artifacts": {
        "video": "S1/car-mg4.webm",
        "log": "S1/car-mg4.log",
        "text": "S1/car-mg4.txt"
      }
    }
  ]
}
```

Report approval criteria:

- `ok: true` **only** if video, log, text and numbers tell the same story.
- `off_route_samples` and maximum deviation within tolerance; any off-route sample needs an explanation.
- `simulated_duration_s` comparable to `planned_duration_s`; a large divergence is investigated, not
  hidden.
- `progress_km` ≈ `route_km` at the end.
- The video covers planning **and** execution (progress, speed, GPS comparison) or a test dashboard fed
  by the controller.

### 10.4 Harness rules

- One command runs one scenario and produces the four artifacts.
- Before a new run, move the previous one to `artifacts/last-run/`; keep **only one**.
- Cars are `car-mg4` and `car-kwid`; the car container only starts when the scenario needs it.
- The harness has its own ports: `SimulatorPort`, `RecorderPort`, `MetricsPort` — testable without
  Docker.
- A harness failure exits non-zero and does not publish an `ok: true` report.
- The report golden schema + a failure report live in `spec/fixtures/` as harness fixtures.
- Never enable S2–L2 in the same change that declares S1 ready.

### 10.5 Owner approval

The owner approves the S1 evidence before enabling any other scenario. The approval package contains:
video, `.log`, `.txt`, `report.json`, harness diff and confirmation that the scope runtimes agree. The
approval is recorded in `docs/approvals/<id>.md` with the exact token `approved`.

---

## 11. Delivery plan

### 11.1 Infrastructure phases

| ID | Phase | Milestone content | Infrastructure needed |
|---|---|---|---|
| `PH-1` | Skeleton | Milestone 1 | local: Bun + Rust workspaces, `spec/`, local auth/directory/signaling/turn (Cloudflare ICE stub), hazard/traffic/traffic_signal pods + own stores + fake ingestion, read-only S3 seed + index + proxy, client-side providers, dev tiles. No OSRM/Nominatim on the server. |
| `PH-2` | Search and preview | Milestones 2–3 | client-side search/route providers (fake + real) + fixtures; no `search`/`routing` service in the backend. |
| `PH-3` | Stops and navigation | Milestones 4–5 | first real deploy: alpha, TLS, ingress, PWA hosting, gateway + auth + directory + signaling + turn + hazard + traffic + traffic_signal + seed, stores per pod, health probe, logs, dashboard. |
| `PH-4` | Speed, voice, hazards | Milestones 6–8 | P2P hardening: rate limits, STUN/TURN/NAT, community pods, TTL/vacuum, abuse, S1/S2 acceptance job, 5xx alert. |
| `PH-5` | Arrival and settings | Milestone 9 | object buckets (tiles/packs), backup + first restore drill, beta, beta TLS, native builds. |
| `PH-6` | Offline maps | PMTiles/route packs on 3 clients | tile pipeline, CDN with CORS/Range, versioning, egress budget, download UX. |
| `PH-7` | 1.0 | owner validation | production, persistent data, **first migration**, alerts/on-call, drill with measured RPO/RTO, capacity/cost review. |

Gates: no deploy before QA + S1 + `approved`; no history/dump in git; no production data/cost before
PH-7; `implemented` status only with evidence.

### 11.2 Milestone delivery cycle

1. **Spec:** requirements, rules and fixtures (`spec/`), approved by the owner.
2. **Prototype:** requirements creates a disposable PWA + Playwright; the owner approves the behavior
   (D9).
3. **Contracts:** ports with doc comment + fakes + contract tests.
4. **Domain:** use cases in TS (first), green tests.
5. **Server:** auth, node, rendezvous, signaling, Cloudflare TURN, community pods with their own stores
   and external source ingestion with contract/service tests — only when the milestone touches the
   server; no feature HTTP API.
6. **Native:** Kotlin and Swift implement the same fixtures.
7. **UI:** PWA, Android, iOS; complete states; a11y.
8. **Demo:** 3-line recording + evidence; QA signs off.
9. **Acceptance:** green S1 when the milestone affects a driven flow.
10. **Approval and commit:** consistent package, owner stages, token `approved`.

### 11.3 Bootstrap of the new branch

The new branch starts **empty of code** and with this plan. Recommended order:

```bash
# 1. Create the branch without previous history
git switch --orphan rebuild/0.0.1
git rm -r --cached . 2>/dev/null || true

# 2. Copy the plan to the repository root
cp -R /path/to/plan ./plan
git add plan
git commit -m "docs(plan): add unified SPECs for the 0.0.1 rebuild"

# 3. Create the minimal structure
mkdir -p backend/crates packages apps/web native/android native/ios spec/{behavior,fixtures,scenarios,tools} docs/approvals
```

Build sequence:

1. `backend/` (Rust workspace) with auth, directory, signaling, turn, hazard, traffic, traffic_signal,
   ingest and seed (S3 + index) + stores per pod + `spec/` with the Milestone 1 fixtures.
2. `packages/domain` (TS), `packages/adapters-fake`, `packages/ui-domain`, `packages/ui-web`,
   `apps/web`; WebRTC P2P transport behind a port, with a fake and a contract test.
3. `native/android/domain` and `native/ios/Domain` with the same fixture runner and native WebRTC.
4. `backend/crates/{domain,adapters,services,app}` for auth, node, rendezvous, signaling and community —
   **without** any route/POI/telemetry feature rule.
5. Complete Milestone 1: map, marker, recenter, day/night, POI, Settings.
6. Login + node + rendezvous + community pods before any community feature (Milestone 8).
7. Only then the S1 ladder.

Bootstrap golden rule: **spec and domain before adapter and UI; fixture before implementation.**

### 11.4 Prioritized backlog

**P0 — blocks validation or correction**

1. S1 video covers only the first page → the recorder/orchestrator must film the journey.
2. Raw latitude/longitude in the normal UI → remove; everything by name; coordinate only in
   debug/simulator.
3. S1 needs owner approval before enabling any other scenario.
4. Correct currency in the forecast → convert by the returned `currency` or mark unknown; never sum.
5. Fuel price still regional → import `fuel:*`/price per station with currency; station before the
   average.

**P1 — v0.0.1 scope**

- S2, S3, S4, M1, M2, M3, M4, L1, L2 ladder (one at a time, after S1).
- Route options "avoid highway/toll/ferry" honored by the adapter; "avoid dirt road" disabled until a
  surface dataset exists.
- Fuel state per source in the HUD and throughout planning; flex-fuel shares one tank.
- Configured units applied to every label and API presentation.
- Configured corridor width; "offline route map" wired to a real PMTiles/route pack.
- Search during the trip (voice/touch, sorted by deviation, without obstructing the map).
- PMTiles/route packs: generation, progressive download, moving window, limits, CDN.
- Tiles/packs come from a versioned object (S3-compatible) with cache-busting, never from a fixed
  mirror.
- Import real tolls and editable prices; signed P2P exchange.
- P2P: WebRTC on the three clients, Ed25519 envelopes, Cloudflare STUN/TURN, no content fallback in the
  backend.
- Validate the chosen object provider (e.g. S3/MEGA S4) for CORS, Range and CDN for maps.
- Backup/restore and evidence of importer scheduling on alpha.
- Android/iOS parity of every Milestone 1–9 flow: language first, flag selector, compact planner by
  name, stops, options, settings in tabs, vehicle, currency/units, forecast card, connection badge,
  coordinate removal, loading/empty/error states.
- Android Auto/CarPlay with equivalent route/voice surfaces.
- Android/iOS builds/tests in the regular gate + cross-client parity test.
- Store artifacts (APK/AAB, iOS archive), image tag, rollout and signed releases.
- Privacy policy/store metadata and final 0.0.1 validation.

**P2 — later**

- Tracker/telemetry in a dedicated trip tab (PWA/Android/iOS).
- Vehicle photo/URL → LLM-generated icon, keeping the photo local by default.
- Expand the vehicle catalog and model data.
- Additional analytics/KPI dashboards and admin tools.

### 11.5 Risks

| Risk | Impact | Mitigation |
|---|---|---|
| Feature provider on the client (key/limit) | delays the skeleton or breaks offline | minimal extract/provider, contract before the adapter, restricted key |
| Native S3 key extracted | improper reading of seed | read-only key, bucket policy, per-platform rotation, rate limit |
| Inconclusive S3 boot probe | server comes up with write access | mandatory `PutObject`/`DeleteObject` probe; abort when in doubt |
| Seed P2P overloading upload/network | driver data consumption | local cache, upload limits, opt-in outside Wi-Fi and byte metering |
| Poisoned seed object | invalid data | `sha256` + signed manifest; discard and fall back to S3 |
| Drift between clients/server | inconsistent product | fixtures + `spec:verify` in CI + mandatory parity |
| Noisy map-matching/GPS | false off-route | noisy fixture; hysteresis; E2E with a realistic track |
| Demo route provider mistaken for real | broken confidence | `is_demo` in the payload and a warning in the UI |
| Weak acceptance video | validation without proof | harness with dashboard; gate that compares artifacts |
| Tile/egress cost | financial surprise | CDN, budget, small packs, cache |
| Native complexity (Auto/CarPlay) | parity delay | documented PX exceptions; ports and fakes |
| Deferred migration becoming debt | pain at 1.0 | explicit fingerprints and alpha recreation; migration plan only in PH-7 |
| Sparse price data | cost too unknown | import per station; regional average as an honest fallback |
| NAT/firewall blocking P2P | direct connection fails | Cloudflare TURN as fallback; if it fails, local cache/S3 seed |
| Cloudflare TURN unavailable | relay connection fails | direct IPv6/IPv4 continues; local cache; alert and retry |
| Broken IPv6 on the client/network | ICE fails or falls back to IPv4 | detection, IPv4 fallback and per-family metric |
| External source changes schema/limit | ingestion fails or corrupts data | schema validation, rejection of the whole batch, last valid version |
| Ingestion writing to the wrong S3 | inconsistent data | separate write credential, prefix/dataset allowlist and transactional index |
| A pod's store growing/slowing down | loss of freshness on that topic | TTL/vacuum, indexes, pod volume/backup and size alert |
| Pod goes down and its data becomes unavailable | region without that topic | no replica by design; P2P cache covers it and the pod recovers from the volume when it returns |
| Community location in the DB | privacy | event point only, `reporter_ref`, TTL; no driver history |
| IP ban affecting a shared NAT | legitimate users blocked | per-IP + account counter, short window, admin review/revocation and false-positive metric |
| False positive for an invalid `peer_ref` | undue ban | a valid offline peer is `peer_unavailable`; only format/epoch/cell/nonexistent counts; admin review |

### 11.6 1.0.0 criteria

- S1 approved and S2–L2 run according to the agreed ladder.
- Complete flows on the 3 clients, with Android Auto and CarPlay on the equivalent surfaces.
- Real offline: coverage, queue, timestamps and limits.
- Honest forecast: known cost when there is data; `unknown` when there is not.
- Green gates: fmt, clippy, tests, lint, build, `spec:verify`, a11y and performance.
- owner evidence package reviewed.
- Approved versioned migration plan (first migration allowed).

---

## 12. How to work

### 12.1 Roles and skills

Roles in `.agents/skills/`: `pekwaab-context` (read first), `pekwaab-architect`,
`pekwaab-project-manager`, `pekwaab-requirements`, `pekwaab-programmer`, `pekwaab-qa`, `pekwaab-devops`,
`pekwaab-waze-domain`, `pekwaab-legacy-analyst`. Curated references: clean architecture, TDD, Playwright,
Rust, frontend design, UX heuristics, system design, documentation.

### 12.2 Approval gate (non-negotiable)

An agent **never** runs `git add`, `git commit` or `git push` before the owner:

1. reviews the package with every path listed;
2. stages it manually;
3. writes exactly **`approved`**.

`ok`, `lgtm`, a thumbs-up or silence are **not** approval. Every approval is recorded in
`docs/approvals/<id>.md` with date, package, commands and the token.

### 12.3 Branches and worktrees

- Work on `feat/`, `fix/`, `docs/` or `chore/`; **never** directly on `main`.
- One feature per worktree in `.worktrees/`.
- The new branch for this plan: `rebuild/0.0.1` (orphan) or whatever name the owner defines.
- Commit message in English, short scope, body with the why.

### 12.4 Definition of done (DoD)

An item is ready only when **all** of these hold:

- [ ] Requirement/rule recorded; fixture created or updated.
- [ ] Domain implemented with fake-based tests; edges and errors covered.
- [ ] Contract test for the port passes on the fake **and** on the real adapter.
- [ ] Fixtures pass in every runtime in scope (`spec:verify`).
- [ ] UI implemented on the three clients (or a `PX` exception/TODO recorded).
- [ ] Empty/loading/error/offline/permission states designed and tested.
- [ ] Strings in the catalogs; no literal copy; keys present in every locale.
- [ ] Accessibility verified (touch targets, name, focus, contrast, reduced motion).
- [ ] No rule in a component/hook/handler/SQL/manifest.
- [ ] No `any`, no `unwrap` in a library, no `Date`/`Math.random`/`fetch` outside an adapter.
- [ ] Logs without coordinates/tokens/user text; telemetry without history.
- [ ] Gates: fmt, clippy, tests, lint, build, spec, a11y.
- [ ] S1 green when the driven flow changed.
- [ ] 3-line demo recorded and QA signed off.
- [ ] Approval package prepared; owner approved with `approved`.

### 12.5 Language and style

- Documents, identifiers, comments, commits and review in **English**; interface text follows the
  product language catalogs.
- Interface text only in the catalog, with a semantic key.
- Domain terms are business terms (`PlanTrip`, `SelectDestination`, `SetVehicle`), never UI terms
  (`click`, `openModal`).
- Use "driver", not "user"; "trip" for the journey and "route" for the path; "stop" only for an
  intermediate waypoint; "energy" as the supertype and "fuel" only for liquids/CNG.
- Write `unknown` when the data is missing; never zero, empty or offline.
- Every amount of money comes with a currency.

### 12.6 Board and status

Status: `proposed` → `design-approved` → `prototype` → `prototype-approved` → `implementation` →
`tests-green` → `qa-passed` → `deployed`. Side states: `blocked`, `rejected`, `failed`,
`rolled-back`. Only approved work moves past `design-approved`; the board belongs to the project manager.

---

## 13. Appendices

### 13.A Product requirements (R1–R47)

| ID | Requirement (summary) | Where it lives in the plan |
|---|---|---|
| R1 | Minimal Rust server (auth/directory/signaling/turn + community pods) with its own stores | §3 |
| R2 | Web frontend (TS) with browser GPS tracking | §5.1 |
| R3 | Native Android app with Android Auto and voice | §5, §6.11 |
| R4 | iPhone app with CarPlay | §5, §6.11 |
| R5 | OBD-II Bluetooth support | §6.7 |
| R6 | Altimetry in fuel/battery consumption | §5.3 |
| R7 | Spec-first rule and build for newcomers | §12, §11.3 |
| R8 | Free icon sources | §6.5, `DESIGN_TOKENS.md` |
| R9 | Version 0.0.1 until the owner validates it as v1 | §11.6 |
| R10 | Identifiers and documentation in English | §12.5 |
| R11 | Alpha environment after push | §11.1 |
| R12 | Local/build-time experiments (no flags on the server) | §6.8 |
| R13 | Offline manager: description, size, last use, dependencies, notice, total | §6.3, PH-6 |
| R14 | HTTPS for the four domains | PH-3/PH-5 |
| R15 | Sygic-style next stops (max. 4, by distance, a tap inserts without clearing the route) | §5.4 |
| R16 | Proximity hazard alert with a spoken announcement | §5.8, §6.6 |
| R17 | Local personal KV with quotas (no server) | §6.8 |
| R18 | Durable persistence | §7, `DATA_MODEL.md` |
| R19 | P2P WebRTC with discovery and direct signaling | §6.9 (core of v1) |
| R20 | Location button explains the failure and helps to grant it | §5.1, §6.4 |
| R21 | Saved places validated and local (no server sync) | §5.2 |
| R22 | Account anonymity (peer_ref rotating; IP visible; no account/node_id) | §6.9 / D15 |
| R23 | Beta channel with namespace, hosts, TLS and signed artifacts | PH-5 |
| R24 | Store preparation (internal Play, TestFlight, policy, data safety) | §11.4 |
| R25 | Offline route packs with an X km corridor, progressive download | §6.3, PH-6 |
| R26 | Tolls and prices on the route, own database + optional adapters | §6.10 (outside v1) |
| R27 | Internal health/abuse panel (no content) | `A5`, PH-5 |
| R28 | E2E benchmark of alpha | covered by S1 |
| R29 | Route session: main + sub-route, stops, alternatives, 3 min/3 h | §5.4, §5.5 |
| R30 | Alpha simulator with time advance | §6.12 |
| R31 | (not used) | — |
| R32 | Client-side forecast with distance, time, energy per source and cost | §5.3 |
| R33 | Average consumption per source on the vehicle | §6.1 |
| R34 | Per-station price on the client with regional fallback and currency | §5.3, §6.2 |
| R35 | No migration before 1.0.0 | §2.3, §7 |
| R36 | Reference currency + manual exchange rate | §6.2 |
| R37 | Approximate cost always in the reference currency | §6.2 |
| R38 | Automatic exchange rate update | backlog P2/P1 |
| R39 | Distance and consumption units | §6.2 |
| R40 | Language first, flag selector, connection badge | §6.5, §5.1 |
| R41 | Compact planner by name | §5.2, §5.3 |
| R42 | Tabbed settings + vehicle management | §5.1 |
| R43 | Vehicle form (model, name, glyph, state per source) | §6.1 |
| R44 | Only S1 enabled | §10.1 |
| R45 | S/M/L naming | §10.2 |
| R46 | webm/log/txt/report per run | §10.3 |
| R47 | `last-run`, car profiles, lazy container startup | §10.4 |
| R48 | Read-only S3 seed; native direct, PWA via proxy; boot proves it does not write | §8 / D17 |
| R49 | Local regions of interest, no regions API | §6.9 / D18 |
| R50 | Static P2P seed: S3 origin/fallback, cache and verified chunks | §8 / D19 |
| R51 | Independent community pods, own stores and no HTTP feature API | §9 / D20 |
| R52 | Authenticated access; invalid `peer_ref` with backoff and a 24 h IP ban | §6.13 / D21 |
| R53 | Cloudflare STUN/TURN with an ephemeral credential; the BE is just another node | §7 / D20 |
| R54 | Self-hosted SDP; Cloudflare only for ICE STUN/TURN | §6 / D22 |
| R55 | IPv6-first with IPv4 fallback and TURN | §7 / D23 |
| R56 | Database-per-service; traffic signal catalog in PG and state in Redis; no replication | §9 / D24 |
| R57 | Pods cover every `cell`/`topic`; global coverage | §9 / D25 |
| R58 | Ingestion of external sources writes DB/S3 + index and distributes via WebRTC | §9.2 / D26 |

### 13.B Screens and states

| State | Screen/overlay | Milestone |
|---|---|---|
| `BOOT` | last frame or solid background | 1 |
| `PERMISSION_EXPLAIN` | explanatory card | 1 |
| `OS_PERMISSION` | system dialog | 1 |
| `HOME_READY` | fullscreen map | 1 |
| `HOME_NO_PERMISSION` | map without position + banner + recovery sheet | 1 |
| `HOME_WAITING_GPS` | flag on the home | 1 |
| `HOME_OFFLINE` | flag on the home | 1 |
| `LAYERS_SHEET` | layers sheet | 1 |
| `VEHICLE_PICKER` | vehicle sheet | 1 |
| `SETTINGS_SHEET` | tabbed sheet | 1 |
| `SETTINGS_VEHICLES` | vehicle list | 1 |
| `VEHICLE_EDIT` | vehicle form | 1 |
| `POI_VISIBILITY` | layers panel | 1 |
| `CONFIRM` | discard/removal dialog | 1 |
| `SEARCH` | full screen | 2 |
| `ROUTE_PREVIEW` | map + sheet | 3 |
| `ROUTE_OPTIONS` | sheet | 3 |
| `LEAVE_LATER` | tabbed sheet | 3 |
| `STOP_SEARCH` | search in stop mode | 4 |
| `NAVIGATING` | navigation screen | 5 |
| `REROUTING` | banner over navigation | 5 |
| `REPORT_GRID` | 3×3 grid over the map | 8 |
| `POPUP_QUEUE` | cards above the ETA bar | 8 |
| `ARRIVED` | arrival card | 9 |
| `TRIP_SUMMARY` | 3-line summary | 9 |
| `PLANNED_TRIPS` | list | 9 |

### 13.C Error codes

| `code` | HTTP | When |
|---|---|---|
| `validation_failed` | 400 | invalid input (field and reason) |
| `unauthorized` | 401 | missing, expired or revoked session |
| `forbidden` | 403 | account without permission for the node/resource |
| `not_found` | 404 | node, peer or resource missing/expired |
| `conflict` | 409 | node already registered or incompatible state |
| `rate_limited` | 429 | limit per account/node/IP; `Retry-After` |
| `node_expired` | 410 | node exceeded the TTL; recreate the node |
| `peer_unavailable` | 404/409 | peer left, expired or is not in the cell/topic |
| `peer_unreachable` | 409 | ICE did not connect even with TURN; no network path |
| `turn_unavailable` | 503 | Cloudflare TURN unavailable; direct still possible |
| `ip_banned` | 403 | IP banned for 24 h for repeated invalid `peer_ref`; `retry_after_s` |
| `not_configured` | 503 | service without configuration (e.g., missing database) |
| `community_unavailable` | 503 | community store/pod unavailable |
| `provider_error` | 502 | OIDC failed; no payload from the provider |
| `internal` | 500 | unhandled error |

The body keeps `{"error": "message"}`; `code` is additive and is what the client uses to look up the
message. Provider message, SQL, file path and stack never reach the client — they go to the log with
`request_id`.

### 13.D Reference constants

| Constant | Value | Where |
|---|---|---|
| Coverage corridor | 3 km (1–50 configurable) | `M3-COVERAGE-001` |
| Off-route | 40 m for 3 s; 60 m corridor | `M5-PROGRESS-001` |
| Hazard alert | 800 m; 60° cone; max. 5 | `M8-ALERT-001` |
| "Still there?" | < 300 m; 6 s | `M8-STILL-001` |
| Hazard dedupe | 50 m; 10 min | `M8-HAZARD-002` |
| Hazard TTL | 30 min to 7 days by type | `M8-HAZARD-001` |
| Upload attempts | 5 | `M8-QUEUE-001` |
| Freshness | hazard 60 s; traffic 120 s | §6.3 |
| Speeding | enters 2 s; exits 1 s; severe +20 km/h; 5 s grace period | `M6-SPEED-002/004` |
| Default tolerance | 5 km/h | `M6-SPEED-002` |
| Recalculation | 3 min (leg) / 3 h (main) | `M5-REROUTE-001` |
| Voice | ~30 s, 12 s, 4 s before the maneuver | `M7-VOICE-001` |
| Popups | max. 3 in 30 s; expires with a safe action | `M8-POPUP-001` |
| Faster route | ≥ 2 min or ≥ 5% | `M8-FASTER-001` |
| Stops | max. 5 | `M4-STOPS-001` |
| Node | TTL 120 s; heartbeat 30 s; max. 5/account | `SRV-NODE-001` |
| `peer_ref` | 10 min epoch; the key rotates with it | `SRV-PEER-001` |
| WebRTC connection | direct `host`/`srflx`; Cloudflare TURN fallback | `P2P-ICE-001` |
| `peer_ref` abuse | backoff 1, 2, 4, 8, 16 s; 5/10 min → 24 h ban | `SRV-ABUSE-001` |
| TURN | Cloudflare credential 600 s; direct first | `SRV-TURN-001` |
| IPv6 | prefer IPv6 `host`/`srflx`/`relay`; IPv4 fallback | `P2P-ICE-002` |
| P2P seed | 16 KiB chunk; S3 fallback after 2 failures/2 s | `P2P-SEED-001` |
| Search | `q` 2–120; `limit` 1–20 | `M2-SEARCH-001` |
| Future stops | max. 4, ordered by distance | R15 |
| Fixture tolerances | distance 0.5 m; duration 0.5 s; speed 0.05 m/s; bearing 0.2°; energy 0.001 kWh; fuel 0.01 L/kg | §9.4 |
