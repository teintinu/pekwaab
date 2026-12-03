# Product requirements log

This is the durable record of what was asked, what is done and what is still open. It exists so no
prompt is lost between sessions and so the user can answer open questions by section id.

Status legend: **done** · **partial** · **planned** · **blocked**.

## Core product

| # | Requirement | Status | Where |
| --- | --- | --- | --- |
| R1 | Rust multi-service backend with clean architecture; domain entities + use cases are the specification | done | `crates/domain`, `crates/services/*` |
| R2 | Web frontend (TypeScript/Tailwind) with browser GPS tracking | done | `web/` |
| R3 | Native Android app with Android Auto and voice conversation | done (no device test) | `android/` |
| R4 | iPhone app with CarPlay | done (no device test) | `ios/` |
| R5 | Bluetooth OBD-II support | done | `android/`, `ios/`, `crates/adapters/obd2` |
| R6 | Altimetry in fuel/battery consumption | done | `crates/domain/src/use_cases/estimate_energy.rs` |
| R7 | `AGENTS.md` spec-first rule and newcomer build rules | done | `AGENTS.md` |
| R8 | Free icon sources | done | lucide (web), Material (Android), SF Symbols (iOS) |
| R9 | Version 0.0.1 until the user validates it as v1 | done | workspace/version files |
| R10 | English identifiers and documentation | done, enforced | `scripts/check-language.sh`, CI |
| R11 | Alpha environment for post-push versions | done | `deploy/k8s-app/alpha.yaml`, `scripts/deploy-alpha.sh` |
| R12 | A/B deployment with individual user selection | done | flags allowlist/rollout, `deploy/k8s-app/README.md` |
| R13 | Offline download manager: description, size, last use, dependencies, removal warning and total bytes | done on web; apps planned | `web/src/offline/library.ts`, `OfflineLibraryPanel.tsx` |
| R14 | HTTPS for pekwaab.com/.org/.net/.info | done | BIND zones, cert-manager, `deploy/dns/README.md` |
| R15 | Sygic-style next stops: fuel/charging by vehicle, sleep, food, restroom, planned stop, max 4 ordered by distance, tap adds next stop without clearing the route | done; real PostGIS data in production | `/v1/route/upcoming`, `/v1/route/insert-stop` |
| R16 | Proximity hazard alerts with spoken warnings | done web/Android/iOS | `/v1/alerts`, `EvaluateHazardAlerts` |
| R17 | Personal key-value store with quotas | done | `crates/services/kv` |
| R18 | Durable SQLite persistence for vehicle, hazards, flags, kv | done | `crates/adapters/sqlite` |
| R19 | Peer-to-peer WebRTC swarm for hazards/traffic with torrent-like discovery and density-adaptive regions | partial: signaling, domain policy and web gossip wired; signing/TURN/native clients pending | `crates/services/swarm`, `docs/adr/0002-p2p-swarm.md` |
| R27 | Public KPI panel at kpi.pekwaab.info (per-service CPU/memory/storage, owned-data backup; no site/app link, no auth in v1) | done | `crates/services/admin`, `deploy/k8s-app/admin.yaml` |
| R28 | End-to-end Playwright benchmark of the deployed alpha PWA with reference routes | done | `web/scripts/benchmark-e2e.mjs` |
| R30 | Alpha simulator fast-forward (+1 h at current speed), stopping at stops/destination/traffic controls | in progress | ADR 0007 |
| R29 | Route session: main + active sub-route, ordered stops (remove/reorder), alternatives, 3 min / 3 h recalculation | in progress | ADR 0006 |
| R26 | Tolls and prices along the route, from a self-hosted database synced peer-to-peer, with optional third-party/paid API adapters | planned | ADR 0005 |
| R25 | Offline route packs: corridor `X km`, progressive download, graded detail and rolling window over PMTiles | proposed (ADR 0003) | `docs/adr/0003-offline-route-packs.md` |
| R23 | Beta channel with its own namespace, hosts, TLS and signed beta app artifacts | done | `deploy/k8s-app/beta.yaml`, `dist/beta/`, `docs/STORE_RELEASE.md` |
| R24 | Store release preparation (Play internal testing, TestFlight, privacy policy, data-safety notes) | documented | `docs/STORE_RELEASE.md`, `site/privacy.html` |
| R22 | P2P network policy: direct swarm only on Wi-Fi/4G/5G without data saver; 3G/2G/roaming/unknown stay on the backend; no TURN in v1 | done on web | `DecideP2p`, `usePeerSwarm` |
| R21 | Saved places (favorites) validated by the domain, stored locally and synced through the personal KV | done on web; apps planned | `Bookmark`, `useBookmarks`, `BookmarksPanel` |
| R20 | Location button must explain failures and help grant permission instead of being disabled | done | `MapCanvas.tsx` location dialog |

## Trip forecast and energy prices (R32–R35)

| ID | Requirement | Status | Evidence |
| --- | --- | --- | --- |
| R32 | Trip forecast must show distance, estimated duration, energy quantity (kWh for electric, liters/kg per fuel type) and approximate cost | done on web/backend | `docs/API_FORECAST.md` |
| R33 | Each vehicle stores average consumption per energy source (kWh/100 km, L/100 km, kg/100 km) | planned | `VehicleProfile`, `VehicleForm` |
| R34 | Each charging/fuel station stores its price per kWh/liter/kg; when absent, use a regional average for that energy source and currency | regional prices done; station prices pending | `region_energy_prices`, PostGIS `amenities` |
| R35 | No schema migrations before 1.0.0; recreate alpha PostGIS/SQLite data when the schema changes | policy | `AGENTS.md` |

The estimate must keep distance/time independent from price: missing prices produce an unknown-cost
state, never a fabricated zero. Currency follows the station/region; mixed currencies are not summed.

## Reference currency (R36–R38)

| ID | Requirement | Status | Evidence |
| --- | --- | --- | --- |
| R36 | Settings must let the driver choose a reference currency and a simple manual conversion rate (1 BRL = X reference units) | web done; apps pending | `web/src/money.ts`, settings modal |
| R37 | The approximate trip cost must always be shown in the reference currency | in progress | `docs/API_FORECAST.md` |
| R38 | Automatically refresh the conversion rate from a trusted provider | TODO | `docs/TODO.md` |

Prices are collected in their local currency (BRL for the current data); the forecast converts the
final known cost to the reference currency. Unknown prices/currencies stay unknown.

## Measurement units (R39)

Settings expose distance units (automatic, km, miles) and consumption units (L/100 km, L/km, km/L).
Consumption is stored canonically per 100 km; the client converts only for display. Android and iPhone
must expose the same choices.

## Language and connection chrome (R40)

- The connection state is an icon-only badge with a tooltip/aria label "online"/"offline".
- The language control shows only a flag; its menu shows flag + endonym + the language name in the
  current UI language.
- Initial language follows the system/browser language, falling back to English.
- Choosing the language is the first action for a new driver, before vehicle onboarding.

## Compact route planner (R41)

- Waypoints are a compact list like Google Maps: the first field is "Local atual" (GPS), followed by
  destination and stops; no large uppercase labels.
- Route options come after all waypoints.
- Offline map is a route option; the corridor width lives only in Settings.

## Settings and vehicle management (R42)

Settings is tabbed: General (language, units, reference currency, offline corridor), Vehicles (list,
select, edit, remove, add), Offline (cache/sync) and Advanced (alpha internals). Opening Settings must
not force a new vehicle form; existing garage vehicles are listed and managed.

## Vehicle profile form (R43)

The vehicle form keeps the chosen model visible instead of asking again, has an editable vehicle name,
offers free SVG glyphs for car/truck/bus/motorcycle, and records energy level per source (battery,
gasoline, ethanol, diesel, CNG). Labels distinguish consumption from current level.

## Acceptance scenarios (R44–R47)

| ID | Requirement |
| --- | --- |
| R44 | Only **S1** runs now: Praia das Fontes → Morro Branco, Beberibe-CE; one electric `car-mg4`, full, no stops, same country. |
| R45 | Naming: `S<n>` simple (one car, same country, no stops), `M<n>` medium (one added complexity), `L<n>` large (multiple cars/stops/countries). S2–S4, M1–M4, L1–L2 are planned in `deploy/test/SCENARIOS.md`. |
| R46 | Every run writes `artifacts/<SCENARIO>/<car>.webm`, `.log`, `.txt` and a report (`report.json`) comparing emulated GPS with the planned route (average/max deviation, off-route samples) and planned vs simulated duration/speed. |
| R47 | Before a new run, previous results move to `artifacts/last-run/`; only one previous run is kept. Cars are `car-mg4` and `car-kwid`; the compose `kwid` profile starts a car only when the scenario needs it. |

No deploy or push without running S1 first.

## Peer-to-peer swarm (R19)

- Domain: geohash cells (`encode`, `bounds`, precision 4–7) and `AdaptiveSwarmRegion`: target 8 peers
  per cell, split at 16, merge at 4, 60 s hysteresis.
- Signaling: `crates/services/swarm` on port 8089, WebSocket `/swarm/ws`; rooms are geohash cells,
  SDP/ICE relayed, no hazard/traffic payload stored. The ingress exposes `/swarm` on `app.pekwaab.com`.
- Client: `web/src/swarm/PeerSwarm.ts` (WebRTC DataChannels, 6-peer cap, deterministic offerer,
  dedupe, reconnect, STUN).
- Research and trade-offs: `docs/adr/0002-p2p-swarm.md`.

Remaining work for R19:

1. ~~Sign peer payloads with a device key~~ — done: ECDSA P-256 device identity, signed envelopes and verification before display (web).
2. Add a TURN pool for symmetric mobile NATs; measure with real devices.
3. Split/merge metric based on opted-in peers, plus a minimum room lifetime.
4. Android/iOS WebRTC clients (they need native WebRTC; not started).
5. A visible opt-in/opt-out toggle, depending on Q1.

## Open questions for the user

| # | Question | Why it matters |
| --- | --- | --- |
| Q1 | Should P2P be opt-in (default off) or opt-out? | Privacy, battery and mobile data; opt-in is safer for v1. |
| Q2 | Is a paid TURN relay acceptable for users behind symmetric NAT? | Without it some mobile networks cannot connect P2P; cost per GB. |
| Q3 | Should traffic/hazard messages be signed by a device key, and may we store that key locally? | Prevents forged reports; affects account recovery. |
| Q4 | For next stops, is the demo amenity list acceptable until a self-hosted OSM extract exists? **Answered: no — self-host PostGIS in the cluster.** | Overpass is unreachable from the cluster; real data needs a local import. |
| Q5 | Do you want the offline manager on Android/iOS before PMTiles? | Both are pending; apps currently cannot list/delete downloads. |
| Q8 | ~~Toll categories?~~ **Answered:** the category is captured when registering the vehicle; the currency follows the country. | Still need the initial vehicle categories (car/motorcycle/truck/axles). |
| Q7 | ~~Trystero?~~ **Answered.** Web discovery uses Trystero (approved); backend becomes a rust-libp2p seed; Android/iOS use native libp2p; peers are preferred and the backend is bootstrap/fallback/persistence. See ADR 0004. |
| Q6 | Should the alpha deploy run automatically on every push (requires a GitHub runner/SSH secret) or stay manual via `scripts/deploy-alpha.sh`? | Automatic needs cluster credentials in GitHub. |

Reply with the ids, for example: `Q1 opt-in; Q2 yes up to X GB; Q4 local import`.
