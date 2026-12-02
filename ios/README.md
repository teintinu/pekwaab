# Pekwaab for iPhone (v0.0.1)

A native Swift 6 / SwiftUI client for the Pekwaab backend. It tracks a drive with CoreLocation,
shows speed, altitude, distance and a live energy estimate from `POST /v1/trips/estimate`, edits the
vehicle profile, lists and votes on nearby hazards, warns about hazards ahead of the drive with a
localized banner and spoken alerts, plans routes on a free MapKit map with place search and traffic,
provides turn-by-turn steps with spoken guidance, and exposes a CarPlay map template with the planned
route summary.

Offline is a first-class mode: the last vehicle profile, hazard list, energy estimate and route plan
(route, estimate, charging stops and traffic snapshot) are kept in Application Support, hazard
reports made offline are queued with an idempotency key and uploaded when connectivity returns, and
every screen labels cached data with a timestamp.

No external Swift dependencies. Icons are SF Symbols only; no paid assets.

## Requirements

- macOS with Xcode 16 or newer (this checkout was verified with Xcode 27.2 and Swift 6.4).
- iOS 17+ deployment target.
- XcodeGen 2.40+ only if you want to regenerate `Pekwaab.xcodeproj`; the generated project is checked
  in. XcodeGen is **not** required to open or build the project.
- A running Pekwaab backend for live data (not required to build or to use cached data).

## Layout

```
ios/
├─ project.yml                  XcodeGen source for Pekwaab.xcodeproj
├─ Pekwaab.xcodeproj            generated project (open this in Xcode)
├─ PekwaabClient/               Swift Package: models, API client, offline store, retry queue, OBD-II
│  ├─ Package.swift
│  ├─ Sources/PekwaabClient/
│  │  ├─ Localization.swift     AppLanguage + system/stored/base language resolution
│  │  ├─ RouteGuidance.swift    RouteStep/RouteManeuver + pure projection and announcement engine
│  │  ├─ HazardAlertTracker.swift pure proximity-alert announcement policy (ids, mute, current alerts)
│  │  └─ OBD2/                  transport seam, ELM327 parser/client, CoreBluetooth link, telemetry throttle
│  └─ Tests/PekwaabClientTests/ (includes LocalizationTests.swift)
├─ App/                         SwiftUI app + CarPlay
│  ├─ PekwaabApp.swift
│  ├─ AppState.swift
│  ├─ BackendSettings.swift
│  ├─ Localization.swift        LanguageStore, AppLocalization, typed error localization
│  ├─ LocationTracker.swift
│  ├─ NetworkMonitor.swift
│  ├─ OBD2State.swift
│  ├─ Presentation.swift
│  ├─ Guidance.swift            localized maneuver labels, AVSpeechSynthesizer, audio session
│  ├─ HazardAlertSpeaker.swift  spoken proximity alerts, selected-language voice, ducking session
│  ├─ Views/
│  ├─ CarPlay/
│  ├─ Resources/
│  │  ├─ Info.plist
│  │  ├─ Localizable.xcstrings  String Catalog: 312 keys × 8 languages
│  │  └─ InfoPlist.xcstrings    localized location/Bluetooth permission prompts
│  └─ Pekwaab.entitlements
├─ scripts/set-known-regions.sh XcodeGen post-generation knownRegions patch
└─ README.md
```

`PekwaabClient` is used by both the SwiftUI screens and CarPlay. It contains no UIKit/SwiftUI imports,
so `swift build` and `swift test` work on macOS. The Xcode project builds the **same source files** as
a local `PekwaabClient` framework: this avoids depending on Xcode's package resolver while keeping the
Swift Package as the client's source of truth and verification gate.

## Build and test

### Client package (fast, no simulator)

```bash
cd ios/PekwaabClient
swift build
swift test
```

`swift test` covers hazard/model decoding, `Idempotency-Key` request headers, bounding-box query
formatting, route/place/traffic/charging decoding, route thinning, route-snapshot persistence, the
offline JSON store, retry backoff, the five-attempt upload limit, the OBD-II parser/client (echo,
`SEARCHING...`, `NO DATA`, `?`, multi-line frames, PIDs, DTCs, command deadlines and serialized
commands), the `TelemetryThrottle` send policy and `POST /v1/obd2/telemetry` request encoding and
404 handling, turn-by-turn step decoding (missing `steps`/`modifier`/`road_name` and unknown enum
values), guidance math (polyline projection, step boundaries, the 300 m warning, arrival and the
no-repeat announcement policy), proximity-alert decoding (full list, empty list, missing `eta_s` and
unknown kind) and the hazard alert tracker (nearest unannounced hazard, once-per-id, mute, unmute and
reset), plus language resolution (stored choice → system preference → English base) — 134 tests.

If SwiftPM is run inside a restricted sandbox that blocks its own nested sandbox or module cache,
prefix the command with `--disable-sandbox` and point caches inside the checkout:

```bash
TMPDIR="$PWD/.tmp" \
CLANG_MODULE_CACHE_PATH="$PWD/.tmp/clang-module-cache" \
SWIFT_MODULECACHE_PATH="$PWD/.tmp/swift-module-cache" \
swift test --disable-sandbox
```

### iOS app

Open `ios/Pekwaab.xcodeproj` and select the `Pekwaab` scheme. Or:

```bash
cd ios
xcodegen generate   # only when project.yml changed
xcodebuild -project Pekwaab.xcodeproj -scheme Pekwaab \
  -configuration Debug -sdk iphonesimulator \
  -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath build
```

For an unsigned CI build, add `CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO`. When building in a
sandbox that forbids nested `sandbox-exec` (as some agent/CI sandboxes do), add
`OTHER_SWIFT_FLAGS="-disable-sandbox"` so SwiftUI macros can run; normal Xcode builds do not need it.

The generated project has no external packages, so Xcode does not need network access to type-check
it.

## Pointing at the backend

The default base URL is `http://127.0.0.1:8080` and is configurable on the **Settings** tab. The value
is persisted in `UserDefaults` and both SwiftUI and CarPlay use it immediately. The Settings screen can
also call `GET /health` to show the running API version.

- **Simulator:** `127.0.0.1` is the Mac, so the default works when the backend runs on the same Mac:

  ```bash
  cargo run -p pekwaab-app          # from the pekwaab repository root
  # or: PORT=8080 cargo run -p pekwaab-app
  ```

- **Physical iPhone:** `127.0.0.1` is the phone itself. Use the Mac's LAN IP, for example
  `http://192.168.1.20:8080`, and make sure the backend listens on `0.0.0.0` (the app does by
  default). A tunnel (Tailscale, ngrok, …) works too.

`Info.plist` allows plain HTTP (`NSAllowsArbitraryLoads` and `NSAllowsLocalNetworking`) because v0.0.1
targets local backend URLs. Use HTTPS and remove that exception before a real deployment.

API usage:

| Feature | Endpoint |
|---|---|
| Start/stop tracking, live estimate every ~10 s | `POST /v1/trips/estimate` with the last 120 fixes |
| Vehicle form | `GET /v1/vehicle` (404 = not set) and `PUT /v1/vehicle` |
| Nearby hazards | `GET /v1/hazards?bbox=minLon,minLat,maxLon,maxLat` |
| Report at current location | `POST /v1/hazards` with optional `Idempotency-Key` |
| Vote | `POST /v1/hazards/{id}/votes` with `{"vote":"confirm"\|"deny"}` |
| Destination search | `GET /v1/search?q=...&bbox=...&limit=...` |
| Plan a route (geometry, totals, steps) | `POST /v1/route` with `{"waypoints":[{...}, {...}]}` |
| Traffic annotations | `GET /v1/traffic?bbox=minLon,minLat,maxLon,maxLat` |
| Energy, SoC after | `POST /v1/trips/estimate` with the thinned route |
| Charging stops | `POST /v1/charging/plan` with the thinned route |
| OBD-II telemetry | `POST /v1/obd2/telemetry` with `soc_percent` (+ speed/RPM/voltage) |

The energy formula is not reimplemented in Swift. The app displays only the API answer; when the API is
unreachable the last persisted estimate is shown with a **Cached** badge and its timestamp.

### Vehicle profile field-name compatibility

`docs/API.md` documents the state of charge as `battery_soc_percent`, while the current axum service
serialises the domain field as `soc_percent`. `PekwaabClient` decodes either name and sends both when
encoding, so the app works against the documented contract and the running service. This is isolated
in `PekwaabClient/Sources/PekwaabClient/PekwaabModels.swift`.

## Release and TestFlight

Requires an Apple Developer account, a signing team and (for CarPlay) Apple's approval of the
`com.apple.developer.carplay-maps` entitlement for the App ID.

```bash
export PEKWAAB_DEVELOPMENT_TEAM=ABCDE12345
scripts/archive-ios.sh
```

The script produces `ios/build/Pekwaab.xcarchive`; open it in Xcode Organizer to validate and upload to
TestFlight. Bump `MARKETING_VERSION`/`CURRENT_PROJECT_VERSION` in `project.yml` and regenerate the
project before archiving.

## Localization and the language setting

The app ships eight UI languages: English (base), Português, Español, Français, Deutsch, Nederlands,
Русский and 中文 (Simplified Chinese, `zh-Hans`). Proper nouns such as **Pekwaab**, **CarPlay**,
**OBD-II**, **Android Auto** and **OpenStreetMap** are intentionally not translated.

### Catalog layout and key style

- `App/Resources/Localizable.xcstrings` — every user-visible app string, including CarPlay templates,
  alerts, buttons, accessibility labels and error prefixes. It has 312 keys; each key has all eight
  localizations, and the five count strings use String Catalog plural variations.
- `App/Resources/InfoPlist.xcstrings` — the location and Bluetooth permission prompts from
  `Info.plist`, which iOS reads from `InfoPlist.strings` rather than `Localizable.strings`.
- Keys are the English source strings (`"Start tracking"`, `"No places found for “%@”."`). This keeps
  the SwiftUI call sites readable and lets Xcode's String Catalog editor show the source text beside
  each translation.

**Adding a string:**

1. Use it in code as a `LocalizedStringKey` (`Text`, `Label`, `Button`, `navigationTitle`, `Section`,
   `TextField`, `accessibilityLabel`) or, outside SwiftUI, through
   `AppLocalization.string("…")`.
2. Build once (`xcodebuild … build`) so Xcode emits the `LocalizedStringKey`/`String(localized:)`
   extraction data.
3. Open `Localizable.xcstrings` in Xcode, click **+** (or use *Editor → Add Localization*), paste the
   exact source string, and fill in the seven translations. In a text editor the same entry is a
   `"strings"` object with `localizations` for `en`, `pt`, `es`, `fr`, `de`, `nl`, `ru`, `zh-Hans`.
4. Keep every format specifier (`%@`, `%lld`, `%.0f`, `%%`) in the translation. For a count, add
   *Vary by Plural* in the Xcode inspector (or a `variations.plural` object with CLDR categories
   `one`/`few`/`many`/`other` in JSON); Russian uses `one`/`few`/`many`, Chinese only `other`.
5. Build and run `swift test`/`xcodebuild` again. `App/Resources/InfoPlist.xcstrings` follows the same
   workflow for permission prompts.

Source strings and call sites stay in sync through `AppLocalization`: it is a thin wrapper around
`String(localized:bundle:locale:)` that applies the user's selected language. SwiftUI view text uses
`LocalizedStringKey` and the environment locale; `String`-typed labels, state/error messages,
formatters and CarPlay use `AppLocalization` because they are rendered outside a view body.

### Language picker and runtime switching

**Settings → Language** offers *System default* plus the eight endonyms. The choice is stored in
`UserDefaults` under `pekwaab.language` (`LanguageStore`); `nil`/absent means follow the system
language. `AppLanguage.resolve(stored:systemPreferred:)` in `PekwaabClient` resolves:

1. the persisted choice, when supported (regional variants such as `pt-BR` match `pt`);
2. the first supported system preferred language;
3. English, so the UI never falls back to a key.

The app root applies the result with `.environment(\.locale, language.locale)` and rebuilds the tab
tree with `.id(language.reloadToken)`, so navigation titles and view bodies update immediately.
Messages produced outside SwiftUI (backend/OBD-II errors, notes) are already-localized strings; they
are cleared on a language change and appear in the new language on the next request rather than
remaining in the previous one. Date and decimal formatting use the same locale through
`PekwaabFormat`.

CarPlay has no SwiftUI environment. `AppLocalization` therefore reads the same `LanguageStore` value
and loads the matching compiled `.lproj` bundle from the app bundle (`pt.lproj`, `zh-Hans.lproj`, …)
with `String(localized:bundle:locale:)`. The coordinator's one-second refresh includes the language
code in its template signature, so bar buttons, information templates and alerts switch language
without restarting CarPlay. The built app contains `Localizable.strings`,
`Localizable.stringsdict` and `InfoPlist.strings` in all eight `.lproj` directories.

`project.yml` sets `developmentLanguage: en` and runs `scripts/set-known-regions.sh` after XcodeGen;
the script writes `Base, en, pt, es, fr, de, nl, ru, zh-Hans` into `knownRegions`, because XcodeGen
cannot infer the languages inside a `.xcstrings` file.

## Route planning, place search and traffic

The **Route** tab is built on MapKit, so it needs no API key and no paid map SDK. It shows the user's
position (`UserAnnotation`), the planned route polyline and traffic incidents as colour-coded
annotations with a severity and provider source.

- **Search.** Typing 2+ characters runs `GET /v1/search` after a 350 ms debounce, scoped to a 30 km
  box around the last fix. The origin is always the current location; select a result to set the
  destination. Results show the place kind, address and straight-line distance.
- **Plan.** `POST /v1/route` is called with `[{origin}, {destination}]`. The map fits the polyline and
  the tab shows distance, duration, average speed and ETA.
- **Turn-by-turn.** The route response may include `steps[]`; the tab lists them with localized
  maneuver labels, road names and per-step distances, highlights the current step while guidance
  runs, and offers **Start guidance** / **Stop guidance**. A route without steps shows a note instead
  of an empty card.
- **Energy and charging.** The route geometry is thinned to at most 120 points before
  `POST /v1/trips/estimate`, then `POST /v1/charging/plan` returns the charging stops (station,
  distance along the route, charge minutes, arrival → departure SoC) and whether the trip is
  feasible. The saved vehicle profile supplies the starting SoC when available.
- **Traffic.** `GET /v1/traffic` is queried over the route bounding box plus a 2 km corridor; the
  incidents are drawn on the map and listed with severity, delay and `source` attribution.
- **Offline.** The last route, estimate, charging plan and traffic snapshot are saved together (see
  below). If `POST /v1/route` fails, the tab restores that snapshot, labels it **Cached** with its
  timestamp, and keeps it visible. A failed traffic call alone reuses the cached traffic and marks
  only that section as cached. A failed estimate or charging call keeps the freshly planned route
  and shows a note instead of mixing numbers from an older route.

### Route thinning and timestamps

`Route.thinnedPoints(maxPoints: 120, minimumSpacingSeconds: 1)` samples the polyline evenly by arc
length (first and last vertices preserved) and assigns synthetic timestamps at least one second
apart. A fixed one-second cadence on a 20+ km route would imply an impossible speed, and the domain
rejects segments above 90 m/s; the spacing is therefore widened to the route's own duration when one
second would be too tight. The estimate service uses the timestamps only for sampling, so this keeps
the physical check meaningful instead of failing long routes.

### Turn-by-turn steps and spoken guidance

`RouteStep` mirrors the API's `steps[]`: `instruction`, `maneuver`, optional `modifier` and
`road_name`, `distance_m` and `duration_s`. Decoding tolerates a missing `steps` array, a missing
`modifier` or `road_name`, missing instruction/distance/duration fields and unknown
`maneuver`/`modifier` values, so an older or newer backend cannot make the whole route undecodable.
`Route.steps` defaults to `[]`, and `route.json` snapshots written before steps existed still load.

The steps list uses localized maneuver labels ("Turn right", "Keep left", "Roundabout", …) and the
road name; the provider's free-form `instruction` is shown only for an `unknown` maneuver, so the UI
follows the language picked in Settings instead of the backend's wording. The current row is
highlighted with a **Now** badge and a banner above the list, derived from the last fix before Start
and from the speaker's current step while guidance runs; the next row gets a **Next** badge.

`RouteGuidance` (in `PekwaabClient`) is pure: no UIKit, audio or CoreLocation. It projects the current
fix onto every polyline segment in a local metric plane, then reports the travelled distance, the
current and next step, the distance to the next maneuver and arrival. It emits four triggers:

- **guidance start** — the current step, on the first fix after Start;
- **step change** — the step just entered;
- **300 m before the next step** — an advance warning for that step (never for the final `arrive`
  step, whose announcement is the arrival itself);
- **arrival** — within 25 m of the route end, once.

Each step is announced at most once. The 300 m advance warning consumes the step, so crossing the
maneuver does not repeat the same instruction; a step entered without a preceding warning (a short
step, a fix that jumps over the warning window, or guidance started mid-step) is announced by the
step-change trigger instead. Repeated GPS fixes, standing still, reversing or re-entering an already
announced step never repeat an announcement.

`GuidanceSpeaker` consumes those announcements with `AVSpeechSynthesizer`:

- the voice is `AVSpeechSynthesisVoice(language:)` for the selected `AppLanguage`, falling back to its
  base language code when the regional identifier is not installed; the spoken text comes from
  `AppLocalization`, so it matches the visible language;
- the audio session uses `.ambient` with `.duckOthers` and the default mode, so music or a podcast
  keeps playing and is only ducked while a prompt speaks. The session is deactivated when the speech
  queue drains, on Stop, on leaving the Route tab and when the route is cleared or replaced, which
  restores the other app's volume;
- an interruption stops the current utterance and shows a localized status. If the system says the
  session should resume, the speaker reactivates for the next prompt; otherwise it ends guidance
  cleanly instead of speaking into a route owned by another app;
- guidance also stops when the app language changes, so a prompt is never finished in the previous
  language.

`Tests/PekwaabClientTests/RouteGuidanceTests.swift` covers step decoding (including the tolerant
cases), polyline projection including off-route fixes, step boundaries, the 300 m warning, arrival
and the no-repeat policy by driving a full route forwards and backwards.

## Proximity hazard alerts

While tracking, the Drive tab polls `GET /v1/alerts` every five seconds with the latest fix. The
request sends `lat`, `lon` and `lookahead_m=800`, plus `heading` and `speed_mps` when they are known. Heading comes from
CoreLocation's course when it is valid, otherwise from the bearing between the last two fixes
(ignoring pairs closer than 8 m, which would be noise while standing still). The service applies the
look-ahead distance and heading-cone rule and returns at most five hazards nearest first; the app
never reimplements that filter, it only supplies the driving context and displays the answer.

`HazardAlert` decodes `hazard_id`, `kind`, `distance_m`, `bearing_deg` and the optional `eta_s`. A
kind this build does not know decodes as `.unknown` and uses the generic hazard label, and a missing
`eta_s` only hides the ETA line, so an older or newer backend cannot make the alert list undecodable.

`HazardAlertTracker` (in `PekwaabClient`) is the pure announcement policy. It keeps the latest alerts
for the banner, remembers the hazard ids already announced, and returns the nearest alert that has
not been announced yet — or `nil` while muted. Each id is announced at most once per tracking
session, even if it leaves the list and comes back. The mute choice is persisted in `UserDefaults`
under `pekwaab.alerts.muted`; it suppresses speech but leaves the visual banner. Stopping tracking
clears the announced ids and the current alerts while keeping the driver's mute preference.

`HazardAlertSpeaker` speaks with `AVSpeechSynthesizer` using the selected language's voice and the
same `.ambient` + `.duckOthers` audio policy as turn-by-turn guidance. Alerts are best effort: an
offline device, an unreachable API, a decoding problem or an audio-session failure is ignored, and the
previous banner stays visible rather than surfacing an error over navigation.

The Drive banner uses the kind's SF Symbol and localized label, shows distance and ETA, and has mute
and dismiss buttons. Dismissing hides the current hazard id; a different hazard appears automatically
on a later poll. Its strings (`Hazard alert`, `%@ ahead · %@`, `ETA %@`, `Mute hazard alerts`,
`Unmute hazard alerts`, `Dismiss hazard alert`, `%.0f s`) are in the catalog for all eight languages;
the kind labels reuse the existing hazard translations.
`Tests/PekwaabClientTests/HazardAlertTests.swift` covers the four decoding cases (full list, empty
list, missing `eta_s`, unknown kind) and the tracker's six announcement cases.

## Offline mode

Everything in this section works with no network:

- **Cache:** `Application Support/Pekwaab/`
  - `vehicle.json` — last vehicle profile
  - `hazards.json` — last hazard list for the current area
  - `estimate.json` — last energy estimate
  - `route.json` — last route (including its `steps`) with its estimate, charging plan and traffic
    snapshot
  - `pending-hazard-reports.json` — queued hazard reports
- **Indicators:** Home shows an **Offline** badge and a **Cached** badge on the estimate; Route shows
  a **Cached** badge with the snapshot timestamp on the map and the plan (also when connectivity is
  lost after planning); Hazards shows the cache timestamp; Vehicle shows the cached profile
  timestamp; Settings lists the cache and queue state. Cached data is never presented as live.
- **Route cache:** the Route tab's trash button clears `route.json` (and the in-memory plan) without
  touching the vehicle, hazard or queue files.
- **Report queue:** a report is given a UUID `Idempotency-Key` at capture time, before any network
  attempt, and saved locally first. The queue is durable and uploads **oldest-first**. Successful
  uploads leave the queue; failures increment `attempts`, are retried with exponential backoff
  (5 s, 10 s, 20 s, 40 s, 80 s, 160 s, capped at 5 minutes). The header is sent on every attempt, so a
  replay returns the original hazard without adding a confirmation.
- **Retry limit:** matching the domain rule in `crates/domain/src/use_cases/sync_offline.rs`
  (`MAX_UPLOAD_ATTEMPTS = 5`), a report stops retrying automatically after five failures. Settings
  offers **Retry reports at the limit** and **Discard reports at the limit**; the queue is never
  silently dropped.
- **Connectivity:** `NWPathMonitor` triggers a flush as soon as the path is satisfied; a 15-second
  loop also flushes due reports. Both screens and CarPlay show the pending count.
- **Hazard preload:** starting tracking refreshes hazards immediately, and the app refreshes them as
  the car moves (first fix, then after roughly 1 km or 2 minutes). The last fetched list is cached with
  its timestamp and shown offline.
- **Proximity alerts:** the Drive banner polls `/v1/alerts` every 5 seconds while tracking. Alerts are
  not cached: a failed poll keeps the previous banner, and speech is simply skipped until a later poll
  succeeds. The mute preference is local and survives restarts.
- **CarPlay offline:** the template still starts/stops tracking, shows speed and the queued-report
  count, reports potholes into the queue, and shows the cached route summary (distance, ETA, charging
  stops) with its saved time when offline.

`PlanOfflineCoverage` (route bbox + 3 km corridor) is still a domain/WASM use case without an HTTP
endpoint. The iOS client therefore keeps the last planned route and its traffic snapshot instead of
duplicating the domain's coverage rule in Swift, and continues to preload hazards around the current
position. When an endpoint exposes `PlanOfflineCoverage`, the app should cache that area through the
API rather than reimplementing it.

## OBD-II over Bluetooth LE

The **OBD-II** tab talks to an ELM327-class Bluetooth LE adapter and shows live telemetry.

- **Scan and connect.** `CoreBluetoothTransport` scans for peripherals whose name contains `ELM327`,
  `OBD` or `V-Link`/`VLINK`, or that advertise the `FFE0` service. It connects, discovers the
  `FFE0`/`FFE1` UART pair (falling back to `FFF0`/`FFF1`), enables notifications and writes commands
  with response. The last peripheral identifier and adapter name are stored in `UserDefaults`
  (`pekwaab.obd2.lastPeripheralIdentifier`, `pekwaab.obd2.lastAdapterName`) so **Reconnect last**
  works after an app restart; iOS can retrieve a known peripheral UUID without scanning.
- **Command layer.** `Elm327Client` is an actor: `connect()` opens the link and sends `ATZ`, `ATE0`,
  `ATL0`, `ATSP0`. Every command has a 2-second deadline and commands are serialized, so the 1-second
  gauge poll and a DTC read can never overlap on the UART.
- **Live values.** Speed (`010D`), RPM (`010C`), fuel level (`012F`), coolant (`0105`), voltage
  (standard `0142`, or the adapter's `ATRV` when the vehicle answers `NO DATA`) and high-voltage
  battery state of charge (`015B`, `A * 100 / 255`). A dash means the vehicle does not expose that
  PID; state of charge is best-effort because many EVs need manufacturer-specific PIDs.
- **Diagnostics.** **Read stored trouble codes** sends mode `03` and lists codes such as `P0133`.
  The parser also normalizes echo, `SEARCHING...`, `NO DATA`, `?`, lowercase/compact hex, a stray
  `>` prompt and numbered multi-frame lines.
- **Permissions.** `Info.plist` declares `NSBluetoothAlwaysUsageDescription`. There is **no**
  background Bluetooth mode: telemetry runs only while the app is open.
- **Tests.** The transport seam (`OBD2Transport`) is implemented by an in-memory fake in
  `Tests/PekwaabClientTests/OBD2Tests.swift`, so the parser and serialization are verified without
  Bluetooth hardware (`swift test`). The throttle and the telemetry request/response are covered in
  `Tests/PekwaabClientTests/TelemetryTests.swift` with a mocked `URLSession`.

### Server-side profile sync

When a state of charge is available, `OBD2State` sends `POST /v1/obd2/telemetry` with `soc_percent`
and, when read, `speed_kmh`, `rpm` and `voltage`. The call is fire-and-forget: it runs in its own task,
never blocks the 1-second gauge poll, and a failure is ignored so a slow or unreachable backend cannot
disturb the gauges. A successful response is the updated profile, which is also written to the
Vehicle tab and the offline `vehicle.json` cache.

`TelemetryThrottle` is a pure value type with the clock passed to `shouldSend(socPercent:at:)`:

- a sample without a state of charge is **never** sent;
- the first state of charge is sent immediately;
- afterwards a sample is sent at most once every 30 seconds, unless the state of charge moved by at
  least one percentage point since the last send, which is sent immediately;
- the decision is recorded before the request, so a failed upload stays throttled instead of retrying
  on every poll.

The telemetry card shows **SoC synced 12:34** after a successful update. A `404` means the server has
no vehicle profile: it shows **server profile not configured** and stops telemetry requests until the
app restarts or the Vehicle tab saves a profile, at which point the next sample is allowed again.
Nothing is queued while offline.

### iOS caveat: BLE only, classic SPP needs MFi

CoreBluetooth has **no** SPP/RFCOMM API. A Bluetooth **LE** adapter (4.0+) works as described above.
A classic Bluetooth ELM327 dongle (Bluetooth 3.0 SPP) cannot be opened from an iPhone app: iOS only
exposes it through `ExternalAccessory` with an **MFi-certified** accessory, the vendor's protocol
string and the corresponding MFi entitlement (plus App Store review). Many inexpensive ELM327 clones
are SPP-only and therefore unusable on iPhone; check the adapter's BLE support before promising
telemetry. The iOS Simulator has no Bluetooth radio, so the screen can only be compiled there, not
exercised; use a physical iPhone for a live test.

## CarPlay

The app ships:

- `App/Pekwaab.entitlements` with `com.apple.developer.carplay-maps = true`.
- `App/Resources/Info.plist` scene configuration for `CPTemplateApplicationSceneSessionRoleApplication`
  pointing at `Pekwaab.CarPlaySceneDelegate`.
- `App/CarPlay/CarPlaySceneDelegate.swift` → `CPInterfaceController`.
- `App/CarPlay/CarPlayCoordinator.swift` → a `CPMapTemplate` root with Start/Stop and Report buttons,
  a **Route** button and map button, plus two `CPInformationTemplate` lists: the trip status (speed,
  distance, energy, hazards, queued reports, route summary) and the planned route (destination,
  distance, duration, ETA, charging stops with km/minutes/SoC, energy, SoC after and freshness). The
  route list is built from the shared `RoutePlanner` state, so a route restored from
  `Application Support/Pekwaab/route.json` is shown with a **Cached** label and timestamp. The map
  itself is system-rendered; there is no custom map drawing.

**The CarPlay entitlement requires Apple approval.** `com.apple.developer.carplay-maps` is a
restricted entitlement: request it from Apple for the CarPlay Maps category, and use a provisioning
profile that includes it (Xcode: Signing & Capabilities → add CarPlay). Without approval, signing the
app with the entitlement fails or CarPlay refuses the app. A **real iPhone connected to a CarPlay
head unit** (or an Apple-approved CarPlay test setup) is required to exercise the scene; the iOS
Simulator cannot display CarPlay templates. This repository can only prove the code compiles and that
the plist/entitlement wiring is present.

The CarPlay UI intentionally works while offline: speed comes from CoreLocation, cached trip state is
read from disk, a pothole report is queued with its idempotency key, and the status template shows the
queued count and "Offline — cached".

## Features in v0.0.1

1. **Drive:** start/stop CoreLocation tracking; large speed readout; altitude, distance and elevation
   gain; live energy estimate every ~10 s from the API; cached-estimate fallback; a dismissible
   proximity-hazard banner with localized speech, distance, ETA and a persisted mute.
2. **Route:** MapKit map with current position, route polyline and traffic annotations; debounced
   place search with `GET /v1/search`; route planning with `POST /v1/route`; turn-by-turn steps with
   localized labels, current-step highlighting and spoken guidance; energy/fuel, SoC after and
   charging stops from `/v1/trips/estimate` and `/v1/charging/plan`; cached route snapshot and clear
   action.
3. **Vehicle:** kind, battery capacity, reference consumption, fuel consumption, tank, mass, drag area
   and state of charge; GET/PUT against the backend; cached read-only when offline.
4. **Hazards:** nearby list within 2 km with confidence and vote counts; report any documented kind at
   the current position; confirm/deny; offline report queue.
5. **CarPlay:** start/stop, report pothole, live trip status, planned route summary and cached route
   when offline.
6. **OBD-II:** Bluetooth LE adapter scan/connect, saved-adapter reconnect, live speed/RPM/fuel/
   coolant/voltage/SoC and stored DTCs, with throttled server-side profile sync and an explicit
   BLE-only caveat.
7. **Settings:** language picker (System default + 8 languages, applied at runtime to the app and
   CarPlay), backend URL, connection test, queue retry/discard, offline cache and CarPlay notes.

## Known limitations / not verified here

- **CarPlay runtime** cannot be tested without Apple's entitlement approval and a real head unit.
- **Backend-provided error text** is shown as received (for example a 400 message from the charging
  service); the client only translates its own transport/decoding/OBD-II prefixes.
- **Translations were authored for this task** and are not professionally reviewed. Native-speaker
  proofreading is recommended before release; the catalog is the single place to change wording.
- **Backend integration** could not be exercised in this environment because no service was listening
  on `127.0.0.1:8080`; the client was verified with unit tests and mocked `URLSession` responses.
  The API contract used is `docs/API.md` plus the current axum service's idempotency handling and its
  `soc_after_percent` estimate field. The OBD-II telemetry request/404 path is covered with mocked
  responses only; no live adapter or server was available. The proximity-alert endpoint is likewise
  covered by mocked responses, not by a live service.
- **Simulator runtime** was not installed in this environment, so the app was built for
  `generic/platform=iOS Simulator`, not launched. No UI screenshot or live location test is
  available; the MapKit view, place search and traffic annotations are compile-verified only.
- **Routing quality** depends on the backend. Without `OSRM_URL` the routing service uses the
  straight-line demo provider (70 km/h), so the drawn polyline is not a road network. The app labels
  nothing as road-quality data; configure OSRM for real routes.
- **Turn-by-turn quality** is only as good as the backend's `steps[]`. When the routing provider
  returns no steps the tab lists none, Start guidance stays hidden and the route is still fully
  usable. The app assumes each `distance_m` is the length of that step (the distance until the next
  maneuver), and it does not reroute when the driver leaves the route.
- **Spoken guidance runs only while the Route tab is visible.** Leaving the tab, clearing or
  replacing the route stops speech and releases the audio session; there is no background guidance
  or CarPlay voice integration in v0.0.1, and no chime/ducking customization.
- **Speech runtime was not exercised here.** There was no Simulator runtime or audio device in this
  environment, so the app was compile-verified only. Prompt delivery, ducking, interruption behavior
  and voice availability for both guidance and proximity alerts should be checked on a device; if the
  selected language has no installed voice, the system falls back to a default voice while the text
  stays localized.
- **Announcement wording** is composed from localized maneuver labels plus the road name. The
  backend's free-form `instruction` is used only when the maneuver is `unknown`, so provider-specific
  phrasing such as "toward Centro" is not spoken.
- **Proximity alerts** are shown only while tracking and only on the Drive tab. The banner displays the
  nearest of the service's at-most-five alerts; the 60° cone, look-ahead and ETA rules are entirely
  server-side and are not reimplemented in Swift. There is no alert cache: if polls fail, the banner
  keeps its previous value rather than relabelling it as live.
- **Traffic data** in v0.0.1 comes from the backend's static demo provider (`source:
  "static-demo"`). The app shows the provider's `source` string; it does not merge providers.
- **Offline map tiles** are not cached by this app. The cached route line, destination marker and
  traffic annotations still render, but Apple's basemap can be blank until MapKit's own tile cache is
  warm; the Route tab does not download map areas.
- **Place search is online-only.** Only the planned route snapshot is persisted; a search made while
  offline fails with a message and leaves the cached route untouched.
- **CarPlay does not plan routes.** Planning happens in the phone UI (it needs the search field and
  map), and CarPlay shows the resulting route summary or the restored cached one.
- **Route thinning** uses a 1 s minimum timestamp spacing and widens it to the route duration on long
  routes so the estimate service's 90 m/s sanity check does not reject a 20+ km trip; the README
  explains the reasoning above.
- **Charging plans** are only produced for an electric vehicle profile; the charging service returns a
  400 error for combustion/hybrid profiles, which the Route tab shows as a note instead of failing the
  whole plan. `PlanOfflineCoverage` still has no HTTP endpoint, so the app caches the last plan rather
  than preloading a full offline corridor.
- **Code signing / entitlements** were disabled for the build (`CODE_SIGNING_ALLOWED=NO`). A device
  build needs your team, bundle ID, approved CarPlay profile and the entitlement-enabled App ID.
- **Background tracking** is not enabled in v0.0.1 (location is While Using the App). CarPlay use while
  the phone screen is off would need background location mode and Always authorization, planned for a
  later version.
- **Offline vehicle edits and votes** are not queued; they require connectivity (reads and hazard
  reports do work offline).
- **No app icon or launch artwork** is included. SF Symbols are used throughout; add an AppIcon
  asset (unpaid/original artwork) before distribution.
- **OBD-II hardware was not available here.** The package parser/client and telemetry policy are
  covered by the fake transport and mocked HTTP responses, and the app builds for the Simulator, but
  no real adapter, vehicle or backend was exercised. The Simulator has no Bluetooth radio.
- **OBD-II protocol coverage** is the standard emissions set above. State of charge is attempted with
  the standard mode `01` PID `5B`, which many EVs do not answer; manufacturer-specific PIDs (mode
  `22`, CAN frames) are not implemented, and mode `03` layout is disambiguated by the response
  length; unusual adapters that pad or reshape DTC frames may need a client tweak.
- **OBD-II telemetry is not queued offline.** Samples are fire-and-forget and only sent while the
  adapter is connected and the app is open. A failed upload is ignored and the next throttled sample
  tries again. The "profile not configured" stop from a `404` is in memory only, so restarting the
  app makes one more attempt, as documented above.
- **No background BLE mode** is enabled. Connecting, polling and reconnecting stop when the app is
  suspended; background CoreBluetooth would need `UIBackgroundModes` (`bluetooth-central`) and a
  state-restoration identifier.
