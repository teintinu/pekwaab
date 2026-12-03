# Scope — v0.0.1

Status: draft for owner review.

This document defines what version 0.0.1 includes, in the order it is delivered, and what it excludes.
The milestone order follows the Waze-style specification in
`docs/claude/PROMPT_APP_GPS_ESTILO_WAZE.md` and owner decision D2 in `docs/design/DECISIONS.md`.
Version 0.0.1 is the alpha line; it becomes 1.0.0 when the owner validates the complete milestone set
and the S1 evidence. The tree is rebuilt from zero after the big-bang reset (D1); this scope applies to
the rebuilt tree, and the archived code is reference only.

Naming used in this document:

- **Marco n** is a delivery milestone (Marco 1 to Marco 9).
- **S1, S2-S4, M1-M4, L1-L2** are acceptance scenarios defined in `docs/REQUIREMENTS.md` (R44-R47).
  Do not confuse the medium scenarios M1-M4 with the milestones.

## Delivery model

Each milestone is a vertical slice, not a phase of a big design:

1. Behavior contract: requirement IDs, rules and a JSON fixture with expected output in `spec/`.
2. Domain use case in every runtime that owns the rule, using ports only.
3. Fake adapter and a contract test that every adapter for the port must pass.
4. UI adapter and screen that call the use case; no rule in the UI.
5. Real adapter last, passing the same contract test.
6. Mock-mode demo covering the happy path plus empty, loading, error, offline and permission-denied
   states, summarized in three lines.

A milestone is done when its fixtures pass in every implemented runtime, its demo is recorded, and any
platform temporarily behind is registered in `docs/TODO.md` with the missing clients and the reason
(AGENTS.md parity rule). S1 must stay green from the first build that can run it.

## Milestones

| # | Milestone | Delivers | Evidence to accept |
|---|---|---|---|
| 1 | Map and position | Fullscreen map, vehicle marker, recenter, day/night, POI layers, Settings for vehicles, units and POI visibility | Domain fixtures, POI contract test (fake + PostGIS), UI fake tests, mock demo; no routing yet |
| 2 | Search | Full-screen search, Home and Work, recent places, autocomplete, category shortcuts, choose on map | Search fixtures and mock demo; no route yet |
| 3 | Route preview | Route alternatives, time bubbles, bottom card, Go, route options, trip forecast per energy source and cost, offline map option | Route and forecast fixtures |
| 4 | Stops | Add, reorder and remove stops during preview; legs and route recomputed; main route preserved | Stops and leg fixtures |
| 5 | Navigation | Maneuver banner, lanes, ETA bar, route line, follow and reroute, heading-up camera, wake lock, Android Auto and CarPlay navigation surfaces | Off-route and maneuver-progress fixtures; first S1 run |
| 6 | Speedometer and speed limit | GPS speed, speed limit plate, speeding states, tolerance setting, sound and haptic hooks | Speed and speed-limit fixtures; S1 rerun |
| 7 | Voice and sounds | Distance-based voice instructions, short sounds, sound modes, audio ducking, voice search | Instruction-selection fixtures; S1 rerun |
| 8 | Hazards and popups | Report grid, proximity alerts, "still there?" confirmations, popup priority and expiry, offline capture and upload queue | Hazard, popup and idempotency fixtures; S1 rerun |
| 9 | Arrival, share, planned trips, settings | Arrival card, share ETA, planned trips, expanded settings, owner validation packet | End-to-end demo on all three clients; S1 approved |

## Marco 1 — first delivery

Marco 1 proves that the new tree can render the map, follow a scripted position, switch themes and
persist the settings that later milestones depend on. It contains no search, routing or navigation.

In scope:

- **Fullscreen map.** The map fills the viewport with no title bar and respects the safe areas of each
  platform. The camera holds center, zoom and bearing. The driver can pan, pinch-zoom, rotate and reset
  to north-up; heading-up and tilt behavior belongs to navigation (Marco 5).
- **Vehicle marker.** The marker is drawn from `LocationPort`, not from a direct GPS call. It shows the
  active vehicle icon, the heading and a GPS accuracy circle. The marker follows a scripted track in
  tests and interpolates between readings in the real app. Without a fix, the marker is hidden or gray
  and the screen shows the GPS state instead of a guessed position.
- **Recenter.** The control appears only after the driver pans the map. The action returns the camera to
  the vehicle and resumes follow. In the home state the camera does not recenter itself; automatic
  follow during navigation is Marco 5. Reduced-motion mode uses an instant transition.
- **Day/night.** The theme follows local sunset by default and offers an automatic, day and night choice
  in Settings. The change is a token swap, not a different layout, with a short transition that honors
  reduced motion.
- **POI layers.** A category registry defines which POI types the map can draw, including traffic
  lights, hazards, charging stations and fuel stations. Each category has a visibility toggle in
  Settings; only enabled layers are drawn. A layer with no data in view shows nothing, not an error.
  Hazard icons may appear as POIs; proximity alerts and hazard reporting belong to Marco 8.
- **POI source.** The real `PoiProvider` reads from **self-hosted PostGIS** (D8), through the Rust POI
  service. Tests use `FakePoiProvider` and the same contract suite; local development uses a small OSM
  extract; alpha uses the Brazil import. No live Overpass/Nominatim query at runtime for POIs.
- **Settings.** The first Settings surface covers:
  - vehicles: list, add, edit, remove and select the active vehicle, with name, model, energy sources,
    consumption per source, current level and connectors;
  - units: distance (automatic, km, miles) and consumption display; values are stored canonically and
    converted only for display;
  - POI visibility: one toggle per map category;
  - day/night preference.

  Vehicle data is persisted behind a repository port. A local adapter ships in Marco 1; server sync
  arrives with the backend vehicle service, behind the same port.

Out of scope for Marco 1: search and geocoding, route line, route preview, navigation, ETA, speedometer,
speed limit, hazard reporting and proximity alerts, voice and audio, forecast and costs, trip history,
and progressive offline route packs. Map tiles use the normal cache and show cached data when offline.

Acceptance for Marco 1:

- Fixtures pass for unit conversion, POI visibility, the day/night decision, and vehicle profile
  validation (at least one energy source, non-negative consumption, level as a percentage between 0 and
  100).
- The `PoiProvider` contract passes against both the fake and the PostGIS adapter seeded with a small
  fixture extract.
- UI fake tests cover the camera recenter rule, theme transitions, permissions denied, missing GPS and
  offline cached data.
- The mock demo shows the marker moving on a scripted track, the recenter control appearing after a pan,
  day and night, every POI toggle, and adding, editing and selecting a vehicle.
- No deploy happens before S1 is runnable (see the S1 constraint).

## Later milestones

- **Marco 2 — Search.** The search screen opens from the home search field and returns places by name,
  with Home, Work, recents, categories and "choose on map". Autocomplete waits 250 ms and two
  characters, cancels stale requests and ranks by relevance, proximity and history. No raw coordinates
  appear in the normal flow; coordinates stay in debug surfaces.
- **Marco 3 — Route preview.** Choosing a destination returns the available alternatives with time
  bubbles, a bottom card (distance, duration, energy per source, approximate cost in the reference
  currency) and the Go action. Route options are shown only when the routing adapter honors them. The
  offline map option caches the route area under the coverage rule. The forecast reports unknown cost
  as unknown, never as zero.
- **Marco 4 — Stops.** The driver adds, reorders and removes stops during preview. The route is
  recomputed per leg without clearing the main route, and the stop order is a domain rule with a
  fixture.
- **Marco 5 — Navigation.** The maneuver banner, next-maneuver preview, lane guidance, ETA bar, route
  line and heading-up camera follow the active route. Deviation beyond the off-route threshold triggers
  a recalculation. Wake lock is held while navigating. Android Auto and CarPlay expose the navigation
  surfaces, not a touch-only panel.
- **Marco 6 — Speedometer and speed limit.** Speed comes from GPS with smoothing; the limit plate shows
  the road limit. Speeding states, tolerance and the 2 s enter / 1 s exit rule are domain decisions with
  fixtures. An unknown limit hides the plate and never turns the speedometer red.
- **Marco 7 — Voice and sounds.** Instructions are selected by distance to the maneuver; short sounds
  and voice respect the normal, alerts-only and mute modes; music is ducked. Voice search is added here.
  The speech-recognition vocabulary is localized data, not an identifier.
- **Marco 8 — Hazards and popups.** The report grid captures type, position, heading and time. Offline
  captures receive their `Idempotency-Key` at capture time and upload oldest-first, stopping after
  `MAX_UPLOAD_ATTEMPTS` (5). Proximity alerts, "still there?" confirmations, popup priority, expiry and
  safe default actions follow the state machine. Popups never cover the maneuver banner, speedometer or
  speed limit.
- **Marco 9 — Arrival, share, planned trips, settings.** The arrival card ends navigation and returns to
  the map. Share ETA produces a link with the current ETA. Planned trips support leave later and arrive
  by. Settings expands to sound, speeding tolerance, offline corridor, privacy and the advanced
  diagnostics surface. The owner validation packet is assembled here.

## Cross-cutting requirements

These apply to every milestone, not only to the one where they first appear:

- **Shared behavior contract.** Every rule shared by runtimes has a requirement ID, a fixture and an
  expected output in `spec/`, and every runtime runs the same fixtures. Drift is a failing test.
- **Prototype gate.** Before programming a feature, requirements builds a throwaway PWA prototype and
  Playwright UI tests, records the evidence, and stops for owner approval. Programmers then implement
  the real PWA, Android, iOS and backend services. The prototype is not shipped.
- **POI source.** The real POI adapter reads self-hosted PostGIS through the Rust POI service (D8).
  Tests use the same `PoiProvider` contract with a fake; local development uses a small OSM extract.
- **Domain purity.** Business rules live in the domain package of each runtime. Adapters translate;
  they never decide. No rule lives in a component, hook, service handler or SQL query.
- **Runtime shape.** The backend is a Rust workspace. The PWA is a Bun workspace with a TypeScript
  domain. Android is a Kotlin package and iOS a Swift package, each with its own domain. There is no
  shared runtime domain and no WASM domain.
- **Parity.** PWA, Android and iPhone implement the same flows, labels, validations and empty/error
  states. Platform chrome may differ; behavior may not.
- **Offline.** Cached data shows its timestamp and is never presented as live. Reports are idempotent,
  upload oldest-first and stop after five attempts. A route caches its coverage area before departure.
- **Units and money.** Consumption is stored per 100 km per source. Money is stored in minor units with
  an ISO 4217 currency. Costs are displayed in the driver's reference currency via the manual rate;
  missing prices or rates keep the cost unknown. Mixed currencies are never summed.
- **No migrations.** Until 1.0.0, schema changes are applied directly and alpha data is recreated. No
  migration, backfill or compatibility shim is written.
- **Localization.** User-facing strings live only in the localization catalogs of each platform.

## Out of scope for v0.0.1

| Excluded | Why it waits |
|---|---|
| Accounts, login, driver profiles and multi-device identity | v0.0.1 is local-first and single-driver; identity would add a server dependency before the driving promise is proven. |
| Social network: friends, chat, feeds, leaderboards, avatars and points | Not needed for the driving promise; the community surface in v0.0.1 is hazard reporting and alerting. |
| Paid tiers, subscriptions, ads and sponsored places | No monetization in v0.0.1; the product does not sell attention. |
| Real-time Waze data, proprietary traffic and scraped community feeds | Pekwaab uses its own reports and open data; proprietary data has no license and cannot be a dependency. |
| Automatic exchange-rate refresh | The driver sets a manual rate; automatic refresh stays a tracked TODO (R38). |
| Peer-to-peer hazard mesh (WebRTC or libp2p) | Backend sync and the offline queue come first; P2P is a later transport behind the same port. |
| Live OBD-II telemetry, trip history and dashboards | The forecast and navigation work without live telemetry; telemetry is a post-v0.0.1 direction. |
| Fleet management, dispatch and multi-driver sessions | The product targets one driver and one active vehicle per session. |
| Progressive route-pack generation and CDN delivery | Route-area caching under the coverage rule is in scope; progressive packs are deferred. |
| Conversations with a general assistant or LLM | Voice is limited to navigation commands and search. |
| Schema migrations, backfills and compatibility shims | Alpha databases are disposable until 1.0.0 (owner decision). |

## S1 acceptance constraint

S1 is the only enabled acceptance scenario. It proves the route, the energy forecast and the driven
execution, including the GPS and speed comparison.

S1 configuration:

- Route: Praia das Fontes to Morro Branco, Beberibe-CE, same country.
- Vehicle: one electric `car-mg4`, full battery, no stops.

Rules:

- Only S1 runs. S2-S4, medium M1-M4 and large L1-L2 are planned and must not run before the owner
  approves S1.
- Evidence per run: `artifacts/S1/car-mg4.webm`, `artifacts/S1/car-mg4.log`,
  `artifacts/S1/car-mg4.txt` and `artifacts/S1/report.json` with the GPS/speed comparison.
- The video must show the driven journey, including progress, speed and the GPS comparison, not only
  the planning screen.
- Before a new run, move the previous results to `artifacts/last-run/`. Keep only one previous run.
- Cars are `car-mg4` and `car-kwid`. Start a car container only when the active scenario needs it.
- S1 becomes runnable when the app can plan the route and follow it in the simulator (Marco 5). Until
  then no deployment happens and the milestone evidence is the fixture suite plus the mock demo. From
  the first S1-capable build, no push or deploy happens without a green S1 run.
- A failing S1 blocks push and deploy until it is fixed or the owner explicitly waives it.
- The owner approves the S1 evidence before any other scenario is enabled.

## Changing this scope

A new feature, milestone or exclusion needs an owner decision recorded in `docs/design/DECISIONS.md`,
then an update to this document, before implementation starts. A behavior change follows the AGENTS.md
order: spec and fixture first, domain tests second, owner approval third, adapters and UI last.
