# Pekwaab data model

Status: **draft for owner approval** — 2026-12-03.
Owner decisions: D3 (one domain per runtime), D4 (Rust backend), D5 (spec + fixtures).
Depends on: [SYSTEM.md](SYSTEM.md). Wire shapes: [`docs/API.md`](../API.md),
[`docs/API_FORECAST.md`](../API_FORECAST.md).

This document defines the entities, value objects and units that every runtime must agree on, the
storage choices per runtime, and the offline/sync rules. It is the reference for `spec/fixtures`: a
fixture that contradicts this document is a bug in one of the two, and both must change together.

## 1. Principles

1. **The domain owns the shape.** Tables, indexes and files are details behind ports. No SQL type, no
   IndexedDB store name and no Swift/Kotlin persistence annotation appears in a domain type.
2. **Canonical units in, display units out.** Every runtime stores and computes in SI (meters, seconds,
   m/s, kWh, liters, kg, degrees). Conversion to miles, km/L or °F happens only in the display layer of
   a client. The server never returns a display unit.
3. **Absent is a state, not a zero.** Unknown price, unknown currency conversion, unknown altitude or
   unknown connector produce an explicit `unknown` state. Zero is a value.
4. **No mixed units, no mixed currencies.** kWh and liters never sum; BRL and USD never sum.
5. **Deterministic arithmetic.** Money and unit prices are integers. Rounding happens in exactly one
   place per operation and is pinned by a fixture.
6. **Local-first where the driver owns the data, server-first where the community does.** See §8.
7. **Disposable alpha data.** No migrations, no backfills, no compatibility shims before 1.0.0 (§9).

## 2. Value objects and units

### 2.1 Units

| Quantity | Canonical unit | Representation | Wire field | Display (client only) |
|---|---|---|---|---|
| Position | WGS84 degrees | `f64`, 7 decimals (~1 cm) | `lat`, `lon` | name/address |
| Bounding box | degrees | `minLon, minLat, maxLon, maxLat` (lon first) | `bbox` | — |
| Distance | meter | `f64`, 0.1 m resolution on the wire | `distance_m` | km/mi, auto |
| Duration | second | `f64`, 0.1 s on the wire | `duration_s` | min/h |
| Speed | meter/second | `f64` | `speed_mps` | km/h, mph |
| Altitude | meter | `f64`; only gain/loss matter, so the vertical datum cancels | `altitude_m` | — |
| Bearing | degree 0 ≤ x < 360 | `f64`, 0.1° | `bearing_deg` | compass label |
| Electric energy | kilowatt-hour | `f64`, 0.001 kWh | `kwh` | kWh, Wh |
| Liquid fuel | liter | `f64`, 0.01 L | `l` | L, gal |
| CNG | kilogram | `f64`, 0.01 kg | `kg` | kg |
| Consumption | canonical unit per 100 km | `f64`: `kWh/100km`, `L/100km`, `kg/100km` | `per_100km` | L/100km, L/km, km/L, mi/100mi |
| Charger power | kilowatt | `f64`, 0.1 kW | `max_power_kw` | kW |
| State of charge / level | percent 0-100 | `f64`, 0.1 % | `level_percent` | percent or volume |
| Time | milliseconds since Unix epoch, UTC | `i64` | `*_ms` | locale-formatted |
| Money | minor unit (cent) | `i64` | `amount_minor` | locale currency |
| Unit price | micros of the major unit per unit (1e-6) | `i64` | `unit_price_micros` | currency per kWh/L/kg |
| Exchange rate | target units per 1 source unit × 1e6 | `i64` | `rate_micros` | ratio |
| Confidence | basis points 0-10000 | `i64` | `confidence_bp` | none |
| Country/region | ISO 3166-1 alpha-2, optional ISO 3166-2 | `string` | `country`, `region_code` | — |
| Currency | ISO 4217 uppercase 3 | `string` | `currency` | symbol and locale format |
| Id | UUID string | `string` | `id` | — |

Why integer micros for unit price: a station price of BRL 0.679/kWh cannot be represented exactly as a
float and must produce identical costs in TypeScript, Kotlin, Swift and Rust. `679_000` micros is exact.
Money is integer minor units for the same reason.

### 2.2 Rounding policy

| Operation | Rule | Where |
|---|---|---|
| Energy quantity to wire | round half away from zero, 3 decimals for kWh, 2 for L and kg | domain (server and client), then DTO |
| Cost from quantity × unit price | `round_half_away(quantity × price_micros / (1e6 × minor_per_major))`, integer math after the multiply | domain `ComputeEnergyCost` |
| Currency conversion | `round_half_away(amount_minor × rate_micros / 1e6)` | domain `ConvertToReferenceCurrency` |
| Display formatting | locale rules, never fed back into a computation | `ui-web/src/format`, `ui-domain` `DisplayValue` |
| Distance/duration on the wire | 1 decimal | DTO layer |

Only the domain rounds. An adapter passes values through; a component formats but never re-rounds for
storage. Tolerance for float comparison in fixtures is defined in
[`spec/behavior/tolerance.md`](../../spec/behavior/tolerance.md) and mirrored in
[CROSS_PLATFORM.md](CROSS_PLATFORM.md) §5.

### 2.3 Wire note for money and prices

The target contract carries the authoritative integer `unit_price_micros` and keeps the decimal
`unit_price` as **display-only** (it exists in `docs/API_FORECAST.md` examples). Clients must compute
with micros. When the backend lands, `docs/API_FORECAST.md` gains the integer field and a sentence
saying which one is authoritative; this is additive, not a breaking change.

The same applies to cost: `cost_cents` and `total_cost_cents` in the existing contract are already
integer minor units, so they are the canonical representation and `cost_minor` is the field name used
inside the domain and in new endpoints. `cents` is BRL-specific naming and must not acquire a different
meaning for another currency; the `currency` field always accompanies the amount. Money and price
fields are never floats on the wire, and no client re-derives a cost from a formatted string.

### 2.4 Identity and time

- Ids are UUID v4 strings generated by the `IdGenerator` port (fake: deterministic sequence).
- An **idempotency key** is a UUID generated by the client **at capture time**, before any network
  attempt, and is never regenerated on retry. It is a separate value from `client_report_id`.
- Server-assigned ids are authoritative once returned; the client stores the mapping
  `client_report_id → server_hazard_id` for reconciliation.
- `captured_at_ms` is the device clock (untrusted, advisory). `reported_at_ms`, `expires_at_ms` and
  every `updated_at_ms` written by the server come from the server `Clock`.
- Ordering uses explicit timestamps, never insertion order. Ties break by id to stay deterministic.

## 3. Vehicle

| Field | Type | Unit / values | Invariant |
|---|---|---|---|
| `id` | UUID | — | stable across edits |
| `name` | string | 1-40 chars, user text | not a localization key; may be localized by the user |
| `carriers` | `EnergyCarrier[]` | see below | 1-4 entries, unique `source` |
| `connectors` | `ConnectorKind[]` | type2, ccs2, chademo, tesla, j1772, gb_t, schuko | only for electric carriers |
| `mass_kg` | f64 | kg | 100 < x ≤ 40,000 |
| `drag_area_m2` | f64 | m² | 0.2 < x ≤ 3.0 |
| `icon` | enum | car, truck, bus, motorcycle | drives the map glyph |
| `colour` | token id | design token | no raw hex |
| `toll_category` | enum | car, motorcycle, truck_2_axle, truck_3_axle, … | captured at registration |
| `created_at_ms`, `updated_at_ms` | i64 | UTC | `updated_at_ms` increases |

`kind` (`electric` | `combustion` | `hybrid`) is **derived** from `carriers`, never stored: one electric
carrier → electric; no electric carrier → combustion; both → hybrid (a flex car is a hybrid of gasoline
and ethanol). Deriving removes a second source of truth.

| `EnergyCarrier` field | Type | Unit | Invariant |
|---|---|---|---|
| `source` | enum | electric, gasoline, ethanol, diesel, cng | unique per vehicle |
| `capacity` | f64 | kWh usable, L, or kg depending on source | > 0 and ≤ 500 (kWh), ≤ 500 (L), ≤ 200 (kg) |
| `level` | f64 | same unit as capacity | 0 ≤ level ≤ capacity |
| `consumption_per_100km` | f64 | kWh/100km, L/100km, kg/100km | 0 < x < 100 |
| `tank_group` | string, optional | — | carriers sharing one physical tank share a group (flex: gasoline + ethanol) |

Rules:

- Energy per source is computed per carrier and never summed across carriers.
- For a shared `tank_group`, the group's capacity is the tank size and the level applies to the group;
  the per-source quantities split by usage, not by capacity.
- Telemetry sets `level` from a percentage: `level = percent × capacity / 100`, rounded to the unit
  resolution of §2.2.
- Validation (`ValidateVehicleProfile`, shared rule) runs on the client before sending and on the
  server before storing. Invalid input returns `Validation`, never a clamped value.

## 4. Stations, prices and currency

### 4.1 Station

| Field | Type | Notes |
|---|---|---|
| `id` | string | stable per import; prefix by source (`osm:node/123`) |
| `kind` | enum | charging, fuel, mixed |
| `name` | string | provider text; display as data, not as UI copy |
| `operator` | string, optional | — |
| `point` | GeoPoint | required |
| `address` | string, optional | — |
| `connectors` | `Connector[]` | charging and mixed |
| `fuels` | `EnergySource[]` | fuel and mixed |
| `prices` | `StationPrice[]` | may be empty |
| `source` | enum | osm, ocm, community, manual |
| `attribution` | string | licence text to show where required |
| `updated_at_ms` | i64 | import time |

`Connector`: `kind` (enum), `max_power_kw` (f64), `count` (u16 ≥ 1).
`StationPrice`: `source` (energy source), `unit` (`kwh` | `l` | `kg`), `unit_price_micros` (i64 ≥ 0),
`currency` (ISO 4217), `observed_at_ms` (i64). A price with an unknown currency is not a price.

### 4.2 Price resolution (server-owned rule)

`ResolveEnergyPrice` for a forecast, per energy source:

```text
1. candidate = station prices for that source, along the route
     - within the route corridor (default 3 km, configurable in Settings)
     - connector compatible when the carrier is electric
     - currency known and unit matching the source
   pick nearest to the route by distance, then latest observed_at_ms, then lowest id
   -> price_source = "station"

2. else region average for (region_code, source, currency)
   -> price_source = "region"

3. else -> price_source = "unknown", cost = null, source listed in forecast.unknown
```

- Region comes from `RegionResolver` (country + state) of the route's points; a route crossing regions
  uses the region of the majority of its distance, and a cross-border route reports each currency
  separately with no total unless a single reference currency conversion exists.
- A price in a currency without a conversion rate is treated as unavailable, not converted at 1.0.
- The result never fabricates a value: `unknown` is a first-class outcome and is what the UI shows.

### 4.3 Money and reference currency

| Value object | Fields | Rules |
|---|---|---|
| `Money` | `amount_minor: i64`, `currency` | currency required; no arithmetic across currencies |
| `UnitPrice` | `price_micros: i64`, `unit`, `currency`, `source`, `observed_at_ms` | `unit` must match the energy source |
| `ExchangeRate` | `from`, `to`, `rate_micros: i64`, `source` (manual or automatic), `observed_at_ms` | manual in 0.0.1; automatic refresh is a tracked TODO |
| `CostView` | `known: Money` or `unknown: reason` | a cost is never `0` when unknown |

- The driver picks a reference currency in Settings and enters a manual rate (`1 BRL = X reference`).
- Every approximate trip cost is displayed in the reference currency; the local currency is kept in the
  payload so the UI can show "R$ 24,756 ≈ US$ 4.97".
- If the rate is missing or stale beyond the documented window, the converted cost is unknown. A
  converted zero is a defect.
- Reference currencies supported in alpha: BRL plus a fixed list of ISO codes (USD, EUR, GBP, ARS, CLP,
  PYG, UYU, BOB, PEN, COP). Adding a code is data, not code.

### 4.3 POI catalog (self-hosted PostGIS, D8)

| Entity | Fields | Notes |
|---|---|---|
| `Poi` | `id`, `layer`, `kind`, `point`, `name?`, `source`, `updated_at_ms`, `tags?` | one map feature; `name` is provider data, not UI copy |
| `PoiLayer` | `id`, `display_category`, `default_visible`, `min_zoom`, `source` | the layer registry the Settings toggles |
| `PoiQuery` | `bbox`, `zoom`, `layer_ids`, `limit` | bounded; the service rejects an unbounded query |

Rules:

- The real source is the self-hosted PostGIS `amenities`/`pois` data via the Rust POI service; the
  client never queries PostGIS directly.
- Only enabled layers are returned. A layer with no data in the bbox returns an empty result with a
  coverage flag, never fabricated points.
- A cached response carries `fetched_at_ms` and `coverage_bbox`; stale data is labelled.
- The fake `PoiSource` returns the fixed fixture set per layer for the same contract test.

## 5. Routes, stops and route session

### 5.1 Route

| Field | Type | Notes |
|---|---|---|
| `id` | string | provider id or generated |
| `geometry` | `GeoPoint[]` | ordered; altitude optional per point |
| `distance_m` | f64 | ≥ 0 |
| `duration_s` | f64 | ≥ 0 |
| `bounds` | BoundingBox | computed from geometry |
| `steps` | `Step[]` | may be empty |
| `provider` | enum | osrm, demo, cached |
| `is_demo` | bool | true for the straight-line provider; clients must not present it as road data |
| `computed_at_ms` | i64 | server clock |

`Step`: `maneuver` (enum: depart, turn, roundabout, merge, fork, ramp, arrive, …), `modifier`
(left/right/slight/sharp/uturn/straight), `road_name` (optional, provider data), `instruction_key`
(i18n key such as `guidance.turn.right`, **not** an English sentence), `distance_m`, `duration_s`.
Clients localize from `maneuver` + `modifier` + `road_name`; server-side English strings are not part
of the contract.

### 5.2 Stop and route session

`Stop`: `id`, `point`, `label` (place name or user text), `kind`
(`origin` | `destination` | `waypoint` | `charge` | `fuel` | `food` | `rest` | `planned`), `place_id`
(optional), `arrival_eta_s` (optional), `dwell_s` (optional, default 0).

`RouteSession` (client-owned, in the client domain):

| Field | Type | Rule |
|---|---|---|
| `main_route` | Route | the original origin → destination |
| `active_route` | Route | what guidance follows (main or a detour leg) |
| `stops` | `Stop[]` | ordered; first is the origin, last the destination |
| `alternatives` | `Route[]` | candidates for the active leg |
| `next_stop_index` | u8 | 0-based into `stops` |
| `corridor_m` | f64 | off-route threshold, default 60 m |
| `last_recalculated_at_ms` | i64 | — |

Rules (ADR 0006, shared rule where the client evaluates them):

- Recalculate only to the next stop when the driver leaves the active line.
- Next-stop ETA between 10 and 30 min → recalculate that leg every 3 min and offer a materially faster
  alternative.
- Main route exists → background recalculation every 3 h.
- A manual "recalculate" bypasses timers and targets the next stop.
- Timers run only while tracking is active. All timers come from `ClockPort`.
- `AddStop` inserts after the current stop and keeps the main route; `RemoveStop`/`MoveStop` replan the
  affected leg; `SelectAlternative` replaces `active_route` only.

## 6. Hazards, traffic and the offline queue

### 6.1 Hazard

| Field | Type | Notes |
|---|---|---|
| `id` | UUID | server-assigned |
| `kind` | enum | accident, hazard, pothole, road_closure, construction, stopped_vehicle, flooding, debris, animal |
| `point` | GeoPoint | — |
| `reported_at_ms` | i64 | server clock |
| `expires_at_ms` | i64 | `reported_at_ms + ttl(kind)` |
| `confidence_bp` | i64 0-10000 | derived from kind base + votes |
| `confirmations` | u32 | monotonic |
| `denials` | u32 | monotonic |
| `source` | enum | community, import, simulator |
| `reporter_ref` | string | hash of the device id, never the id itself |
| `status` | enum | active, expired, removed |

`ttl(kind)` alpha defaults (the domain constant is authoritative; changing one requires a fixture
update):

| Kind | TTL | Rationale |
|---|---|---|
| `stopped_vehicle` | 30 min | transient |
| `accident` | 2 h | cleared by authorities |
| `hazard` | 3 h | generic |
| `flooding` | 6 h | weather-dependent |
| `animal` | 6 h | transient |
| `debris` | 12 h | cleanup window |
| `road_closure` | 12 h | may last longer; re-reportable |
| `construction` | 7 d | long-lived |
| `pothole` | 24 h | persists until repaired |

Dedupe (`Hazard::is_duplicate`): same `kind`, distance ≤ 50 m, both active, and the existing report was
created within the last 10 minutes → the new report becomes a confirmation of the existing hazard
instead of a new row. The predicate is in the domain; the adapter only narrows candidates by bbox and
kind.

Votes: confirm +1 `confirmations`; deny +1 `denials`. Confidence =
`clamp(base_bp(kind) + 500×confirmations − 700×denials, 500, 10000)` basis points. A hazard whose
denials exceed confirmations by 3 and whose confidence is below 2000 becomes `removed` and is no longer
returned. Exact constants live in `policies/hazard.rs` and are pinned by `FX-HAZ-003`.

### 6.2 Offline report and queue

`OfflineReport`:

| Field | Type | Notes |
|---|---|---|
| `client_report_id` | UUID | local identity, never leaves the device except for reconciliation |
| `idempotency_key` | UUID | generated at capture, reused on every retry |
| `kind` | HazardKind | — |
| `point` | GeoPoint | captured position |
| `captured_at_ms` | i64 | device clock, advisory |
| `note` | string, optional | user text, ≤ 140 chars, never uploaded in 0.0.1 |
| `attempts` | u8 | 0 until the first failed upload |
| `last_attempt_at_ms` | i64, optional | — |
| `state` | enum | pending, uploading, failed, discarded |
| `server_hazard_id` | UUID, optional | set on success |
| `last_error_code` | string, optional | from the API `code`, for diagnostics only |

`SyncOfflineReports` (shared rule, `MAX_UPLOAD_ATTEMPTS = 5`):

1. Take only `pending` and `failed`-but-retryable reports.
2. Order by `captured_at_ms` ascending; ties break by `client_report_id` so all runtimes agree.
3. Upload one at a time with the original `Idempotency-Key`.
4. Success → remove from the queue (record `server_hazard_id` in a short reconciliation log).
5. Failure → `attempts += 1`, `last_attempt_at_ms = now`, state `pending` while `attempts < 5`, then
   `failed` and no automatic retry.
6. Manual retry resets `attempts = 0` and state `pending`; manual discard sets `discarded` and removes
   the payload.
7. A duplicate replay never creates a second hazard and never adds a confirmation.

### 6.3 Traffic incident

`TrafficIncident`: `id`, `kind` (jam, accident, construction, road_closure, hazard, weather), `point`,
`severity` 1-3, `delay_s`, `reported_at_ms`, `expires_at_ms`, `source`. Expired incidents are never
returned. `source` travels in the payload so each client can honor that provider's licence.

## 7. Other entities

| Entity | Fields | Notes |
|---|---|---|
| `Place` | `id`, `name`, `kind` (fuel, charging, food, parking, lodging, shop, attraction, other), `point`, `address?`, `source` | search result; never fabricated when the provider fails |
| `SavedPlace` | `id`, `label` (Home/Work/custom, user text), `kind` (home, work, custom), `point`, `created_at_ms`, `deleted_at_ms?` | soft delete so a later sync can propagate removal |
| `Settings` | `language`, `unit_system` (auto, metric, imperial), `consumption_unit` (per_100km, per_km, km_per_unit), `reference_currency`, `exchange_rate`, `offline_corridor_km` (1-50, default 3), `poi_visibility` (`PoiKind → bool`), `map_theme` (auto, day, night), `telemetry_enabled`, `simulator_enabled` (alpha) | one record per device; local-first |
| `TripForecast` | `distance_m`, `duration_s`, `energy[]`, `total_cost?`, `reference_cost?`, `unknown[]`, `computed_at_ms` | assembled server-side (§4.2) |
| `EnergyEstimate` | `source`, `quantity`, `unit`, `unit_price_micros?`, `price_source` (station, region, unknown), `cost_minor?`, `currency?`, `consumption_per_100km` | one row per carrier; cost null when unknown |
| `CoverageRegion` | `id`, `bbox`, `corridor_km`, `downloaded_bytes`, `total_bytes`, `status` (planned, downloading, ready, stale), `version`, `fetched_at_ms` | route bbox padded by 3 km |
| `CacheEntry` | `key`, `kind`, `payload`, `fetched_at_ms`, `ttl_ms`, `source` | every cached read exposes its age |
| `TelemetrySample` | `speed_mps`, `level_percent`, `rpm`, `voltage`, `at_ms`, `source` (obd2, simulator) | last sample kept; history is not persisted server-side |
| `FeatureFlag` | `key`, `description`, `enabled`, `rollout_percent` (0-100), `allowlist[]`, `updated_at_ms` | assignment is deterministic (§4.2 in BACKEND) |
| `KvEntry` | `namespace`, `key`, `value`, `bytes`, `updated_at_ms` | quotas: 64 KiB/value, 1,000 keys, 1 MiB/owner |

## 8. Storage choices, ownership and sync

### 8.1 Storage per runtime (details behind ports)

| Data | PWA | Android | iOS | Server |
|---|---|---|---|---|
| Settings | IndexedDB store `settings` | DataStore (Preferences/Proto) | `UserDefaults` + one JSON file | optional KV mirror |
| Vehicle profile | IndexedDB store `vehicles` | Room table `vehicle` | JSON file | SQLite `vehicle` (one row) |
| Offline queue | IndexedDB store `offlineQueue` | Room table `offline_report` | JSON file `offline-queue.json` | not stored (server receives it) |
| Hazards cache | IndexedDB store `hazards` | Room table `hazard` | JSON file per bbox | SQLite `hazards` |
| Stations / region prices | IndexedDB store `stations` | Room tables | JSON files | PostGIS (`amenities`, `region_energy_prices`) |
| POI cache (map layers) | IndexedDB store `pois` | Room table `poi` | JSON file per layer/bbox | PostGIS (`amenities`/`pois`) via the Rust POI service |
| Offline tiles / route packs | Cache Storage + OPFS | app files dir | Caches dir | object storage + CDN |
| Saved places | IndexedDB store `places` | Room table `saved_place` | JSON file | — (later KV) |
| Route session | IndexedDB store `session` (last only) | Room table `route_session` | JSON file | — (stateless recompute) |
| Feature flags | IndexedDB store `flags` | DataStore | JSON file | SQLite `feature_flags` |
| Telemetry samples | memory only | memory only | memory only | latest state in `vehicle` |

The exact technology is an adapter decision and may change without touching a rule. What may not change:
the store names (`settings`, `vehicles`, `offlineQueue`, `hazards`, `stations`, `places`, `session`,
`flags`) because contract tests and the offline panel reference them.

### 8.2 Ownership

| Data | Authority | Conflict rule |
|---|---|---|
| Hazard, traffic, station, region price, flag | server | server value wins; client cache is read-only |
| Vehicle profile, settings, saved places | client (local-first) | last write by `updated_at_ms` wins; ties by device id |
| Offline report queue | client | ordered by `captured_at_ms`, `client_report_id` |
| Route session | client | recomputed from the server route on the next online plan |
| KV entries | server per owner | last write wins; quota rejects, never truncates |
| Reconciliation of `client_report_id → server_hazard_id` | client | append-only, pruned after 30 days |

### 8.3 Offline rules

1. Every report gets its `Idempotency-Key` at capture time; replay is always safe.
2. Pending reports upload oldest-first; failures increment `attempts`; after 5 a report stops retrying
   automatically and the UI offers retry or discard.
3. Before a route, the client caches the coverage area (route bbox + 3 km corridor, `offline_corridor_km`
   configurable 1-50) plus hazards and traffic for it, and shows the data with a timestamp.
4. Offline screens say they are showing cached data. Stale data is never presented as live.
5. Freshness windows: hazards 60 s, traffic 120 s, station prices 24 h, flags 5 min, tiles until evicted.
   Beyond the window the data is shown as stale (visibly) or withheld — never silently trusted.
6. No write is lost silently: a local write that cannot reach the server is queued or marked pending, and
   the UI shows that state.

### 8.4 Deletes

- User data (vehicle, saved place, settings) uses a soft delete (`deleted_at_ms`) so a future sync can
  propagate the removal; a purge compacts after 30 days.
- Cached server data is hard-deleted when it expires or the user clears the cache.
- Queue entries are hard-deleted on success or discard.

## 9. No migrations before 1.0.0

The alpha databases are disposable. The rule (D1, R35) is enforced by making migrations impossible:

- Schema is created with `CREATE TABLE IF NOT EXISTS` and PostGIS-side `CREATE TABLE` during import.
- There is no migration runner, no `schema_migrations` table, no backfill script and no compatibility
  branch in any runtime.
- Each store records a **schema fingerprint** (a constant hash of the schema definition). On startup,
  a mismatch means: stop, drop and recreate the alpha store. For the PWA, the same mismatch clears the
  affected IndexedDB stores. This is alpha-only behavior and is logged loudly.
- Data that must survive a schema change is exported by hand before the change, not migrated by code.
- From 1.0.0 onward, migrations become a requirement: a versioned, reviewed, forward-only migration set
  per store, with the fingerprint replaced by a real version. That work starts only after the owner
  validates 1.0.0.

A pull request that adds a migration, a backfill or a compatibility shim before 1.0.0 is rejected.

## 10. Retention and privacy

| Data | Retention | Note |
|---|---|---|
| Hazard | until `expires_at_ms`, then excluded; purged after 7 days | community data |
| Offline queue | until success/discard, purged after 30 days at `failed` | — |
| Telemetry | last sample only in memory; the vehicle's current level is persisted | no location history |
| Logs | 30 days in alpha | no coordinates at info, no user text |
| Tiles / offline packs | until evicted or removed by the driver | size shown before download |
| Saved places / settings | until the driver removes them | soft delete |

`reporter_ref` is a salted hash of the anonymous device id; the device id itself is 8-128 characters and
is never treated as a credential. No personal identifier is required anywhere in 0.0.1.

## 11. Fixtures that pin this document

| Fixture | Pins |
|---|---|
| `spec/fixtures/shared/estimate-energy/*` | carrier physics, altitude gain/loss, unit output |
| `spec/fixtures/shared/validate-vehicle-profile/*` | every invariant in §3, including flex shared tank |
| `spec/fixtures/server/resolve-energy-price/*` | §4.2 precedence, currency rules, unknown |
| `spec/fixtures/server/plan-trip-forecast/*` | one row per carrier, unknown set, never zero |
| `spec/fixtures/shared/convert-to-reference-currency/*` | §4.3 rate, rounding, unknown conversion |
| `spec/fixtures/client/convert-distance-display/*` | unit conversion and rounding for display |
| `spec/fixtures/shared/evaluate-hazard-alerts/*` | cone, look-ahead, max 5, ordering |
| `spec/fixtures/shared/sync-offline-reports/*` | §6.2 ordering, attempts, cap, idempotent replay |
| `spec/fixtures/server/report-hazard/*` | TTL table, dedupe radius/window, confidence |
| `spec/fixtures/shared/reorder-stops/*` | stop ordering invariants |
| `spec/fixtures/shared/plan-offline-coverage/*` | bbox + 3 km corridor |

## 12. Review checklist for data changes

- [ ] The change is in a domain type, and every runtime that implements the rule gets the fixture.
- [ ] Units are canonical; nothing stores a display unit or a formatted string.
- [ ] Money and unit prices are integers; no float money.
- [ ] Unknown is modeled explicitly; no zero substitute, no clamped value.
- [ ] Mixed currencies and mixed energy sources are refused, not summed.
- [ ] Determinism: ordering, tie-breaks and rounding are specified and pinned by a fixture.
- [ ] Storage change is behind a port; no rule in SQL or in a store name.
- [ ] No migration, backfill or compatibility shim; alpha data is recreated.
- [ ] Cached reads expose `fetched_at_ms`; stale is never presented as live.
- [ ] Privacy: no PII, no raw coordinates in logs, hashed reporter reference.
