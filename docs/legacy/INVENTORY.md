# Legacy capability inventory (big-bang reset)

Status: **draft for the architect and the owner.** Read-only analysis. Nothing here authorizes a
deletion, a port or a commit.
Owner decision: **D1 — big-bang** (`docs/design/DECISIONS.md`). The old implementation is **reference
only** and is deleted after the `pre-reset-0.0.1` tag and archive branch exist on `origin`.

> **Reference only. Do not copy.**
> `crates/`, `web/`, `android/`, `ios/`, `deploy/` and `scripts/` are evidence of what the product had
> to do, not a base to extend, not a source of files to paste, and not an architecture to preserve.
> Every rule below is re-derived from behavior and re-implemented behind a port in the target
> architecture. No source file from the old tree or from Organic Maps is copied into Pekwaab.

## How to read this document

Decision vocabulary (the four words the owner asked for, plus two the analysis needs):

| Decision | Meaning |
|---|---|
| **Preserve as requirement** | The user outcome, rule or acceptance criterion survives into `docs/` + `spec/`; the implementation is rebuilt from zero. |
| **Reuse behavior** | A specific formula, ordering rule or protocol behavior is worth re-deriving; the old code is read for evidence, then reimplemented behind a port with a fixture. No file is copied. |
| **Reference-only** | Read it to understand the domain; the new design owns the capability and may choose a different provider/technology. |
| **Data format** | A file, payload or schema shape that survives because clients, fixtures or migration depend on it. |
| **Drop** | Not carried into the target tree. |
| **Unknown** | Needs a spike before a decision; name the spike. |

Every section follows the same fields: user outcome, requirements, current Pekwaab evidence, Organic
Maps reference, decision, why, license, Pekwaab mapping (runtime + domain/use case/port), cost, risk,
and what must **not** be carried over.

## Evidence base

Observed on 2026-12-03 in the working tree at commit `ad94cdf7` (`main`, dirty: `AGENTS.md`,
`.gitignore` modified and `docs/` additions untracked). The `pre-reset-0.0.1` tag and archive branch
did **not** exist locally or on `origin` at observation time, so the deletion packet is not yet valid
(`docs/design/RESET_PLAN.md`, "What must exist before deletion").

Sampled, not exhaustively scanned:

- `crates/` — 17,538 Rust lines (domain 6,782; services 5,090; adapters 4,884; WASM bridge 121);
  173 `#[test]` functions.
- `web/src` — 14,694 TS/TSX lines; `App.tsx` 705, `api.ts` 706, `RoutePlannerPanel.tsx` 1,521,
  `VehicleForm.tsx` 667, `MapCanvas.tsx` 517; i18n 3,687 (8 catalogs); offline 1,575; **no unit-test
  file** (`*.test.*` / `*.spec.*` absent).
- `android/app/src` — 12,192 Kotlin lines (excluding `build/`); 130 `@Test`; 7 locale resource folders
  plus the default.
- `ios/` — 11,934 Swift lines; 11 test files in `PekwaabClient/Tests`.
- `deploy/` — 3,951 YAML/shell/mjs lines, including the S1 acceptance harness.
- Organic Maps at `~/dsv/organicmaps`, HEAD `6948612183` (2026-11-25), Apache-2.0 with a separate
  data license. The fork (`fork` remote = `teintinu/organicmaps`) carries, in this clone, only the
  hazard chain (`ev/14`..`ev/16` plus `deploy/hazardd`, ~6,500 lines including the Rust service) and
  the PBEV vehicle catalog importer (`ev/13`, 1,228 lines). Branches `ev/01`..`ev/12` point at the
  upstream base commit `8b0cefb0b2` with clean worktrees and no unique commits: the
  energy/charging/vehicle-profile work their names suggest is **not present in this clone**. Do not
  plan around it as if it were.

Not read, by design: build output (`target/`, `dist/`, `.build/`, `android/.../build/`), Organic Maps
`3party/`, and its `data/` binaries. No Organic Maps build was run and its tree was not modified.

## Summary

| Decision | Capabilities |
|---|---:|
| Preserve as requirement | 11 |
| Reuse behavior | 5 |
| Reference-only | 6 |
| Unknown (spike) | 1 |
| Data formats carried | 5 |
| Dropped items (list below) | 9 |

Two old requirements are dropped outright, without a replacement capability: **R7** (the old
`AGENTS.md` is replaced by the new operating contract) and **R28** (the Playwright benchmark is
superseded by the S1 acceptance harness). They appear as `drop` in the requirement table.

The five **reuse-behavior** capabilities are the ones where the old code encodes a rule that is easy
to get subtly wrong and expensive to rediscover: the road-load energy model with grade, the charging
feasibility/compatibility filter, the station→region→unknown price precedence, hazard TTL/dedupe/alert
geometry, and the ELM327/OBD-II parsing rules. They are still **not copied**: each becomes a fixture in
`spec/fixtures/` plus a domain use case in every runtime that needs it.

## Capability matrix

| # | Capability | Requirements | Decision | Target runtime |
|---|---|---|---|---|
| 1 | Map rendering, camera, day/night | D2, R20, R41 | reference-only | web-ts, android-kotlin, ios-swift |
| 2 | POIs, layers and next stops | R15, D2, R41 | preserve as requirement | shared-spec, backend-rust, all clients |
| 3 | Routing and route sessions | R1, R29, R41 | reference-only | backend-rust, all clients |
| 4 | Search and geocoding | R2, R41 | reference-only | backend-rust, all clients |
| 5 | Energy, altitude and grade | R6, R32, R33 | reuse behavior | shared-spec, all four domains |
| 6 | Charging plan and connectors | R15, R34 | reuse behavior | backend-rust |
| 7 | Charging/fuel prices | R34 | reuse behavior | backend-rust, web-ts |
| 8 | Currencies and reference currency | R36, R37, R38 | preserve as requirement | shared-spec, all clients |
| 9 | Offline packs, coverage, cache | R13, R25, AGENTS offline rules | preserve as requirement | shared-spec, all clients |
| 10 | Hazards: report, vote, alert, sync | R16, R19 | reuse behavior | shared-spec, backend-rust, all clients |
| 11 | OBD-II telemetry | R5, R43 | reuse behavior | shared-spec, android-kotlin, ios-swift |
| 12 | Android Auto | R3 | reference-only | android-kotlin |
| 13 | CarPlay | R4 | reference-only | ios-swift |
| 14 | Localization | R10, R40, AGENTS language rule | preserve as requirement | shared-spec, all clients |
| 15 | Settings, vehicles, units | R39, R42, R43 | preserve as requirement | shared-spec, all clients |
| 16 | Acceptance S1 | R44..R47 | preserve as requirement | acceptance harness |
| 17 | Traffic and traffic signals | R16-adjacent, R26 | preserve as requirement | backend-rust, all clients |
| 18 | Tolls | R26 | preserve as requirement | backend-rust, all clients |
| 19 | Saved places | R21 | preserve as requirement | shared-spec, all clients |
| 20 | P2P hazard/traffic swarm | R19, R22, Q1, Q2 | unknown | backend-rust, web-ts |
| 21 | Feature flags and personal KV | R12, R17, R18 | preserve as requirement | backend-rust |
| 22 | Simulator, tracking HUD, voice | R30, R2, R3 | preserve as requirement | acceptance harness, all clients |
| 23 | Deploy, DNS, TLS, alpha/beta | R11, R14, R23, R27 | reference-only | devops |

---

## 1. Map rendering, camera and day/night

**User outcome.** A fullscreen map with the vehicle marker, a recenter control, a readable
day/night map, and enough performance to follow a route while driving.

**Current Pekwaab evidence.**
- `web/src/components/MapCanvas.tsx:112-124` builds a Leaflet 1.9.4 map, a raster
  `L.tileLayer` from `VITE_TILE_URL` (default `https://tile.openstreetmap.org/{z}/{x}/{y}.png`),
  circle markers for hazards/traffic, polylines for route and track (`:268-380`).
- Attribution is assembled from a hardcoded OSM prefix plus a translated suffix
  (`MapCanvas.tsx:28-29`, `:121`, `:188-191`).
- `web/package.json` — Leaflet + React 19 + Vite PWA; no vector-tile renderer, no MapLibre.
- **Day/night map styling does not exist** in the old PWA: only Tailwind `dark:` chrome. Marco 1
  requires day/night, so this is a new capability, not a legacy one.
- Recenter/permission failure UX (R20) exists and is worth preserving as a requirement:
  `docs/TODO.md:25-31` and `REQUIREMENTS.md:41` (`MapCanvas.tsx` location dialog).
- Android/iOS: `android/.../ui/map/MapScreen.kt`, `MapOverlay.kt`, `MapPalette.kt`;
  `ios/App/Views/HomeView.swift` with a custom map view.

**Organic Maps reference.** `libs/drape`, `libs/drape_frontend`, `libs/shaders` (47,601 lines of
`drape_frontend`), `data/styles/default/{light,dark}`, `data/drules_*.txt`. This is a C++ GPU
renderer; it is not a candidate for porting.

**Decision: reference-only.**

**Why.** The renderer is the least portable and most expensive part of Organic Maps, and the old web
map is a demo stack. The reset gets more from a maintained renderer (MapLibre/maplibre-native or a
platform map) than from any of this code. What must survive is the **behavior**: fullscreen map,
vehicle marker, recenter, day/night, visible attribution, and a permission-failure explanation
instead of a disabled button.

**License.** Leaflet is BSD-2-Clause (dependency, not copied). OSM tiles are ODbL data served under
the OSM tile usage policy; Organic Maps styles are Apache-2.0 and its map data carries the separate
data license.

**Pekwaab mapping.**
- Runtime: web-ts (`packages/ui-domain`, `packages/ui-web`), android-kotlin (`native/android`),
  ios-swift (`native/ios`).
- Port: `MapViewportPort` (camera center/zoom/bearing, fit bounds, follow mode, overlay add/remove,
  theme light/dark) and `LocationPort` (already planned for geolocation/permissions).
- Use cases (UI actions, business names): `RecenterOnDriver`, `SetMapTheme`, `FollowRoute`,
  `ShowOverlayLayer`; the tap handler translates a tap into one of these, never `onClick` in a use
  case name.
- Spec: a UI-state fixture per theme and follow mode; no screenshot tests in the domain.
- Adapter: MapLibre (web + iOS) and maplibre-android or Google Maps; a fake viewport for tests.

**Cost.** L (2–4 weeks for three clients). **Risk.** Provider choice, offline interplay (see §9),
Android Auto/CarPlay surfaces (§12, §13), performance on low-end phones.

**Do not carry over.** The Leaflet component structure, the tile layer as the offline mechanism, raw
`L.*` types in domain code (`web/src/geo.ts:1` imports `LatLngBounds` from `leaflet`), or the
hardcoded attribution string. Attribution becomes a localized, data-driven requirement.

## 2. POIs, layers and next stops

**User outcome.** The driver can see the POI types they care about (fuel/charging, food, lodging,
restrooms, traffic lights, hazards) and can add the next useful stop without losing the route.

**Requirements.** R15 (Sygic-style next stops), D2 (POI layers + show/hide toggles in Settings),
R41 (compact planner).

**Current Pekwaab evidence.**
- `crates/domain/src/use_cases/find_upcoming_places.rs:9-14` — at most `MAX_UPCOMING_PLACES = 4`,
  1,500 m corridor, 50 m minimum ahead; fuel/charging follows the vehicle kind; a planned stop is
  always kept (`:14-20`).
- `crates/domain/src/use_cases/insert_next_stop.rs` — inserts after the origin and re-plans while
  keeping the destination.
- `crates/adapters/places/src/amenities.rs` — static demo amenity list and an Overpass JSON parser.
- `web/src/components/UpcomingStops.tsx`, `SearchPanel.tsx`, `web/src/api.ts:567-577` (`PlaceKind`:
  fuel, charging, food, parking, lodging, shop, attraction, other).
- There is **no POI layer with per-type visibility** in the old web map; POIs appear through search
  results and the upcoming-stops panel.
- Data: `docs/STATUS.md:9` — 17,636 PostGIS amenities, 32 with a price.

**Organic Maps reference.** `data/categories.txt` (22,469 lines), `data/categories_brands.txt`,
`data/categories_cuisines.txt`, `data/types.txt`, `libs/indexer/categories_*.cpp`, and drawing rules
`data/drules_*.txt`. This is a mature POI taxonomy and icon/draw-rule system.

**Decision: preserve as requirement** (behavior), with the next-stops selection rule treated as
reuse-behavior evidence.

**Why.** The four-stop rule, the corridor and the "planned stop always wins" exception are product
decisions that must be reproduced exactly and must not drift between clients. The OM taxonomy is too
large to copy and is tied to its own type system; Pekwaab needs a small, curated category set with
translations, not 22k lines.

**License.** OM categories/strings are Apache-2.0 source; the icons and map data are not freely
copyable (some icons © My.com B.V.; see `NOTICE`). ODbL applies to OSM-derived POI rows.

**Pekwaab mapping.**
- Runtime: shared-spec + backend-rust (`FindUpcomingPlaces`) + all clients for display.
- Entities: `PoiCategory` (stable IDs, not translated names), `UpcomingPlace`, `PoiLayer`.
- Use cases: `SelectNextStop`, `ReorderStops`, `SetPoiVisibility`, `FindUpcomingPlaces`.
- Ports: `AmenityPort` (bbox + category → candidates), `PlacesPort` (search, §4).
- Adapter: PostGIS/OSM extract; forbidden fallback to Overpass in production (Q4 answered: self-host).
- Fixtures: `spec/fixtures/poi/upcoming-*.json` covering the 4-item cap, the planned-stop exception,
  a category with no candidates, and a corridor edge.

**Cost.** M (1–2 weeks). **Risk.** Category drift, translation of names, data licensing.

**Do not carry over.** The static São Paulo demo lists (`StaticAmenities::demo`, `StaticPlaces`),
the Overpass dependency, or the `PlaceKind` enum as a closed set without a category registry.

## 3. Routing and route sessions

**User outcome.** A route through waypoints with distance, duration, geometry and turn instructions,
plus ordered stops and recalculation while driving.

**Current Pekwaab evidence.**
- `crates/domain/src/use_cases/plan_route.rs:7-32` — at least 2 and at most `MAX_WAYPOINTS = 25`
  waypoints; the domain validates the request and the provider answer; the graph belongs to the
  provider.
- `crates/adapters/osrm/src/lib.rs:7-60` — `StraightLineRouting` demo provider (70 km/h, no road
  network) next to `OsrmRouting` (`/route/v1/driving`).
- `docs/API.md:122-155` — route response shape (`geometry`, `distance_m`, `duration_s`, optional
  `steps` with `maneuver`/`modifier`/`road_name`); clients must localize the instruction instead of
  showing the provider's English sentence.
- `docs/REQUIREMENTS.md:34` (R29) and `crates/domain/src/entities/route_session.rs` (224 lines) —
  route sessions: main route + active sub-route, ordered stops, alternatives, 3 min / 3 h
  recalculation (ADR 0006).
- `docs/TODO.md:66-72` — route options ("avoid highways/tolls/ferries") are UI-only today and the
  adapter does not honor them; "avoid unpaved" stays disabled without a surface dataset.

**Organic Maps reference.** `libs/routing` (A*, cross-MWM, turn generation, `checkpoint_predictor`,
`absent_regions_finder`), `libs/routing_common` (2,049 lines: car/bicycle/pedestrian models,
`car_model_coefs`). Offline, on-device, no server.

**Decision: reference-only.**

**Why.** Pekwaab's routing is a server capability (OSRM/Valhalla) plus a client presentation layer.
The OM router is a portable offline graph engine with a large data pipeline; adopting it would
recreate the offline-first map problem the reset is trying to avoid for 1.0. Keep the OM behavior
insights (turn instruction taxonomy, checkpoint prediction, absent-region warnings) as requirements,
not code.

**License.** Apache-2.0 (OM). OSRM is BSD-2-Clause; OSM data ODbL.

**Pekwaab mapping.**
- Runtime: backend-rust (`RouteTrip`), all clients for display.
- Entities: `Route`, `RouteSegment`, `RouteStep`, `Maneuver`, `RouteSession`.
- Ports: `RoutingPort` (`route(waypoints, options) -> Route`, typed errors).
- Use cases: `PlanRoute`, `RecalculateRoute`, `SelectRouteAlternative`, `ReorderStops`.
- Adapter: OSRM first (already proven), Valhalla if route options must be honored server-side.
- Fixtures: `spec/fixtures/routing/*.json` for waypoint limits, option flags, empty steps, and the
  "provider error never becomes a straight line silently" rule.

**Cost.** M (1–2 weeks backend + client presentation). **Risk.** Route options enforcement, offline
routing (deferred), provider data licensing.

**Do not carry over.** The straight-line demo provider as a production default, the 25-waypoint limit
unless re-approved, or the client-side instruction strings.

## 4. Search and geocoding

**User outcome.** The driver searches for a place by **name** and gets a selectable result; raw
latitude/longitude is never part of the normal flow.

**Current Pekwaab evidence.**
- `crates/domain/src/use_cases/search_places.rs` (115 lines); `crates/adapters/places/src/lib.rs`
  (`StaticPlaces` demo, `NominatimSearch` for a Nominatim/Photon `/search` endpoint).
- `docs/API.md:157-168` — `q` 2–120 characters, `limit` 1–20, optional lon-first `bbox`, kinds list.
- `web/src/components/SearchPanel.tsx`; `docs/TODO.md:25-31` (P0) — the planner still exposes raw
  latitude/longitude grids and they must be removed from the normal UI on all three clients.

**Organic Maps reference.** `libs/search` (38,547 lines: ranker, categories cache, cuisine filter,
approximate string matching, cities boundaries), offline index.

**Decision: reference-only.**

**Why.** Search is a server/geocoder concern with a different data source (Nominatim/Photon or a
self-hosted Pelias). The OM ranking algorithms are interesting but tied to its MWM index format.

**License.** Nominatim data is OSM/ODbL; Photon is Apache-2.0; OSM search results must keep
attribution.

**Pekwaab mapping.**
- Runtime: backend-rust; clients consume `PlaceSearchPort` through the API.
- Entities: `Place`, `PlaceKind`, `GeoBox`.
- Port: `PlaceSearchPort` (query, optional bbox, limit, timeout).
- Use cases: `SearchPlaces`, `SelectDestination`.
- Fixtures: query length limits, empty results, bbox filtering, provider timeout → typed error.
- Client rule: results are addressed by ID/name; coordinates appear only behind an explicit
  diagnostic surface.

**Cost.** S–M. **Risk.** Geocoder privacy and rate limits; name-only search needs a fallback for
rural addresses.

**Do not carry over.** Demo place lists, provider-specific JSON in domain types, or coordinate inputs
in the primary planning UI.

## 5. Energy, altitude and grade

**User outcome.** Before and during a trip the driver sees energy in the right unit (kWh, L, kg) and
a cost, with elevation taken into account; a climb costs more than a flat road.

**Current Pekwaab evidence.**
- `crates/domain/src/use_cases/estimate_energy.rs:22-37` — the model is explicit: road-load
  `F_roll = m·g·Crr·cos(grade)`, `F_grade = m·g·sin(grade)`, `F_aero = ½·ρ·CdA·v²`,
  `E_wheel = (F_roll + F_grade + F_aero)·distance`, drivetrain efficiency 0.88, recuperation 0.60,
  aux 300 W, petrol 8.9 kWh/L, engine 0.28. Constants are public and named (`:11-18`).
- `:93-118` — electric returns Wh (with recuperation on negative wheel work); combustion/hybrid
  return litres; hybrid is planned as combustion for v0.0.1 (`:110`).
- `:120-126` — state of charge after the trip.
- Tests encode the acceptance intuition: `climbing_costs_more_than_flat` asserts > 400 Wh extra for
  100 m of climb at 1,900 kg (`:181-197`); `missing_altitude_means_flat_grade` (`:215-235`).
- `AGENTS.md:236` states altitude is not optional. `docs/architecture.md:218` only records the 3 km
  offline corridor, which is why the altitude rule must be re-stated in the new spec.
- The old web obtains the same rule through WASM (`web/src/wasm.ts:1-20`), which D4 removes.

**Organic Maps reference.** `libs/indexer/altitude_loader.hpp` (per-point altitudes stored in the map
data), `libs/routing/geometry.cpp:76-116` (loads altitudes per road edge),
`libs/routing/edge_estimator.cpp:95-172` (climb penalties: pedestrian/bicycle speed penalties,
`GetCarClimbPenalty` returns 1.0 — **OM does not model car energy on grade**), `libs/terrain`.
OM is the reference for the elevation **data pipeline**, not for the car energy model.

**Decision: reuse behavior.**

**Why.** This is the highest-value rule in the old tree: it is small, exact, testable, and wrong
implementations are hard to spot (missing grade, wrong unit, recuperation sign). It must become one
fixture suite executed by Rust, TypeScript, Kotlin and Swift. Pekwaab's model is more complete for
cars than OM's routing penalty.

**License.** The formula is physics; the implementation is Pekwaab's own MIT code. No OM code is
needed. If elevation data comes from SRTM/ASTER/Copernicus, the data license applies (OM documents
these in `DATA_LICENSE.txt`).

**Pekwaab mapping.**
- Runtime: shared-spec + `backend-rust`, `web-ts`, `android-kotlin`, `ios-swift`.
- Entities: `VehicleProfile`, `EnergySource` (electric, gasoline, ethanol, diesel, cng),
  `RoutePoint` (altitude nullable), `EnergyEstimate`, `EnergyBreakdown`, `Grade`.
- Use cases: `EstimateEnergy`, `ForecastTrip` (§7/§8).
- Ports: none for the pure function; `ElevationPort` when a route has no altitudes (DEM lookup) and
  `ClockPort` for timestamps.
- Constants and units are part of the spec: kWh, L, kg, metres, m/s, epoch ms; never mixed.
- Fixtures: `spec/fixtures/energy/{flat,climb_100m,descent,missing_altitude,combustion,hybrid}.json`
  with exact expected values (not "greater than") so drift fails loudly.

**Cost.** S–M (3–6 days across four runtimes). **Risk.** Floating-point tolerance in fixtures; DEM
availability; negative/zero timestamps.

**Do not carry over.** The WASM bridge (`crates/domain-wasm`, `web/src/wasm.ts`), the `f64`
`timestamp_ms` mix with route timestamps, or the TODO in
`web/src/offline/hazardQueue.ts:18-19` where a domain constant is mirrored by hand.

## 6. Charging plan and connector compatibility

**User outcome.** An electric trip is feasible with charging stops the car can actually use: a
connector it supports, enough power, a reserve that is never breached.

**Current Pekwaab evidence.**
- `crates/domain/src/use_cases/plan_charging.rs:9-12` — 100 km station corridor,
  `DEFAULT_MAX_CHARGE_PERCENT = 80`.
- `:37-39` — explicitly "greedy, farthest reachable", "a DP/RCSP planner replaces it once the domain
  spec is approved".
- `:124-193` — reserve-based reachability, farthest reachable station, connector match against
  `vehicle.connectors` (falling back to the legacy single `connector`), `power_kw > 0`, charge time
  capped by the vehicle's `max_charge_power_kw`, target SoC 80/95/100, max 20 iterations.
- `:276-286` — no stations means `feasible: false`, not an error.
- Inconsistency to resolve before any port: `CORRIDOR_M` is 100 km (`:10`) while the test comment at
  `:239` says "3 km corridor". The product corridor must be decided in the spec, not inherited.
- `docs/STATUS.md:9-11` — PostGIS stations with connector and max-power filtering; coverage limited
  to São Paulo in alpha. `docs/ACCEPTANCE_ALPHA.md:26-29` lists the corridor as a blocker.

**Organic Maps reference.** The fork's `ev/03-charging-providers` branch has no commits in this clone;
OM itself has no EV charging planner. Only generic routing infrastructure applies.

**Decision: reuse behavior** for the invariants (reserve never breached, connector and power
compatibility, infeasible is a state not an error, deterministic tie-breaking). The greedy algorithm
itself is **not** carried: it is marked temporary in its own doc comment.

**Why.** The invariants are what users feel; the algorithm is knowingly suboptimal (it can pick a
slow charger and does not optimize total time). The target should decide between a DP/RCSP planner
and a simpler "fastest feasible" rule **before** code, with fixtures for the same corridor.

**License.** Pekwaab MIT; station data from OCM/OSM has its own attribution (OCM data is ODbL under
OSM terms for the OSM-derived subset; check each provider).

**Pekwaab mapping.**
- Runtime: backend-rust (`PlanCharging`), shared spec for the invariants.
- Entities: `ChargingStation`, `ConnectorType`, `ChargingStop`, `ChargingPlan`.
- Ports: `ChargingStationPort` (bbox → stations with connector/power/price/availability).
- Use cases: `PlanCharging`, `CheckTripFeasibility`.
- Fixtures: no station, station beyond reach, wrong connector, low power, reserve boundary, planned
  stop forced.
- Spike: choose the planner (DP over reachable stations vs. greedy + look-ahead) and measure total
  time on the S2 corridor.

**Cost.** M. **Risk.** Data coverage outside large cities; connector vocabulary (CCS2, Type 2,
CHAdeMO, NACS, Schuko) must be canonical and shared with vehicles.

**Do not carry over.** The greedy loop, the 20-iteration cap, or the in-domain station fetch
(`stations_bbox` over a 1.35x padded bbox with a `0.05°` pad).

## 7. Charging and fuel prices (station → region → unknown)

**User outcome.** The forecast shows a cost per energy source, using the station price when known and
a regional average otherwise; when neither exists the cost is **unknown**, never zero.

**Current Pekwaab evidence.**
- `crates/domain/src/use_cases/forecast_trip.rs:56-125` — one row per energy source; unit by source
  (`kwh`, `kg`, `l`); consumption per source with a legacy fallback; price lookup; `cost_cents`
  null + `unknown` list when missing; `price_source` ∈ `station`/`region`/`unknown`;
  `total_cost_cents` is `None` unless every line is known; mixed currencies never summed
  (`:109-113`, `:130`).
- `docs/API_FORECAST.md:44-55` — the same rules as a public contract.
- `crates/adapters/postgis/src/lib.rs:413-486` — amenities with `price_per_unit` and
  `price_currency`; `:535-621` — `region_energy_prices` and the regional fallback query.
- `docs/STATUS.md:9` — 32 station prices imported; fuel prices mostly regional
  (`docs/TODO.md:45-49`, P0).
- `web/src/money.ts` formats the total through `convertBrl` (see §8, known defect).

**Organic Maps reference.** None for pricing. `data/categories.txt` only names fuel/charging POIs.

**Decision: reuse behavior.**

**Why.** The precedence and the "unknown is not zero" rule are exactly the kind of rule that drifts
between backend and three clients. They must be fixtures, not prose. The data plumbing (PostGIS
columns) is a data format worth keeping while the alpha data lives.

**License.** Prices collected from OSM/OCM carry their source attribution; paid third-party APIs
(ADR 0005) must be licensed before use. Do not scrape.

**Pekwaab mapping.**
- Runtime: backend-rust (resolution), shared spec for the fallback chain.
- Entities: `EnergyPrice {source, price_per_unit, currency, origin}`, `PriceResolution`.
- Ports: `StationPricePort`, `RegionalPricePort`, `CurrencyRatePort` (§8).
- Use cases: `ResolveEnergyPrice`, `ForecastTrip`.
- Data format: `amenities.price_per_unit`, `region_energy_prices(region_code, source,
  price_per_unit, unit, currency, updated_ms)`.
- Fixtures: station hit, region hit, both missing, zero price (invalid), mixed currency.

**Cost.** M (backend + importer). **Risk.** Sparse fuel data; currency of imported prices; stale
regional averages.

**Do not carry over.** The demo station prices, the "one row per price" assumption without a
timestamp, or the `price_source` string set without a type.

## 8. Currencies and reference currency

**User outcome.** The driver picks a reference currency and a manual rate; every approximate cost is
shown in it; missing conversion keeps the cost unknown.

**Current Pekwaab evidence.**
- `web/src/money.ts:10` — `CURRENCIES` (BRL, USD, EUR, GBP, ARS, CLP, PYG, UYU), settings in
  `localStorage`, default BRL/1.0.
- `:29-31` — `convertBrl(amount, settings) = amount * brlRate`, i.e. **BRL is assumed**.
- `:34-54` — `fetchBrlRate` tries `open.er-api.com` then `frankfurter.app`; 24 h max age
  (`RATE_MAX_AGE_MS` at `:54`).
- `docs/REQUIREMENTS.md:55-64` — R36/R37/R38; `docs/TODO.md:39-43` (P0 #4) documents the defect:
  the PWA formats a station price in a non-BRL currency as if it were BRL.
- `docs/API_FORECAST.md` returns `currency` per line and a top-level `currency`.

**Organic Maps reference.** None.

**Decision: preserve as requirement** (the defective implementation is reference-only).

**Why.** Money rules are small but politically visible: a converted zero or a mixed-currency total is
a trust bug. The target must model money as `{amount_minor, currency}` with explicit conversion, and
the unknown state must be a first-class value, not a nullable number.

**License.** Exchange-rate sources have terms of use; the free endpoints used today are acceptable
for alpha only if their terms allow it — check before production. Automatic refresh remains a TODO
(R38), not a v1 requirement.

**Pekwaab mapping.**
- Runtime: shared-spec + client domains (display) and backend (cost lines).
- Entities: `Money {minor_units, currency}`, `ExchangeRate {base, quote, rate, as_of}`, `CostState`
  (`known` | `unknown` | `needs_rate`).
- Port: `CurrencyRatePort` (`rate(base, quote) -> Result<ExchangeRate>`), fake returns a fixed table.
- Use cases: `ConvertCost`, `SetReferenceCurrency`, `SetManualRate`.
- Fixtures: same currency, known rate, missing rate, zero rate (invalid), mixed currencies.
- UI rule: never render `0` for unknown; render "unknown" in every locale.

**Cost.** S (2–4 days). **Risk.** Rate provider terms, rounding, tax-inclusive vs exclusive prices.

**Do not carry over.** `convertBrl`, the `brlRate`-as-global-rate model, or localStorage as the
source of truth for money settings (it becomes a port).

## 9. Offline packs, coverage and cache

**User outcome.** The driver can download the area or corridor for a route, see what is stored
(size, last use), be told when data is cached, and delete it with its dependents.

**Current Pekwaab evidence.**
- `crates/domain/src/use_cases/offline_coverage.rs:8-10` — route bbox padded by
  `DEFAULT_CORRIDOR_KM = 3.0`, longitude padding scaled by latitude. This is the AGENTS rule.
- `crates/domain/src/use_cases/plan_route_pack.rs:9-11` — graded bands near 200 km / mid 800 km,
  1.35 tile overlap, byte cap (ADR 0003, still "proposed").
- `crates/domain/src/entities/offline_asset.rs:8-37` — asset kinds (map_area, route, hazards,
  traffic, other), `dependencies`, and the rule that deletion removes dependents transitively.
- `crates/domain/src/use_cases/plan_offline_removal.rs` (194 lines) — removal order.
- `web/src/offline/` (1,575 lines) — library registry persisted in one JSON document
  (`library.ts:15-42`), tile downloader with zooms 15..11 and a 2,000-tile cap
  (`offlineTiles.ts:5-16`), route/traffic/hazard/vehicle caches, preload, removal.
- `docs/adr/0001-offline-maps.md` — accepted: raster tiles now, PMTiles later; **the ADR itself
  states the public OSM tile service forbids bulk downloads**, so the current pre-download is a demo
  path.
- `docs/STATUS.md:40-42` and `docs/TODO.md:76-83` list PMTiles, sliding window, cache limits, CDN and
  the S3 mirror as open.

**Organic Maps reference.** `libs/storage` (16,600 lines: country tree, downloader queue, diff
schemes, background downloading), `data/countries.json`, `libs/mwm_diff`. This is the mature model
for offline regions with dependencies and updates.

**Decision: preserve as requirement** for the behavior (coverage rule, dependency-aware removal,
explicit sizes, cached-data disclosure, storage limits). The tile downloader is **drop** as a
production mechanism.

**Why.** Offline is first-class (`AGENTS.md:24-30`). What must survive is the rule set, not the
2,000-tile hack. `data/countries.json`/`countries_meta.txt` is a useful reference for a region
hierarchy, but the OM pack format and its diff scheme are tied to MWM.

**License.** Bulk-downloading `tile.openstreetmap.org` violates the OSM tile usage policy — do not
carry that path into production. Self-hosted tiles (ADR 0001 option 1) or PMTiles are fine; OSM data
requires attribution and share-alike. OM's `DATA_LICENSE.txt` documents the terrain/elevation sources.

**Pekwaab mapping.**
- Runtime: shared-spec + client domains; backend later for pack generation.
- Entities: `OfflineAsset`, `OfflineCoverage`, `RoutePackPlan`, `RemovalPlan`, `CacheState`.
- Ports: `OfflineStoragePort` (put/get/size/delete/list), `MapPackPort` (download archive with
  progress, resume, cancel), `StorageQuotaPort`, `ClockPort`.
- Use cases: `PlanOfflineCoverage`, `PlanRoutePack`, `DownloadArea`, `RemoveAsset`,
  `DescribeCache` (age + source of displayed data).
- Fixtures: corridor sizing (lat-scaled), dependent removal, quota exceeded, partial download resume,
  "cached data" labeling.
- Data format: PMTiles archives and a manifest with region id, version, bytes, bbox, zooms.

**Cost.** L (3–5 weeks for a real pack pipeline). **Risk.** Storage, tile generation, CDN, and the
Android native map choice (MapLibre view vs WebView).

**Do not carry over.** The raster bulk-download path, the 2,000-tile cap as a product rule, the
`localStorage` registry as the source of truth, or a single-JSON registry without size/versioning.

## 10. Hazards: report, vote, alert, offline sync

**User outcome.** A driver reports a hazard in one tap; nearby drivers get an alert ahead of them;
reports work offline and never duplicate; denial hides abuse.

**Current Pekwaab evidence.**
- `crates/domain/src/entities/hazard.rs:9-43` — dedupe radius 100 m; kinds and TTLs (accident 1 h,
  hazard 6 h, pothole 90 d, closure/construction 7 d, stopped vehicle 30 min, flooding 12 h,
  debris/animal 3 h); **no `police` kind**, with the reason in the doc comment (`:12-15`).
- `:62-120` — creation with TTL, `is_visible`, `is_duplicate`, `confirm` (+0.1, cap 1.0),
  `deny` (−0.4, floor 0).
- `crates/domain/src/use_cases/evaluate_hazard_alerts.rs:8-16` — look-ahead 800 m default, max
  5,000 m, 60° cone, max 5 alerts, nearest first.
- `crates/domain/src/use_cases/sync_offline.rs:9-32` — `MAX_UPLOAD_ATTEMPTS = 5`, oldest-first,
  successes leave the queue, failures increment `attempts`.
- `docs/API.md:69-99` — kinds, TTL shape, `Idempotency-Key` semantics: replay returns the original
  hazard and adds no confirmation.
- `crates/adapters/sqlite/src/hazard.rs` — JSON payload + query columns.
- Web: `web/src/offline/hazardQueue.ts` (IndexedDB; **mirrors** `MAX_UPLOAD_ATTEMPTS` by hand,
  `:18-19` warns it is a copy), `hazardCache.ts`, `useHazardAlerts.ts`, `HazardAlertBanner.tsx`,
  `HazardPopup.tsx`, `HazardReportPanel.tsx`.
- Native duplicates: `android/.../guidance/HazardAlertTracker.kt`,
  `ios/PekwaabClient/Sources/.../HazardAlertTracker.swift` — the same cone/lookahead rule written
  three times. This is the drift the reset must remove.

**Organic Maps reference.** The fork's hazard chain is committed in this clone and is the closest
sibling: `ev/14-hazard-service` (`server/hazardd`: 4,383 lines — Rust service, Postgres
schema/migrations and tests, `src/domain.rs`, `src/api.rs`), `ev/15-hazard-client` (Android API
client, 615 lines),
`ev/16-hazard-ui` (Android list/report/vote/map overlay). Upstream OM has no community hazard layer.

**Decision: reuse behavior.**

**Why.** TTLs, dedupe radius, confidence movement, cone/lookahead and idempotent replay are product
rules with legal and safety impact; they belong in `spec/` with fixtures. The fork's service is
useful evidence for the wire API and for the Android UX, but it is a parallel implementation and a
different architecture (per the reset it is reference-only).

**License.** Apache-2.0 (OM + fork). ODbL does not cover user-generated reports, but the privacy
policy must cover location history; a report is personal data. `police` exclusion is a product/legal
decision, keep it documented.

**Pekwaab mapping.**
- Runtime: shared-spec + backend-rust (`ReportHazard`, `VoteHazard`, `ListHazards`,
  `EvaluateHazardAlerts`) + clients.
- Entities: `Hazard`, `HazardKind` (closed set, TTL in the domain), `HazardAlert`, `PendingReport`
  (`idempotency_key`, `attempts`, `created_at`).
- Ports: `HazardRepositoryPort` (bbox, upsert, idempotency lookup), `HazardSyncPort` (upload with
  key), `ClockPort`, `IdGeneratorPort`.
- Use cases: `ReportHazard`, `VoteHazard`, `EvaluateHazardAlerts`, `SyncOfflineReports`,
  `DiscardReport`.
- Fixtures: TTL boundary, dedupe at 99/101 m, cone at 59/61°, ETA from speed, replay with the same
  key, 5th failure stops retry, denial hides.
- Contract: `Idempotency-Key` generated at capture time, before any network attempt.

**Cost.** M (2–3 weeks with backend + three clients). **Risk.** Spam/abuse, privacy, clock skew,
and the P2P path (§20).

**Do not carry over.** The hand-copied constant in the web queue, the SQLite payload tables, the
`HazardDraft`/`Hazard` duplication in three languages, or the fork's `hazardd` schema as the target
schema.

## 11. OBD-II telemetry

**User outcome.** A paired Bluetooth OBD-II adapter feeds speed, RPM, coolant, fuel level, voltage,
VIN, DTCs and (when the car exposes it) state of charge into the trip/energy view.

**Current Pekwaab evidence.**
- `crates/adapters/obd2/README.md` is the best spec in the old tree: transport seam, ELM327 command
  set, response framing, standard PID table (010C, 010D, 0105, 012F, 010F, 0142, 0101, 03, 0902),
  mode 03 CAN-vs-legacy ambiguity, VIN multi-frame, and the explicit statement that **EV SoC is not
  a standard PID** (manufacturer mode 0x22, linear `U8`/`U16` formulas as the extension point).
- `crates/adapters/obd2/src/parse.rs` (399 lines) and `client.rs` (451); tests in
  `tests/elm327_client.rs`.
- Platform reality documented there: Android SPP + BLE with vendor UART services; iOS CoreBluetooth
  cannot open classic SPP, so MFi or BLE only.
- Native duplicates: `android/.../data/obd2/` (1,184 Kotlin lines including
  `BleObd2Transport.kt` 396 and its own `Elm327Client.kt` 220) and
  `ios/PekwaabClient/Sources/PekwaabClient/OBD2/` (1,400 Swift lines: `CoreBluetoothTransport.swift`
  847, `Elm327Response.swift` 230, `Elm327Client.swift` 179). Three parsers, three test suites.
- `crates/domain/src/use_cases/apply_telemetry.rs`; `docs/API.md:171-181`.
- Web has no OBD-II (no reliable browser BLE) — correct.

**Organic Maps reference.** Upstream OM has no OBD-II. The fork's `ev/08-car-data` branch has no
commits in this clone; do not assume it. Its car catalog importer (`ev/13`, `tools/ev/pbev_import.py`)
is about vehicle data, not telemetry.

**Decision: reuse behavior.**

**Why.** The protocol rules are exact, tested and expensive to rediscover (framing, `SEARCHING...`,
echo, `NO DATA` vs `?`, CAN DTC count prefix, VIN frames). They must live once, in a shared spec plus
one implementation per platform behind a transport port — not three parsers. The manufacturer-SoC
point is a product rule: never guess a PID.

**License.** ELM327 command set and PID formulas are public de facto standards; the old code is MIT.
VIN/DTC data is personal data (VIN is an identifier) — privacy policy must cover it, and the VIN
should stay local by default.

**Pekwaab mapping.**
- Runtime: shared-spec + `android-kotlin`, `ios-swift` (and backend-rust only if telemetry is
  uploaded).
- Entities: `TelemetrySample`, `PidDefinition`, `VehicleIdentity` (VIN, optional), `Dtc`.
- Ports: `Obd2TransportPort` (write bytes, read bytes, deadline), `BluetoothPermissionPort`.
- Use cases: `ReadTelemetry`, `RegisterVehiclePid`, `ApplyTelemetryToVehicle`, `ReadDiagnostics`.
- Adapters: Android SPP/BLE, iOS BLE (MFi only if a certified accessory is supported).
- Data format: the PID table (`mode`, `code`, `name`, formula type/scale/offset) as JSON in `spec/`;
  vehicle-specific SOC PIDs come from the vehicle profile, never from code.
- Fixtures: response normalization cases (echo, lowercase, spaces, numbered frames, multi-ECU),
  DTC layouts, VIN with/without padding, timeout, `NO DATA`.

**Cost.** M–L (2–3 weeks; BLE lifecycle is the risk). **Risk.** Device fragmentation, iOS MFi, battery,
background execution, privacy of VIN/location.

**Do not carry over.** Three parsers, the `--all-features` BLE assumptions, or a hardcoded EV SOC PID.

## 12. Android Auto

**User outcome.** While driving, the route, next maneuver, ETA and hazard alerts are usable on the car
screen without touching a phone UI.

**Current Pekwaab evidence.**
- `android/app/src/main/AndroidManifest.xml:30-31` — `androidx.car.app.NAVIGATION_TEMPLATES` and
  `ACCESS_SURFACE`; `:70-86` — `PekwaabCarAppService`, category `NAVIGATION`,
  `androidx.car.app.minCarApiLevel`.
- `android/.../car/PekwaabCarScreen.kt` (200 lines) — `MapWithContentTemplate` + `ListTemplate`;
  `PekwaabCarSession.kt`, `PekwaabCarAppService.kt` (236 lines total). This is a thin surface, not a
  full navigation experience.
- No device test (`docs/REQUIREMENTS.md:14`).

**Organic Maps reference.** `android/app/src/main/java/app/organicmaps/car/` — `AndroidAutoService`,
`AndroidAutoSession`, `screens/*` (484 Java lines total) and its test package. A complete, reviewed Car
App Library integration: surface callback, map ownership, placeholders, permissions screen.

**Decision: reference-only.**

**Why.** Android Auto is a template API. Its difficulty is platform policy (distraction rules,
template limits, `ACCESS_SURFACE`, minCarApiLevel, Play review), not algorithms. The old Kotlin is a
sketch; OM's integration is the better reference for the shape, not for code to copy.

**License.** AndroidX Car App Library is Apache-2.0; Google Play automotive program terms apply.
OM's car package is Apache-2.0 (and can be read for structure, not copied).

**Pekwaab mapping.**
- Runtime: android-kotlin (`native/android/.../car`).
- Port: `CarScreenPort` (templates: map+content, list, navigation, alert; surface callback;
  focus/visibility; voice).
- Use cases: `StartNavigation` (car surface), `ShowNextManeuver`, `AnnounceHazard`, `EndNavigation`.
- Fakes: a template recorder that logs the template tree so QA can assert parity with CarPlay.
- Spec: a scenario list of allowed surfaces; an explicit parity exception must be documented in
  `docs/REQUIREMENTS.md` when a flow cannot be represented.

**Cost.** M. **Risk.** Google review, template restrictions, navigation template eligibility, no
emulator coverage for the real head unit.

**Do not carry over.** The `MapWithContentTemplate + ListTemplate` sketch as the navigation surface,
or touch-only panels mirrored to the car.

## 13. CarPlay

**User outcome.** The iPhone app exposes the map, route guidance, search and hazard alerts on the car
display under Apple's CarPlay rules.

**Current Pekwaab evidence.**
- `ios/App/CarPlay/CarPlayCoordinator.swift` (379) — `CPMapTemplate`, template state;
  `CarPlaySceneDelegate.swift` (29).
- `ios/App/Pekwaab.entitlements` — `com.apple.developer.carplay-maps` with the comment that Apple must
  approve the app and the provisioning profile must include it; a simulator build ignores it.
- `docs/REQUIREMENTS.md:15` — "done (no device test)".

**Organic Maps reference.** `iphone/Maps/Core/CarPlay` and `iphone/Maps/UI/CarPlay` (3,990 Swift lines
including tests): map/route/search templates, maneuver mapper, viewport state, scene delegate, speed
view. A complete implementation and a good behavioral reference.

**Decision: reference-only.**

**Why.** Same reasoning as Android Auto: entitlement and template policy dominate. The old coordinator
is a sketch; OM's is the mature reference for surface decomposition and for the "map ownership" problem
between CarPlay and the phone.

**License.** CarPlay is an Apple entitlement; the `carplay-maps` entitlement requires Apple approval
and an updated provisioning profile. Do not copy OM's storyboards or image assets (some icons are
© My.com B.V.; see `NOTICE`).

**Pekwaab mapping.**
- Runtime: ios-swift (`native/ios/.../CarPlay`).
- Port: `CarScreenPort` (same abstraction as Android Auto, platform adapter differs) and
  `VoicePort` for spoken maneuvers.
- Use cases: `StartNavigation`, `ShowNextManeuver`, `AnnounceHazard`, `EndNavigation`.
- Fakes: shared scenario fixtures with the Android Auto fake, so parity is testable off-device.

**Cost.** M. **Risk.** Apple review timeline, entitlement approval, simulator gaps, no device test
available today.

**Do not carry over.** The 379-line coordinator as a single object, storyboard-coupled state, or a
CarPlay surface with no shared parity fixture.

## 14. Localization

**User outcome.** The app opens in the driver's language, the language is the first choice for a new
driver, and every string is translated — never a hardcoded language in source.

**Current Pekwaab evidence.**
- `web/src/i18n/languages.ts:1` — 8 languages (en, pt, es, fr, de, nl, ru, zh), endonyms, BCP-47
  normalization (`:38-49`), language-first gate in `App.tsx`.
- Catalogs: `web/src/i18n/{en,pt,es,fr,de,nl,ru,zh}.ts` (3,687 lines total), typed keys
  (`en.ts` is the source of truth, 453 lines), plural categories, `Intl` interpolation
  (`translate.ts:1-38`), `scripts/check-locales.mjs` in `pnpm lint`.
- Android: `values/strings.xml` + 7 locale folders, 322 strings; `locales_config.xml`;
  `LocalizationTest.kt`.
- iOS: `App/Resources/Localizable.xcstrings` with 8 languages (de, en, es, fr, nl, pt, ru, zh-Hans)
  plus a custom `LanguageStore` (`App/Localization.swift`, 127 lines) and `PekwaabClient/Localization.swift`.
- **Violations to fix:** `web/src/components/VehicleGlyph.tsx:12-21` hardcodes Portuguese labels
  ("Carro", "Caminhão", "Moto/bicicleta") in source, and the Settings markup inside `App.tsx`
  hardcodes Portuguese copy ("Distância", "Automático", "Quilômetros", "Milhas" at `App.tsx:638`).
  `docs/TODO.md:85-98` lists the remaining parity gaps.
- Connection badge and language selector rules: `docs/REQUIREMENTS.md:72-78` (R40).

**Organic Maps reference.** `data/strings/strings.txt` (47,209 lines, 63 languages including
pt-BR/zh-Hans/zh-Hant variants), `data/languages.txt` (223 entries). The mature answer to "how many
strings and which plural rules" — and a warning about the cost of 63 languages.

**Decision: preserve as requirement.**

**Why.** Language-first is a product decision with UX sequencing (before vehicle onboarding). The
catalog content is not portable: it is another project's copy and another project's terminology.
Start with a clean catalog and the same 8 languages, with `en` as the typed source of truth.

**License.** OM strings are Apache-2.0; translations are contributed under the project's terms. Do not
copy translated copy verbatim (terminology and tone differ, and attribution tracking gets messy).
Never copy Waze strings, sounds or assets (`pekwaab-legacy-analyst` license rule).

**Pekwaab mapping.**
- Runtime: shared-spec for the behavior, per-platform catalogs.
- Entities: `LanguageTag`, `CatalogKey`, `PluralCategory`.
- Ports: `LocalePort` (system language), `PreferencesPort` (stored selection).
- Use cases: `SelectLanguage`, `ResolveLanguage` (stored → system → English).
- Fixtures: BCP-47 normalization (`pt-BR`, `zh-Hans-CN`, `en_US`), unsupported tag fallback, plural
  categories per language, number/date formatting through `Intl`.
- CI: a locale-completeness check per platform, and a language check (`scripts/check-language.sh`)
  that fails on non-English identifiers/comments.

**Cost.** M (ongoing translation). **Risk.** Missing keys, plural rules, RTL (Arabic not yet
supported), string drift between the three clients, catalog size.

**Do not carry over.** The old catalogs, hardcoded strings in components, or a "language" screen that
appears after onboarding.

## 15. Settings, vehicles and units

**User outcome.** Settings is tabbed (General, Vehicles, Offline, Advanced); the driver manages a
garage of vehicles with per-source consumption and energy state, picks distance/consumption units and
a reference currency; opening Settings never forces a new-vehicle form.

**Current Pekwaab evidence.**
- `docs/REQUIREMENTS.md:87-97` (R42, R43) — the behavior contract for tabs, the garage list,
  add/select/edit/remove, editable name, free SVG glyphs, per-source level vs consumption, and a
  persisted model.
- `web/src/garage.ts` (96) — `Garage {activeId, vehicles[]}` persisted in `localStorage`
  (`pekwaab.garage.v1`), with load-time validation and active-vehicle fallback.
- `web/src/components/VehicleForm.tsx` (667), `VehicleSwitcher.tsx`, `VehicleGlyph.tsx`;
  `web/src/units.ts:1-39` — distance (`auto|km|mi`), consumption (`l_per_100km|l_per_km|km_per_l`),
  canonical storage per 100 km, display conversion only.
- `crates/domain/src/entities/vehicle.rs:17-86` — `VehicleKind`, `EnergySource`
  (electric/gasoline/ethanol/diesel/cng), `EnergyState`, `EnergyConsumption` per source,
  `connectors` preferred over the legacy single `connector`, `max_charge_power_kw`.
- `:120-183` — validation ranges; powertrain-required fields (`battery_kwh_usable` +
  `reference_consumption_wh_per_km` for electric, tank + L/100 km for combustion, fuel for hybrid).
- `crates/services/trips/src/catalog.rs` — 17 seed models (MG4 Urban Luxury/Elite, Kwid Flex,
  Dolphin Mini, Ora 03, 500e, Corolla Cross, Dolphin, Seal, Kwid E, Polo, ...) with reference figures
  and the caveat "reference figures, not manufacturer claims".
- The Settings markup lives inside `App.tsx` (705 lines, 48 hook/state calls; tab state at
  `:152`, Portuguese labels at `:638`) — evidence of the god component.

**Organic Maps reference.** `libs/routing_common/car_model.cpp` and `car_model_coefs.hpp` (vehicle
speed/weight coefficients), `data/countries.json` (region tree, not vehicles). No vehicle garage.

**Decision: preserve as requirement**, with the vehicle catalog as a data format.

**Why.** This is the user's configuration surface and the input to every energy/cost rule. The rules
(validation ranges, per-source consumption, canonical units) must be fixtures. The catalog is seed
data that can be curated and versioned.

**License.** Old code MIT. The vehicle figures are reference data, not manufacturer claims; keep the
disclaimer. Do not import a proprietary vehicle database without a license review.

**Pekwaab mapping.**
- Runtime: shared-spec + client domains (garage/units) + backend (active vehicle).
- Entities: `Vehicle`, `VehicleProfile`, `EnergySource`, `EnergyConsumption`, `EnergyState`,
  `ConnectorType`, `UnitPreferences`, `ReferenceCurrency`.
- Ports: `VehicleRepositoryPort`, `PreferencesPort`, `VehicleCatalogPort`.
- Use cases: `AddVehicle`, `SelectVehicle`, `UpdateVehicle`, `RemoveVehicle`, `SetUnits`,
  `SetReferenceCurrency`.
- Fixtures: validation boundaries (SoC 0/100/101, mass, drag area), flex vehicle with two sources,
  legacy single-connector migration, unit formatting (km/L vs L/100 km vs mi).
- Data format: `spec/fixtures/vehicles/catalog.json` (id, make, model, year, kind, battery,
  consumption, tank, mass, CdA, connectors) with a provenance note.

**Cost.** M. **Risk.** Catalog growth, per-model accuracy, flex-fuel semantics (one tank, two
sources), parity across three clients.

**Do not carry over.** `localStorage` as the only garage store, the 705-line `App.tsx` settings
surface, the hardcoded Portuguese glyph labels, or `versionName`/version duplication.

## 16. Acceptance S1

**User outcome.** One command proves the product end to end: an electric car drives the S1 corridor,
and the run produces a video, a log, a text transcript and a GPS/speed comparison report.

**Current Pekwaab evidence.**
- `docs/ACCEPTANCE_ALPHA.md`, `docs/REQUIREMENTS.md:99-108` (R44..R47),
  `deploy/test/SCENARIOS.md` (naming S/M/L, only S1 enabled).
- `deploy/test/` — two-car compose stack, `orchestrator/server.mjs` (156), `car-controller/server.mjs`
  (187) + `orchestrator.mjs` (82), `video/recorder.mjs` (91), nginx car profiles, `build.sh`.
- Artifact contract: `artifacts/<SCENARIO>/<car>.webm`, `.log`, `.txt`, `report.json`; previous run
  moved to `artifacts/last-run/`.
- Actual S1 run: `deploy/test/artifacts/S1/report.json` — route 2.6 km, progress 2.6 km, avg
  deviation 4.2 m, max 5 m, 0 off-route samples, 90 km/h simulated, `ok: true`.
- Known limitation: the video shows only the planning page, not the route execution
  (`docs/STATUS.md:27-29`, `docs/TODO.md:17-23`, P0 #1).

**Organic Maps reference.** None. OM has its own instrumentation tests, but the S1 harness is
Pekwaab-specific.

**Decision: preserve as requirement** (the artifact contract and the one-active-scenario rule). The
harness implementation is reference-only and rebuilt.

**Why.** The acceptance run is the only thing standing between "it compiles" and "the owner trusts
it". The report schema is a data contract; the video/log/txt triple is a usability requirement for
review. The "car container only when the scenario needs it" rule saves hours.

**License.** None (own code). Playwright is Apache-2.0.

**Pekwaab mapping.**
- Runtime: a `tools/acceptance` (or `scripts/acceptance`) harness, Rust or Bun, outside the product
  domains.
- Data format: `report.json` with `scenarios[].cars[]` fields (route_km, progress_km,
  avg/max deviation, off-route samples, charging/fuel stops, simulated vs planned duration,
  controls seen, stopped seconds, video path) — keep the keys stable.
- Its own ports: `SimulatorPort` (position feed), `RecorderPort` (video), `MetricsPort`
  (GPS vs planned), so the runner is testable without Docker.
- Fixtures: a golden `report.json` schema and a failed-run report (must exit non-zero).
- Gate: never enable S2..S4/M/L in the same change that claims S1 is done.

**Cost.** M (the honest version: record the journey, not only the first page). **Risk.** Flaky
browser video, container orchestration, timing.

**Do not carry over.** The current recorder that captures only the opening page, or an `ok: true`
report that does not match the video.

## 17. Traffic and traffic signals

**User outcome.** Traffic incidents and upcoming signal states are shown on the map and along the
route, with source attribution.

**Current Pekwaab evidence.** `docs/API.md:101-119` (kinds jam/accident/construction/road_closure/
hazard/weather, severity 1–3, expiry, `source` field for licensing);
`crates/adapters/ocm/src/traffic.rs` (`StaticTraffic` demo);
`crates/domain/src/use_cases/list_traffic.rs` (101);
`crates/domain/src/use_cases/next_traffic_signals.rs:7` (80 m corridor);
`crates/adapters/postgis/src/lib.rs:278` (`traffic_signal_status`);
`web/src/hooks/useTraffic.ts`.

**Organic Maps reference.** `libs/traffic` (980 lines: `traffic_info`, `speed_groups`,
`traffic_cache`) — a compact, offline-friendly traffic color cache. Useful behavior reference for
caching by segment and time bucket; the data source differs.

**Decision: preserve as requirement** (display, expiry, attribution, signal look-ahead).

**Why.** The data is licensed and time-sensitive; the domain rules (expiry, severity, corridor) are
small but must not be re-derived in three clients.

**License.** Each provider has its own terms; the API `source` field exists so clients can attribute.
Do not mix providers without recording provenance.

**Pekwaab mapping.** Entities `TrafficIncident`, `TrafficSignal`, `SignalStatus`; ports
`TrafficProviderPort`, `TrafficSignalPort`; use cases `ListTraffic`, `NextTrafficSignals`;
fixtures for expiry and corridor. **Cost.** M. **Risk.** Provider cost/terms, freshness.

**Do not carry over.** The demo static incidents as a product default.

## 18. Tolls

**User outcome.** Toll plazas on the route and an approximate total by vehicle category, with unknown
prices counted, not invented.

**Current Pekwaab evidence.** `crates/domain/src/use_cases/estimate_tolls.rs:7` (2 km corridor),
`crates/domain/src/entities/toll.rs` (185), the gateway routes `/v1/route/tolls` and
`/v1/route/tolls/price` (`crates/services/gateway/src/lib.rs:92-93`, proxied to the routing service),
`web/src/api.ts:250-281` (`TollPlaza`, `TollEstimate`, `estimateTolls`), the PostGIS `toll_prices`
table (ADR 0005, status "planned"), and the vehicle category captured at registration (Q8 answered).
The tolls endpoints are **not documented** in `docs/API.md` — a documentation gap to close in the new
API spec.

**Organic Maps reference.** `data/categories.txt` toll categories and `iphone/.../ic_carplay_toll*`
assets only; no toll pricing model.

**Decision: preserve as requirement.**

**License.** Toll data must be self-hosted or licensed; paid APIs need a contract. **Cost.** M.
**Risk.** Price staleness, country/currency differences, axle classes.

**Pekwaab mapping.** Entities `TollPlaza`, `TollProfile`, `TollEstimate`; port `TollProviderPort`;
use case `EstimateTolls`; `unknown_count` and currency in the result. **Do not carry over** the
"planned" status assumptions or demo plazas.

## 19. Saved places

**User outcome.** Favorites (Home, Work, recent) are saved, validated and synced through the personal
store.

**Current Pekwaab evidence.** `crates/domain/src/entities/bookmark.rs` (79),
`crates/domain/src/use_cases/kv.rs` (298), `web/src/hooks/useBookmarks.ts` (115),
`BookmarksPanel.tsx`, KV namespace rules in `docs/API.md:207-223`.

**Organic Maps reference.** `libs/kml` (15,924 lines: KML/GPX/GeoJSON serde, binary KML, bookmarks
and tracks, minzoom quadtree). The data-model and import/export reference for 1.0, not for the reset.

**Decision: preserve as requirement.**

**License.** KML/GPX handling itself is unencumbered; OM's serialization code is Apache-2.0 and must
not be copied. User bookmarks are personal data.

**Pekwaab mapping.** Entity `Bookmark` (name, point, kind, created); port `BookmarkRepositoryPort`
(local) + `PersonalStorePort` (sync); use cases `SavePlace`, `RemovePlace`, `ListPlaces`; fixtures for
validation and conflict. **Cost.** S–M. **Do not carry over** the KV JSON envelope as the domain model.

## 20. P2P hazard/traffic swarm

**User outcome.** Nearby drivers exchange hazards and traffic directly, reducing backend load and
latency, only on suitable networks.

**Current Pekwaab evidence.** `crates/domain/src/use_cases/decide_p2p.rs` (133),
`adaptive_swarm_region.rs` (130, target 8 peers/cell, split 16, merge 4, 60 s hysteresis),
`entities/geohash.rs` (155), `crates/services/swarm` (WebSocket signaling on 8089),
`web/src/swarm/` (603: `PeerSwarm.ts`, `TrysteroSwarm.ts`, `geohash.ts`, `identity.ts`),
`docs/adr/0002-p2p-swarm.md`, `docs/adr/0004-rust-first-p2p.md`.
Status: partial (`docs/REQUIREMENTS.md:30`) — signing done, TURN/native clients pending.

**Organic Maps reference.** None.

**Decision: unknown — spike required.**

**Why.** D4 (Rust services) and the P2P policy interact; TURN cost (Q2) is unanswered; native WebRTC
is a large platform investment; and `docs/TODO.md:81` already proposes libp2p. Deciding the transport
before the walking skeleton would repeat the original mistake.

**License.** Trystero (MIT), libp2p (MIT/Apache-2.0); TURN providers are paid. **Cost.** L (6+ weeks
for three clients). **Risk.** NAT, battery, privacy, no native WebRTC yet.

**Spike.** Measure peer connectivity on 4G/5G/Wi-Fi with 20 devices, cost a TURN pool for 1% of
sessions, and answer Q1 (opt-in vs opt-out) before any code.

**Pekwaab mapping (if green).** Port `PeerTransportPort` (join cell, broadcast, receive);
use cases `DecideP2p`, `AdaptSwarmRegion`, `BroadcastHazard`; the backend remains bootstrap and
persistence. **Do not carry over** the browser-only swarm as the architecture.

## 21. Feature flags and personal KV store

**User outcome.** A/B rollout per device and a small per-owner key-value store for settings sync.

**Current Pekwaab evidence.** `crates/domain/src/use_cases/evaluate_flags.rs` (172),
`entities/feature_flag.rs` (85), deterministic `fnv1a64(user_id + ":" + key) % 100`
(`docs/API.md:184-196`); KV quotas 64 KiB/value, 1,000 keys, 1 MiB/owner, `x-owner-id`
(`docs/API.md:207-223`), `crates/domain/src/use_cases/kv.rs`, SQLite adapters.

**Organic Maps reference.** None.

**Decision: preserve as requirement.** Flags and per-device settings are needed for alpha/beta and
for sync; the **implementation** (SQLite, `x-owner-id` as pseudo-auth) is reference-only.

**License.** None. **Cost.** S–M. **Risk.** The header is not authentication — do not ship multi-user
on it.

**Pekwaab mapping.** Entities `FeatureFlag`, `FlagAssignment`, `KvEntry`, `Quota`; ports
`FeatureFlagPort`, `PersonalStorePort`; use cases `EvaluateFlags`, `ReadValue`, `WriteValue`,
`DeleteValue`; fixtures for deterministic assignment and quota boundaries. **Do not carry over**
`x-owner-id` as a security boundary or the SQLite payload tables.

## 22. Simulator, tracking HUD and voice

**User outcome.** Testers can simulate a drive (speed, fast-forward, stop at waypoints), the HUD shows
speed/limit/progress/ETA, and voice announces maneuvers and hazards.

**Current Pekwaab evidence.**
- Simulator: `docs/adr/0007-simulator-fast-forward.md`, `deploy/test/car-controller/`,
  `docs/ACCEPTANCE_ALPHA.md:19` (+1 h jumps stopping at stops/signals/destination).
- HUD: `web/src/components/DrivingHUD.tsx`, `TrackerPanel.tsx`, `hooks/useGeolocation.ts` (176),
  `web/src/geo.ts` (135).
- Voice: `android/.../voice/` (359: `VoiceCommandParser`, `VoiceAssistant`, `VoiceReplies`),
  `android/.../guidance/RouteGuidance.kt`, `RouteInstructions.kt`;
  `ios/PekwaabClient/.../RouteGuidance.swift` (344), `App/HazardAlertSpeaker.swift`.

**Organic Maps reference.** `libs/routing/turns_generator`, `car_directions` (instruction taxonomy),
`iphone/.../CarPlayManeuverMapper.swift` (mapping to platform maneuvers). Use the **taxonomy** as a
requirement source, not the code.

**Decision: preserve as requirement** (simulation is part of the acceptance contract; voice/HUD are
product requirements). Implementation reference-only.

**License.** Speech recognition uses platform APIs; localized speech vocabulary is data (allowed
exception in `AGENTS.md`). **Cost.** M. **Risk.** TTS/STT availability per locale, audio ducking,
simulator fidelity.

**Pekwaab mapping.** Ports `ClockPort`, `SimulationPort` (position over time), `SpeechPort`,
`HudPort`; use cases `StartSimulation`, `AdvanceSimulation`, `AnnounceManeuver`, `AnnounceHazard`;
fixtures for fast-forward stopping rules. **Do not carry over** the browser-only simulator or
instruction strings.

## 23. Deploy, DNS, TLS, alpha/beta

**User outcome.** A reproducible environment (PostGIS, OSRM, Nominatim, gateway, PWA) with HTTPS on
the owned domains and separate alpha/beta channels.

**Current Pekwaab evidence.** `deploy/k8s` (namespace, OSRM, Nominatim), `deploy/k8s-app`
(postgis, app, alpha, beta, admin, import jobs, render scripts), `deploy/dns`, `scripts/deploy-alpha.sh`,
`.github/workflows/{ci,deploy-alpha,backend-image}.yml`; `docs/architecture.md:96-124` (process roles),
`docs/STATUS.md:5-12`.

**Organic Maps reference.** None (its build/packaging is out of scope).

**Decision: reference-only.**

**Why.** D4 replaces the service topology; the manifests encode the old eight-crate split and the
single-writer SQLite model. The **requirements** (R11, R14, R23, R27) survive in `docs/infra/PLAN.md`.

**License.** Container images and base images need license review; cert-manager/Let's Encrypt terms.
**Cost.** M. **Risk.** k3s `local-path` single-node storage, no backups today
(`docs/architecture.md:159-175`).

**Pekwaab mapping.** Devops owns `deploy/` per the target layout; the inventory contributes the
environment list (PostGIS with OSM import, OSRM, Nominatim, object storage, CDN) and the S1 runner.

---

## Requirements that must survive the deletion

Every id below is from `docs/REQUIREMENTS.md`. "Preserve" means the requirement text survives; it does
not mean the old implementation does.

| Req | Text (abridged) | Decision | Target |
|---|---|---|---|
| R1 | Rust multi-service backend, domain as specification | preserve as requirement | `backend/crates/*` |
| R2 | Web frontend with browser GPS | preserve as requirement | `packages/*`, `apps/web` |
| R3 | Native Android with Android Auto and voice | preserve as requirement | `native/android` |
| R4 | iPhone app with CarPlay | preserve as requirement | `native/ios` |
| R5 | Bluetooth OBD-II | preserve as requirement | `native/*` + spec |
| R6 | Altimetry in energy | reuse behavior | spec + 4 domains |
| R7 | `AGENTS.md` spec-first rules | drop (replaced) | new `AGENTS.md` |
| R8 | Free icon sources | preserve as requirement | Lucide, Material, SF Symbols |
| R9 | 0.0.1 until the owner validates 1.0 | preserve as requirement | workspace versions |
| R10 | English identifiers/docs | preserve as requirement | CI language check |
| R11 | Alpha environment | preserve as requirement | `docs/infra/PLAN.md` |
| R12 | A/B rollout per user | preserve as requirement | backend flags |
| R13 | Offline download manager | preserve as requirement | spec + clients |
| R14 | HTTPS for the four domains | preserve as requirement | devops |
| R15 | Next stops (max 4, ordered) | preserve as requirement | backend + clients |
| R16 | Hazard alerts with spoken warnings | preserve as requirement | spec + all |
| R17 | Personal KV with quotas | preserve as requirement | backend |
| R18 | Durable persistence | preserve as requirement (not SQLite) | infra decision |
| R19 | P2P swarm | unknown (spike) | backend + web |
| R20 | Explain location failures | preserve as requirement | clients |
| R21 | Saved places | preserve as requirement | spec + clients |
| R22 | P2P network policy | preserve as requirement (if R19 green) | clients |
| R23 | Beta channel | preserve as requirement | devops |
| R24 | Store release preparation | preserve as requirement | devops/docs |
| R25 | Offline route packs | preserve as requirement | spec + clients |
| R26 | Tolls and prices | preserve as requirement | backend |
| R27 | KPI panel | preserve as requirement | devops (optional v1) |
| R28 | Playwright benchmark | drop (superseded by S1 harness) | — |
| R29 | Route session (stops, alternatives, recalc) | preserve as requirement | backend + clients |
| R30 | Simulator fast-forward | preserve as requirement | acceptance harness |
| R32 | Forecast: distance/time/energy/cost | preserve as requirement | spec + backend |
| R33 | Consumption per energy source | preserve as requirement | spec + vehicles |
| R34 | Station price → regional fallback | reuse behavior | backend + importer |
| R35 | No migrations before 1.0.0 | preserve as requirement (policy) | AGENTS |
| R36 | Reference currency + manual rate | preserve as requirement | clients |
| R37 | Total cost in reference currency | preserve as requirement | clients |
| R38 | Automatic rate refresh | preserve as requirement (TODO) | clients |
| R39 | Units (distance/consumption) | preserve as requirement | clients |
| R40 | Language-first, flag-only selector, connection badge | preserve as requirement | clients |
| R41 | Compact name-based planner | preserve as requirement | clients |
| R42 | Tabbed Settings + vehicle management | preserve as requirement | clients |
| R43 | Vehicle form (model, name, glyph, per-source state) | preserve as requirement | clients |
| R44 | Only S1 enabled | preserve as requirement | acceptance |
| R45 | S/M/L naming | preserve as requirement | acceptance |
| R46 | webm/log/txt/report per run | preserve as requirement | acceptance |
| R47 | `last-run`, car profiles, lazy car start | preserve as requirement | acceptance |

## Data formats that survive

1. **`report.json`** (acceptance) — `scenarios[].cars[]` keys listed in §16. Keep keys stable so old
   reports remain comparable.
2. **Forecast/route/hazard API payloads** (`docs/API.md`, `docs/API_FORECAST.md`) — already the public
   contract; the new backend should keep them or version them explicitly.
3. **Vehicle catalog JSON** — id, make, model, year, kind, battery kWh, Wh/km, L/100 km, tank, mass,
   CdA, connectors, with a "reference figures" provenance note.
4. **OBD-II PID table JSON** — mode, code, name, formula (`u8|u16`, scale, offset); vehicle SOC PIDs
   are profile data.
5. **PostGIS price tables** — `amenities.price_per_unit`/`price_currency` and
   `region_energy_prices(region_code, source, price_per_unit, unit, currency, updated_ms)`.

Organic Maps formats worth reading but **not** adopting: `.mwm`/`.twm` (separate license, generator-
coupled), its binary KML (`.kmb`), and `drules_*.txt`.

## Drop list

1. The WASM domain bridge (`crates/domain-wasm`, `web/src/wasm*`) — D4: Rust backend, TypeScript
   domain; no shared WASM domain.
2. pnpm/Node tooling for the PWA (`web/package.json` pins pnpm 10) — D3: Bun workspace; no unit tests
   exist to preserve.
3. The Leaflet raster-tile offline pre-download (OSM tile policy; ADR 0001 migration never happened).
4. The single-vehicle-per-deployment model (`docs/ACCEPTANCE_ALPHA.md:33-34`).
5. Hand-mirrored domain constants in clients (`web/src/offline/hazardQueue.ts:18-19`).
6. Raw latitude/longitude inputs in the normal planner (`docs/TODO.md:25-31`, P0).
7. The straight-line demo routing provider and static demo POI/station/amenity lists as defaults.
8. The 8-crate × 10-port service topology, the `PEKWAAB_ROLE` switch and the SQLite single-writer
   model as architectural targets.
9. `docs/claude/PROMPT_APP_GPS_ESTILO_WAZE.md` as a build prompt: keep it as product reference; it is
   Portuguese prose, not a spec. The behavioral requirements move to `spec/` and `docs/ux/`.

## License notes

| Source | License | Obligation / note |
|---|---|---|
| Old Pekwaab (`crates/`, `web/`, `android/`, `ios/`) | MIT (`LICENSE`, "Copyright (c) 2026 Pekwaab contributors") | Same project, no third-party attribution found in source (no `Copyright`, `SPDX` or `Licensed under` markers outside docs). Still reference-only by D1. |
| Organic Maps source | Apache-2.0 (`LICENSE`, `NOTICE`) | Apache-2.0 is compatible with MIT **if** the NOTICE is preserved and attribution is given. `NOTICE` additionally asks for a visible, human-readable mention of the "Organic Maps Project" with a link to `https://organicmaps.app` in user-visible places (About/Main Menu) **if** its source code or UI is used. The reset plan does not copy code or UI, so this is not triggered today; it would be if a file were ported. |
| Organic Maps binary data | Separate "Organic Maps Binary Data License" (`DATA_LICENSE.txt`) | OSM-derived (ODbL), Wikipedia (CC BY-SA 4.0), terrain (Sonny CC BY 4.0, SRTM/ASTER, Copernicus WorldDEM-30). Do not redistribute `.mwm`/`.twm` in Pekwaab. |
| Map data / tiles | ODbL + OSM tile usage policy | Visible "© OpenStreetMap contributors" attribution; share-alike for a derived database; the public tile server **forbids bulk download**, so the old offline tile path cannot ship. |
| Nominatim / OSRM / PostGIS imports | ODbL (data), BSD-2-Clause (OSRM), GPL (PostGIS server) | Attribute the data; a self-hosted OSM extract in PostGIS is a derived database (ODbL). |
| Icons | Lucide ISC, Material Symbols Apache-2.0, SF Symbols Apple license | Resolve icons through the packages, never copy SVG paths from Organic Maps or Waze. |
| Waze-style specification (`docs/claude/`) | Behavior only | No Waze assets, sounds, icons or map data. The document is a UX reference, not a license to copy product assets. |
| Exchange-rate endpoints | Provider terms | Verify terms before production; the automatic refresh (R38) is a TODO. |
| CarPlay / Android Auto | Apple entitlement / Google Car App Library | `com.apple.developer.carplay-maps` needs Apple approval and a matching provisioning profile; the Play automotive program has its own review. |

## Attribution status

`docs/legacy/ATTRIBUTION.md` is **not created**, because this inventory copies no code and found no
third-party code embedded in the old tree (source scan for copyright/license markers came back empty;
icons are consumed as packages, not vendored). Create it **before merging any ported file** if one of
these happens:

1. a file, function or non-trivial snippet from Organic Maps or its fork is copied (record repo, path,
   commit `6948612183` or the `ev/*` tip, Apache-2.0, NOTICE text);
2. OM binary data, styles, icons or strings are redistributed;
3. a third-party dataset (tolls, prices, elevation, exchange rates) is imported;
4. the app ships OM-derived UI and the "Organic Maps Project" mention becomes required.

If a port is ever proposed, it stops here and goes to the owner with a license review first
(`pekwaab-legacy-analyst` rule: if unsure, mark `license-review` and stop).

## Unknowns and spikes

| # | Unknown | Spike | Blocking |
|---|---|---|---|
| U1 | P2P transport (WebRTC/Trystero vs libp2p) and opt-in policy (Q1) | 20-device connectivity + TURN cost | R19, R22 |
| U2 | Charging planner (greedy + look-ahead vs DP/RCSP) | measure total time on the S2 corridor | §6 |
| U3 | Native map renderer for Android (MapLibre view vs other) | spike after web MapLibre is chosen | §1 |
| U4 | PMTiles generation pipeline and CDN | tilemaker on a small extract, size/quality check | R25, §9 |
| U5 | Where the fork's `ev/01`..`ev/12` energy work lives (absent from this clone) | ask the owner; do not reconstruct from branch names | §5, §6, §11 |
| U6 | Elevation source for routes without altitudes | compare SRTM vs provider-supplied altitudes on S1 | §5 |
| U7 | Whether "multi-service" stays (R1) or becomes a modular monolith with internal modules | architecture decision in `docs/architecture/BACKEND.md` | §23, R1 |

## Handoff to the architect

1. **No deletion yet.** The `pre-reset-0.0.1` tag/archive branch do not exist on `origin`. The reset
   plan's precondition fails at the time of this inventory. The owner must run the tag/ref step before
   any deletion packet is valid.
2. **Working tree is dirty on `main`** (`.gitignore`, `AGENTS.md` modified; `docs/` additions
   untracked). The approval packet for this document must state that only `docs/legacy/INVENTORY.md`
   is new, and the owner still stages it manually.
3. **Preserve the behavior, not the tree.** The five reuse-behavior capabilities (§5, §6, §7, §10,
   §11) should become the first `spec/fixtures/` families after Marco 1, because they are the rules
   that historically drifted across Rust/TS/Kotlin/Swift.
4. **Marco 1 must add what the old PWA never had:** a day/night map theme and per-type POI layers.
   The old code is not a reference for those.
5. **The S1 harness is a requirement, not a script.** Its report schema and artifact triple survive;
   its recorder must be rebuilt to film the journey.
6. **Do not plan parity before the web skeleton exists**; the old native clients are evidence of
   which surfaces matter, not a schedule.

## Change log

| Date | Change |
|---|---|
| 2026-12-03 | Initial inventory for the big-bang reset (D1). Evidence snapshot `ad94cdf7`. |
