# TODO — project paused

Status: **paused by the user** after the S1 acceptance run. No code changes until the user resumes.
This file is the prioritized backlog. Priorities:

- **P0** — blocks trustworthy validation, correctness or the next acceptance scenario.
- **P1** — required for the v0.0.1/v1 product scope.
- **P2** — later polish or explicitly deferred.

Done recently (kept only as context, not as work): trip forecast with km/time/energy/cost; regional
prices and station-price precedence; OSM `charge`/`currency` import; per-source consumption and state;
multi-connector vehicles; vehicle name/model/icon/colour; settings tabs; language-first gate; compact
planner; automatic BRL→reference rate on the PWA; S1 runner with video/log/txt/report and `last-run`.

## P0 — validation and correctness

### 1. S1 video covers only the first page

The S1 `.webm` currently records the PWA opening/planning page; it does not show the route being
executed, speed, progress or GPS comparison. Fix the recorder/orchestrator so the video walks through
the actual S1 journey (planned route, simulation/advance, indicators) or records a dedicated live test
dashboard fed by the controller. Acceptance requires the video, `.log`, `.txt` and `report.json` to
show the same run.

### 2. Hide latitude/longitude from the normal UI

The planner still exposes raw latitude/longitude inputs (`route.origin`/destination coordinate grids).
Remove them from the primary flow. Everything must be searched, selected and displayed by **name**
(place, address, saved place, vehicle, station). Coordinates may appear only behind an explicit
advanced/diagnostic action (e.g. simulator/debug panel), never in normal driving or planning. Apply to
PWA, Android and iPhone, including the simulator.

### 3. S1 must be approved by the user

S1 is the only enabled scenario. Do not enable S2–S4, M1–M4 or L1–L2 until the user validates S1
(video, logs and report). The S1 route is Praia das Fontes → Morro Branco, Beberibe-CE, one electric
`car-mg4`, full battery, no stops.

### 4. Currency correctness in the forecast

The forecast can return a station price in a non-BRL currency, but the PWA currently formats the total
with `convertBrl` (assumes BRL). Convert using the returned `currency` and the reference rate, or mark
the cost unknown when conversion is unavailable. Never add mixed currencies.

### 5. Fuel prices are still mostly regional

32 charging prices were imported, but fuel stations generally have no per-station price. Import
`fuel:*`/price tags where available, store currency, and use the station price before the regional
average. Keep unknown when neither exists.

## P1 — v0.0.1 product scope

### Acceptance ladder

- S2: same corridor, one charging stop.
- S3: combustion car, full tank, no stops.
- S4: flex car, consumption and fuel-price checks.
- M1: one planned stop.
- M2: toll plaza on route.
- M3: cross-border route with currency change.
- M4: low battery + specific connector constraint.
- L1: Umuarama → Parati → Niterói, electric + flex, two cars.
- L2: multiple stops, hazards, tolls and mixed currencies.
- Keep one video + `.log` + `.txt` + report per scenario/car and `last-run` for the previous run.

### Route and energy behaviour

- Route options “avoid highways/tolls/ferries” are UI-only; make the routing adapter honour them.
- “Avoid unpaved roads” remains disabled until a surface dataset exists; keep the tooltip and parity.
- Use the per-source fuel state in the HUD and in all fuel planning; flex shares one tank.
- Apply the configured distance/consumption units to every label and API presentation.
- Corridor width is configured; wire “Mapa offline da rota” to a real PMTiles/route-pack download.
- Search places during the trip (voice/single tap, detour ordering, no map obstruction). The old
  standalone search panel stays removed.

### Offline and data

- PMTiles/route-pack generation, progressive download, sliding window, cache limits and CDN.
- Replace the pinned GitHub mirror with a versioned S3 object and cache-busting.
- Import real toll plazas and editable prices; add P2P toll-price exchange with signatures.
- P2P: js-libp2p in web, native libp2p Android/iOS, signed messages, peer-first/backend fallback.
- Validate MEGA S4 credentials/endpoint (no bucket CORS; maps need a CDN).
- Backup/restore and importer scheduling evidence in alpha.

### Android / iPhone parity

Recent PWA work still needs the same flows on both native clients:

- language-first screen, flag-only selector, system language + English fallback;
- compact name-based planner, stops reorder, route options, offline option;
- settings tabs and vehicle list/add/edit/remove;
- vehicle name, persisted model, icon picker, per-source consumption and state;
- reference currency + automatic rate + units;
- forecast card with km/time/energy/cost in reference currency;
- icon-only connection badge with online/offline tooltip;
- remove raw coordinates from normal UI;
- loading/empty/error states and the same labels/validations.

Android Auto/CarPlay must expose the equivalent route/voice surfaces, not touch-only panels.

### Testing and delivery

- Android/iOS builds/tests in the regular gate; current clients have their own test suites but not a
  cross-client parity test.
- Store artifacts (APK/AAB, iOS archive), production image tag/rollout and signed releases.
- Privacy policy/store metadata and final v0.0.1 validation.

## P2 — later

- Reintroduce live tracker/telemetry in a dedicated Trip tab (PWA/Android/iOS).
- Vehicle photo/URL → LLM-generated icon, keeping the photo local by default.
- Expand the vehicle catalogue and richer model data.
- Additional analytics/KPI panels and admin tooling.
