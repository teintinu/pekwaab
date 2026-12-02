# Pekwaab Android

Native Android client for [Pekwaab](../../README.md) v0.0.1: energy-aware trip tracking,
vehicle profile, community road hazards, voice interaction ("Conversar"), live Bluetooth OBD-II
telemetry, route planning with place search, traffic, proximity hazard alerts and turn-by-turn voice
guidance, a real OpenStreetMap map with downloadable offline tiles, and an Android Auto screen.
Offline is a first-class mode.

## Requirements

| Tool | Version |
|---|---|
| JDK | 21 (Temurin tested) |
| Gradle | 9.8.2 (wrapper included) |
| Android Gradle Plugin | 9.4.1 (built-in Kotlin) |
| Kotlin | 2.2.10 |
| compileSdk / targetSdk | 36 |
| build-tools | 36.0.0 |
| minSdk | 26 |
| osmdroid | 6.1.20 |

The backend runs at `http://127.0.0.1:8080` on the host. The app talks to a **BuildConfig field**,
`API_BASE_URL`, whose default is `http://10.0.2.2:8080` (the emulator alias for the host loopback):

```kotlin
buildConfigField("String", "API_BASE_URL", "\"$apiBaseUrl\"")
```

## Build

```bash
export JAVA_HOME=/path/to/jdk/Contents/Home
export ANDROID_HOME=/path/to/android-sdk
export GRADLE_USER_HOME=/path/to/gradle-home   # optional, keeps downloads out of ~/.gradle

cd android
./gradlew :app:assembleDebug
```

The APK is written to `app/build/outputs/apk/debug/app-debug.apk`.

If the sandbox does not allow writing `~/.android` (AGP analytics/prefs), point `ANDROID_USER_HOME`
at a writable directory, e.g. `export ANDROID_USER_HOME=/tmp/pekwaab-android-home`.

### Backend URL override

```bash
# physical device on the same LAN
./gradlew :app:assembleDebug -Ppekwaab.apiBaseUrl=http://192.168.0.10:8080
```

The URL is compiled into `BuildConfig.API_BASE_URL`, so rebuild after changing it.

## Install

```bash
adb install -r app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n com.pekwaab.app/.MainActivity
```

The app requests location, microphone (only when you use "Conversar"), Bluetooth (only when you
open the OBD-II tab) and network access at runtime.

## Tests

```bash
./gradlew :app:testDebugUnitTest
```

Currently covered on the JVM (130 tests):

* `VoiceCommandParserTest` — every spoken command, accents/case, word-boundary false positives,
  unknown phrases, custom keyword sets (12 tests).
* `GeoTest` — haversine distance, bbox query formatting, bbox padding (5 tests).
* `Elm327ClientTest` — ELM327 parsing with a fake transport: echo, `SEARCHING...`/`BUS INIT`,
  `NO DATA`, `?`, prompts, multi-line frames, CAN headers, packed replies, all six readings and DTC
  decoding (17 tests).
* `SerialCommandChannelTest` — one command at a time, FIFO order, timeout of a hung command and the
  channel still being usable afterwards (3 tests).
* `Obd2TelemetryThrottleTest` — first sample, no state of charge, the 30 s cadence, a one-point SoC
  change (up and down), sub-point changes, `reset()` and non-finite values (8 tests).
* `TelemetrySyncTest` — the 404 latch and its clearing on a saved profile, throttle reset after a
  disconnect, offline samples, the request body, a manufacturer SoC override, missing SoC and a
  transient failure retried on the next interval (7 tests).
* `RouteGeometryTest` — thinning a polyline to at most 120 points, first/last vertex preservation,
  1 s sampling cadence, coincident vertices, altitude preservation, average speed, route bbox and the
  domain's 3 km corridor padding (9 tests).
* `ModelsTest` — `Route`, `Place`, `TrafficIncident`, `ChargingPlan` and `TripEstimate` JSON decoding,
  snake-case request bodies, unknown enum fallback via `coerceInputValues`, and the cached
  `RoutePlan` document round-trip (10 tests).
* `RouteStepParsingTest` — the optional `steps` array, every maneuver and modifier name, a step
  without `modifier`/`road_name`/totals, an unknown maneuver or modifier falling back to
  `unknown`/`null`, and a `RoutePlan` cache written before steps existed still decoding (8 tests).
* `RouteGuidanceTest` — travelled distance and step index along a straight and a corner polyline,
  the exact step boundary, start/step-change/300 m/arrival announcements each fired once, going back
  not replaying a step, off-route fixes announcing nothing, and routes without steps or geometry
  (14 tests).
* `RouteInstructionsTest` — the maneuver/modifier/road-name to `strings.xml` mapping, roadless
  variants, blank road names, the approach sentence and the distinct modifier resources (10 tests).
* `MapTilesTest` — polyline bbox, Web Mercator tile indices and clamping, per-zoom tile counts, and
  whole-zoom download planning under the 2,000-tile cap (13 tests).
* `HazardAlertTrackerTest` — nearest alert announced first, one announcement per hazard id, the next
  new hazard after the nearest was spoken, muting not consuming an id, no alerts, and `reset()` for a
  new tracking session (6 tests).
* `HazardAlertParsingTest` — a full `GET /v1/alerts` payload, an empty array, a missing optional
  `eta_s`, and an unknown `kind` falling back to `hazard` (4 tests).
* `LocalizationTest` — every supported locale file exists, has exactly the base string/plural keys,
  no blank translations and unchanged format placeholders, and the locale config and language picker
  list the same eight languages (4 tests).

`VoiceCommandParser`, `Elm327Client` and `SerialCommandChannel` have no Android dependency on
purpose, so their behaviour is tested without a device, Bluetooth or the `SpeechRecognizer` API:
`Elm327Client` only talks to an `Obd2Transport`, and `BleObd2Transport` is a separate implementation
of that interface.

## Map and offline tiles

The **Map** tab is a real OpenStreetMap map rendered by
[osmdroid](https://github.com/osmdroid/osmdroid) 6.1.20 (`org.osmdroid:osmdroid-android`) inside a
Compose `AndroidView`. It is the first bottom-bar tab after **Route**.

* Tiles come from `TileSourceFactory.MAPNIK` and the attribution
  "© OpenStreetMap contributors" is always drawn over the map.
* `Configuration.getInstance().userAgentValue` is set to
  `Pekwaab/<versionName> (contact: pekwaab.com)` before the first `MapView` is created.
* Overlays: the current GPS fix or last tracked point, the last planned route polyline, its origin
  and destination markers, community hazards coloured by `HazardKind`, and traffic incidents
  coloured by severity (yellow → orange → red).
* Long-press the map to set a destination; the bottom panel then offers **Plan route to this
  point**, which feeds the shared `RouteViewModel` and opens the Route tab. The Route tab keeps its
  search/energy/charging panel unchanged.
* The camera (centre and zoom) is stored in the activity-scoped `MapViewModel`, so switching tabs
  restores the same view. The recenter button follows the live fix; tapping it while following stops
  following.

### Offline behaviour

The tile cache is a `SqlTileWriter` database in the app's private files directory
(`files/osmdroid/tiles/cache.db`), capped at **200 MB** (trimmed to 180 MB). The same writer instance
is shared by the map and the downloader, so a downloaded tile is immediately readable by the map.
Downloaded tiles have no expiry; clear the app data to reclaim the space.

**Download** in the map panel fetches the route bbox padded by the domain's 3 km corridor, or the
current viewport when there is no route, at zooms **10–15** with a hard cap of **2,000 tiles**
(`MapTiles.planDownload`). The pure `MapTiles` helpers compute the bbox, tile ranges, the exact
demand and the capped plan. Zooms are included whole, from overview to detail; if the next zoom
would exceed the cap, the plan stops and the UI warns that only overview zooms were cached, with a
separate **Download current area** action for a closer viewport. A bbox that does not even fit zoom
10 is refused rather than downloading an arbitrary corner. Progress and the cached tile count are
shown in the panel, and the action is disabled while offline.

A retry skips tiles already in the cache. If the server rejects some tiles, the panel reports the
failure count instead of claiming the area is ready; a download does not resume across process
death, but the tiles saved before it are kept.

When `ConnectivityMonitor` reports no connection, `MapView.setUseDataConnection(false)` stops all
network tile requests. Only cached tiles render; missing tiles use a neutral placeholder and the map
shows an "Offline — cached tiles only" badge with a note that blank areas were never downloaded. The
app never draws a live tile when offline.

### OpenStreetMap tile policy caveat

The public `tile.openstreetmap.org` servers are **not** a general-purpose bulk-download service.
`TileSourceFactory.MAPNIK` itself carries osmdroid's `FLAG_NO_BULK` policy, and the app's downloader
is a deliberate, bounded exception: one request at a time, 100 ms apart, a 2,000-tile ceiling and an
identifying User-Agent. That is still not a licence for repeated or large downloads, and the OSM
Foundation may rate-limit or block clients that abuse the service. Before shipping a real product,
point the tile source at your own tile server (or an offline tile pack/PMTiles pipeline) and follow
the [OSM tile usage policy](https://operations.osmfoundation.org/policies/tiles/), keep the
attribution visible, and do not remove the User-Agent. The 2,000-tile cap bounds this app's request,
not your legal or operational obligations.

## Release builds

Signing is opt-in; without the variables Gradle still produces an unsigned APK for smoke tests.

```bash
keytool -genkeypair -v -keystore "$HOME/.config/pekwaab/release.keystore" \
  -alias pekwaab -keyalg RSA -keysize 4096 -validity 10000
export PEKWAAB_KEYSTORE="$HOME/.config/pekwaab/release.keystore"
export PEKWAAB_KEYSTORE_PASSWORD=...
export PEKWAAB_KEY_ALIAS=pekwaab
export PEKWAAB_KEY_PASSWORD=...
scripts/build-android-release.sh
```

Keep the keystore and passwords out of the repository (they are personal signing material). The script
writes `app-release.apk` / `app-release.aab`; bump `versionCode`/`versionName` before publishing.

## Localization

English is the base language; the app ships complete translations for Português (`pt`), Español
(`es`), Français (`fr`), Deutsch (`de`), Nederlands (`nl`), Русский (`ru`) and 中文 (`zh`).
Every UI string lives in `app/src/main/res/values/strings.xml` and the other locales mirror that
file. Proper nouns (Pekwaab, Android Auto, CarPlay, OBD-II, OpenStreetMap) stay as-is.

### Where strings live

| Location | Content |
|---|---|
| `app/src/main/res/values/strings.xml` | English base: every string and plural |
| `app/src/main/res/values-<lang>/strings.xml` | Complete translation of the base file |
| `app/src/main/res/xml/locales_config.xml` | Languages exposed to the system per-app language settings (API 33+) |

`bundle { language { enableSplit = false } }` keeps every translation in the base APK, so the
in-app picker also works from a Play App Bundle without downloading a language split first.

Rules:

* Add or rename a string in the base file first, then in **every** locale file. A missing key or a
  changed placeholder fails `LocalizationTest`.
* Use positional placeholders (`%1$s`, `%2$d`) and let `Resources` format numbers and dates with
  the active locale; do not pre-format user-visible text in a ViewModel.
* Use `<plurals>` for counts (reports, GPS points, route points, charging stops and minutes) and
  include `one`/`other` (plus `few`/`many` where the language needs them, as Russian does).
* ViewModels and repositories expose `UiText` (`com.pekwaab.app.i18n.UiText`) instead of formatted
  strings, so a locale change re-renders existing state in the new language. Android Auto resolves
  the same resources through `carContext.resources`, so phone and car copy cannot drift.
* Proper nouns and the language-name array are marked `translatable="false"`.
* RTL is not supported and not needed: none of the shipped languages is right-to-left.

### Changing the language in the app

Open the settings action in the top bar (gear icon) and pick **System default** or one of the
eight languages. The selection is persisted and applied without reinstalling:

* **Android 13+ (API 33+)** — `android.app.LocaleManager.setApplicationLocales()` plus
  `android:localeConfig`; the platform recreates the activity and also offers the same list under
  *Settings → Apps → Pekwaab → Language*. The platform value is the source of truth, so a change
  made in system settings wins.
* **Android 8–12 (API 26–32)** — the tag is stored in the `pekwaab_locale` shared preferences and
  `MainActivity`, `PekwaabCarAppService` and `PekwaabApplication` wrap their base context with
  `createConfigurationContext`; `MainActivity` recreates itself after a change.
* **System default** clears the selection (`LocaleList.getEmptyLocaleList()` on API 33+, an empty
  preference below) and follows the device language.

`SpeechRecognizer` and `TextToSpeech` follow the same app locale, and the voice vocabulary
recognizes the command words in all eight languages.

### Adding a language

1. Copy `values/strings.xml` to `values-<tag>/strings.xml` and translate every entry.
2. Add the tag to `AppLocale.supportedTags` and the display name (in its own language) to
   `R.array.language_names`, keeping the same order.
3. Add `<locale android:name="<tag>" />` to `res/xml/locales_config.xml` in the same order.
4. Run `./gradlew :app:testDebugUnitTest`; `LocalizationTest` checks completeness and placeholders.

## Architecture

```
app/src/main/java/com/pekwaab/app/
├─ PekwaabApplication.kt        # Application + AppContainer (manual DI)
├─ MainActivity.kt              # Compose host
├─ data/
│  ├─ api/PekwaabApi.kt         # the only class that knows HTTP + JSON (OkHttp + kotlinx.serialization)
│  ├─ model/Models.kt           # API DTOs mirroring docs/API.md
│  ├─ model/RoutePlan.kt        # route + estimate + charging plan, persisted as one JSON document
│  ├─ map/                      # osmdroid config, 200 MB SqlTileWriter cache, capped tile downloader
│  ├─ local/                    # Room: cached vehicle/hazards/estimate/traffic/route plan, pending reports
│  ├─ repo/                     # Vehicle, Hazards, Tracking, Route, Traffic and Places repositories
│  ├─ obd2/                     # Bluetooth LE OBD-II: transport, ELM327 client, repository, telemetry sync
│  ├─ sync/HazardSyncWorker.kt  # WorkManager flush of the offline queue
│  └─ ConnectivityMonitor.kt    # online/offline banner state
├─ util/                        # Geo helpers, RouteGeometry (thinning/bbox), MapTiles (tile math/cap), permissions
├─ guidance/                    # RouteGuidance + HazardAlertTracker (pure), RouteInstructions (copy), GuidanceSpeaker (TTS)
├─ voice/                       # VoiceCommand, VoiceCommandParser, VoiceReplies, VoiceAssistant
├─ i18n/                        # AppLocale (language selection) and UiText (locale-aware text)
├─ ui/                          # Compose screens (Drive, Route, Map, Vehicle, Hazards, Talk, OBD-II)
└─ car/                         # Car App Library: CarAppService, Session, screen with route summary
```

The UI only talks to repositories; repositories are the only callers of `PekwaabApi`. Business
rules (energy, sync, coverage) stay in the Rust domain — the app does not recompute them.

### Offline behaviour

* **Vehicle profile** — every successful `GET/PUT /v1/vehicle` is cached in Room (`cached_vehicle`).
  When the API is unreachable the profile is loaded from the cache and the screen shows the
  cached-profile banner with its `HH:mm` timestamp.
* **Hazards** — `GET /v1/hazards` results are cached (`cached_hazard`) with the fetch timestamp; a
  failed refresh serves the cache and the list header shows a cached-data banner with the
  `HH:mm` timestamp.
  Preloading happens when tracking starts, then every 20 new GPS points, for the recorded trip
  bounding box padded by the domain's **3 km corridor** (falling back to a 2 km radius around the
  current position before two points exist).
* **Hazard reports** — a report always gets an `Idempotency-Key` UUID **at capture time** and is
  written to the `pending_hazard_report` queue first. The app then tries an immediate upload; if it
  fails, `HazardSyncWorker` (WorkManager, network constraint, exponential backoff) retries
  oldest-first. Success removes the row, failures increment `attempts`, and after
  `MAX_UPLOAD_ATTEMPTS = 5` a row is no longer retried automatically. The report request carries the
  key as the `Idempotency-Key` header.
* **Energy estimate** — never computed locally. On API failure the last estimate is read from
  `cached_estimate` and shown with an offline banner and the cache time.
* **Route plan** — a successful `POST /v1/route` (plus the estimate and charging plan derived from
  it) is stored as one JSON document in `cached_route_plan`. When the API fails the screen serves it
  with a **Cached** badge and the cache timestamp; "Clear route" deletes it.
* **Traffic** — `GET /v1/traffic` results are cached in `cached_traffic` with the fetch timestamp; a
  failed refresh serves the cache with a **Cached** badge. The cache holds the last successful list
  for one area, not per-area tiles. Planning a route also preloads traffic and hazards for the route
  bounding box padded by the domain's **3 km corridor**.
* **Android Auto** — the car screen reads the repositories, so it keeps showing GPS speed, the
  cached route summary, the cached hazard count and the pending report count without connectivity.
* **Votes and profile writes** are online-only in v0.0.1 and surface a clear error when offline.
* **Proximity hazard alerts** — while tracking, `GET /v1/alerts` is polled every 5 s with the heading
  derived from the last two fixes and the speed in m/s. The nearest answer feeds the dismissible
  Drive banner and the new hazard is announced once; the list is never cached, so offline, stopped,
  API-failing and TTS-failing sessions are silent instead of showing stale "ahead" data.

### Route planning, search and traffic ("Rota" tab)

The tab plans a route from the current GPS fix (falling back to central São Paulo when there is no
fix or the permission is denied) to a searched place or to manually typed coordinates.

* **Place search** — `GET /v1/search?q=&bbox=&limit=` runs 350 ms after the user stops typing, inside a
  50 km box around the origin and with up to 10 results. Each result shows its kind icon
  (fuel, charging, food, parking, …), name and address; picking one sets the destination. The manual
  latitude/longitude fields are validated against the WGS84 ranges before anything is sent.
* **Route** — `POST /v1/route` with two waypoints (`timestamp_ms = 0`) returns the geometry, distance,
  duration and the optional turn-by-turn `steps`. The screen shows distance, duration, average speed
  (`distance / duration × 3.6`), an ETA for a departure now and the directions list described below.
  This tab keeps a light Compose `Canvas` schematic; the **Map** tab described above draws the real
  osmdroid map.
* **Energy and charging** — the geometry is thinned to at most **120 points** sampled **1 s** apart
  (`RouteGeometry.thin`), and the same points go to `POST /v1/trips/estimate` (energy, fuel, SoC after,
  altitude gain) and `POST /v1/charging/plan` (station, km from the start, minutes and
  arrival→departure SoC per stop). The vehicle profile's `battery_soc_percent`, when known, is sent as
  `start_soc_percent`; without a profile the service default (80%) is used. A combustion profile gets
  the service's "charging planning requires an electric vehicle" message instead of stops.
* **Traffic** — `GET /v1/traffic?bbox=` lists incidents for the planned route's box padded by 3 km,
  or for a 5 km box around the current position when no route exists. Each row shows severity, kind,
  delay, age and data source; the refresh button re-fetches and the cache is used when the request
  fails.
* **Cache** — the plan (route + estimate + charging) is one JSON document in `cached_route_plan` and
  traffic rows live in `cached_traffic`. Both are labelled **Cached** with a timestamp; "Clear route"
  deletes the cached plan (traffic keeps its own cache and refresh).

### Turn-by-turn guidance

`POST /v1/route` returns `steps` in addition to the geometry (`docs/API.md`). The app models them as
`RouteStep` (`data/model/Models.kt`) with `maneuver` (`ManeuverKind`), optional `modifier`
(`TurnModifier`), optional `road_name` and the step `distance_m`/`duration_s`. Every field has a
default and the JSON parser coerces unknown enum names to those defaults, so a payload without
`steps`, without a `modifier` or without a `road_name` still decodes and an unfamiliar maneuver never
fails the route.

The **Route** tab shows a **Directions** card under the route summary:

* one row per step with a Material maneuver icon, the localized instruction and the step distance;
* the instruction is rebuilt from `maneuver` + `modifier` + `road_name` in the app language
  (`RouteInstructions`), never the provider's English sentence: every phrase is a `strings.xml` entry
  (`route_step_*`, `route_modifier_*`) in all eight locales, with a separate `*_roadless` variant so a
  missing road name does not leave a dangling preposition;
* the row of the step the driver is on is highlighted (primary container, bold, "Current step");
* **Start guidance** / **Stop guidance** buttons. Start requests the location permission when needed,
  starts a tracking session when none is running and speaks the instructions; Stop ends the session
  and the speech. Guidance also stops when the tab is left (`DisposableEffect`) and when the route is
  cleared (`RouteViewModel.clearRoute`).

`RouteGuidance` (`guidance/RouteGuidance.kt`) is plain Kotlin with no Android APIs and no clock:

* `progressAt(lat, lon)` projects the fix onto the route polyline (nearest segment, local
  equirectangular frame) and returns the travelled distance, the remaining distance, the current and
  next step index, the distance to the next step, whether the fix is more than **100 m** off route and
  whether the destination is within **25 m**;
* `update(lat, lon)` adds the announcement rules: the first step once at the start (`START`), every
  step once when it becomes current (`STEP_CHANGE`), every step once at most **300 m** ahead
  (`APPROACHING`), and the arrival once (`ARRIVAL`). The `arrive` step is never announced as a step
  change or a warning (the arrival covers it), an off-route fix announces nothing and consumes
  nothing, and a step already spoken is not spoken again if the driver doubles back. At most one event
  is emitted per fix; when two are due the more important one wins (arrival, step change, warning) and
  the other is emitted on the next fix, so nothing is dropped or repeated.

`GuidanceSpeaker` (`guidance/GuidanceSpeaker.kt`) wraps its own `TextToSpeech` engine — separate from
the one used by the "Talk" screen, so the manual voice commands keep working — and follows the app
locale. It never takes the app down: a missing engine, missing language data or a throwing vendor
engine is reported through `onUnavailable` and the screen shows "Voice guidance is unavailable on this
device", while the first instruction is queued until the engine finishes initializing. The screen
speaks a text only when the announcement id changes, so each instruction and the arrival are spoken
once.

### Proximity hazard alerts

The Drive tab watches `GET /v1/alerts?lat=&lon=&heading=&speed_mps=&lookahead_m=` while a tracking
session runs. The request carries the current fix, the heading derived from the last two fixes
(`Geo.initialBearingDegrees`, degrees clockwise from north) and the speed converted to m/s; the
look-ahead is the domain default, 800 m. Filtering by the 60° cone, distance, visibility and the
five-result cap stays in the backend domain — the app only calls the endpoint and renders what it
gets.

* Polling runs every **5 s** while tracking, and only when `ConnectivityMonitor` reports a network.
  There is no request and no error surface when the app is offline, not tracking, or the API fails:
  the last good banner is kept and the Drive screen shows no error message.
* The nearest alert is shown in a **dismissible banner** at the top of the Drive tab: hazard icon,
  localized kind label (`hazard_kind_*`, the same strings as the Hazards tab), distance and ETA
  (`eta_s` is optional, so a missing ETA simply drops that part of the line). Dismissing hides that
  hazard until a different id becomes nearest; stopping the session removes it.
* `HazardAlertTracker` (`guidance/HazardAlertTracker.kt`) is plain Kotlin with no Android APIs and no
  clock. It returns the nearest id not announced yet and records it, so each hazard is spoken once per
  tracking session; muting announces nothing and does not consume an id, and `reset()` clears the set
  when tracking stops. The backend already sorts nearest first, so the tracker never re-sorts.
* The new hazard is spoken through an app-scoped `HazardAlertAnnouncer` and its own
  `GuidanceSpeaker` engine in the app locale (the same engine contract as turn-by-turn guidance:
  queued until initialization, rebuilt when the language changes, silent on any TTS failure).
  Because the announcer lives in `AppContainer`, a hazard is still spoken while the driver is on
  another tab of the same tracking session. The "Mute hazard announcements" switch is persisted in
  `pekwaab_hazard_alerts` shared preferences and only silences speech: the visual banner keeps
  working.

### Voice commands ("Conversar")

Push-to-talk: hold the big button, `SpeechRecognizer` transcribes in the app language,
`VoiceCommandParser` decides, the action runs and `TextToSpeech` answers in the same language.
The vocabulary covers pothole/accident/flooding/start/stop/status in all eight app languages
(the examples below are Portuguese):

| Intent | Examples |
|---|---|
| Report pothole | "buraco", "burado", "cratera" |
| Report accident | "acidente", "batida", "colisão" |
| Report flooding | "alagamento", "alagada", "enchente", "inundação" |
| Start tracking | "iniciar", "começar", "iniciar viagem", "start" |
| Stop tracking | "parar", "encerrar", "finalizar", "stop" |
| Read status | "status", "como estou", "situação", "resumo" |


### Bluetooth OBD-II ("OBD-II" tab)

The tab talks to an ELM327-class **Bluetooth LE** adapter and shows live speed, RPM, fuel level,
coolant temperature, battery voltage and stored trouble codes (DTCs). All copy and permission
rationales are localized with the rest of the app.

**Supported adapters** — ELM327-compatible BLE dongles that expose the usual UART service:

* service `FFE0` with characteristic `FFE1` (most common), or service `FFF0` with `FFF1`;
* an advertised name containing `ELM`, `OBD` or `V-Link` (Vgate iCar Pro, V-Link, ...);
* the ELM327 AT command set and the standard PIDs `01 05`, `01 0C`, `01 0D`, `01 2F`, plus `AT RV`
  and mode `03` for DTCs.

Classic Bluetooth (SPP) dongles are **not** supported: this implementation uses
`BluetoothLeScanner`/`BluetoothGatt`, not `BluetoothSocket`.

**Permissions**

| Android | Requested at runtime | Why |
|---|---|---|
| 12+ (API 31+) | `BLUETOOTH_SCAN`, `BLUETOOTH_CONNECT` | scan for and talk to the adapter |
| 8–11 (API 26–30) | `ACCESS_FINE_LOCATION` | BLE scans require location below Android 12; `BLUETOOTH`/`BLUETOOTH_ADMIN` are install-time |

`BLUETOOTH_SCAN` is declared with `neverForLocation`; the app never derives location from scan
results. The screen requests the permissions when you press "Scan" or "Reconnect", and shows an
error card when they are denied or Bluetooth is off.

**How it works** (`data/obd2/`):

| File | Responsibility |
|---|---|
| `Obd2Transport.kt` | `Obd2Transport` interface (`connect`, `disconnect`, `command`, `state: Flow<LinkState>`), `LinkState`, `Obd2Exception` |
| `SerialCommandChannel.kt` | mutex + 2 s `withTimeout` per command; ELM327 clones are half duplex |
| `Elm327Client.kt` | `ATZ`/`ATE0`/`ATL0`/`ATSP0`, PID reads, `AT RV`, DTC decoding; strips echo, `SEARCHING...`, prompt, handles `NO DATA`/`?` |
| `BleObd2Transport.kt` | scan (name or `FFE0`/`FFF0` service), GATT connect, `FFE1`/`FFF1` discovery, notifications, serialized writes |
| `Obd2Repository.kt` | owns the link, polls every second, keeps the last DTC list, persists the last adapter |

The last adapter address/name is stored in `SharedPreferences` (`obd2`), so the screen offers
"Reconnect" after a restart; there is no need for a DataStore dependency for two values. While the
adapter is connected, the Drive screen prefers the OBD speed over GPS speed and labels the source.

**Server-side profile sync** (`TelemetrySync`)

While the adapter is connected, every polled sample is considered for
`POST /v1/obd2/telemetry` (`docs/API.md`). The upload is fire-and-forget on a background dispatcher,
so the one-second polling loop never waits for HTTP; there is no offline queue and a failed request
is logged and ignored.

| Rule | Behaviour |
|---|---|
| Cadence | `Obd2TelemetryThrottle` sends at most once every **30 s**, or immediately when the state of charge moved by **1 percentage point or more** since the last accepted sample. A sample without a state of charge is never sent. |
| Disconnect | The throttle resets when the adapter disconnects, so the first reading after "Reconnect" is uploaded immediately. |
| Body | `soc_percent` always; `speed_kmh`, `rpm` and `voltage` when the adapter reported them. Unavailable gauges are omitted from the JSON, not sent as `null`. |
| SoC source | Still not a standard OBD-II PID. The app uploads the profile's last `battery_soc_percent` (local cache first, then `GET /v1/vehicle` when the cache is empty); a sample's own `soc_percent` wins if a manufacturer PID ever fills it. Without a profile SoC nothing is uploaded. |
| 404 | Treated as **not configured**: the backend has no vehicle profile. Uploads stop until the app restarts or a profile is saved; `VehicleViewModel` notifies the sync after a successful `PUT /v1/vehicle`. |
| Screen | The OBD-II "Live data" card shows `SoC synced HH:mm` after an accepted upload, `not configured` after a 404, and `SoC not synced yet` before the first upload. |
| Failures | Logged through the injected logger and ignored (best effort); the next sample after the throttle interval tries again. |

`Obd2TelemetryThrottle` is pure and takes the clock as a parameter, and `TelemetrySync` depends on
the `Obd2TelemetryApi` seam, so both are unit tested on the JVM with a fake clock, endpoint and
repository state.

**Limitations**

* **EV state of charge is not a standard OBD-II PID.** There is no generic way to read a traction
  battery percentage over OBD-II; the fuel PID (`01 2F`) reports the tank level on combustion cars
  and is usually unsupported on EVs, where the field stays "—". Manufacturer-specific modes are out
  of scope for v0.0.1. The server sync therefore uploads the saved profile's state of charge with
  the standard readings; with no saved SoC it does not upload.
* Commands time out after **2 s** (`SerialCommandChannel.DEFAULT_TIMEOUT_MS`). `ATZ` on slow clones
  can occasionally exceed that; the client then reports a clear timeout and the user can reconnect.
* A response ends at the ELM327 `>` prompt. A clone that never sends the prompt times out on every
  command; the app surfaces that as an error instead of hanging.
* Live values are polled every second and DTCs roughly every 20 s. Polling stops after three
  consecutive command failures and the screen offers Reconnect.
* PID support varies by vehicle: unsupported PIDs show "—" instead of failing the whole session.
* The app is read-only: it reads DTCs and never clears them, and it does not send arbitrary
  diagnostic or coding commands.
* Polling runs while the app process is alive (same limitation as GPS tracking): there is no
  foreground service yet, so Android may stop it in the background.
* Scanning is unfiltered for 8 s and matches on the advertised name or service UUID. Some clones
  advertise neither before pairing; if no adapter is found, pair it in Android settings and retry.

### Android Auto

The manifest declares a navigation-category `CarAppService` with
`androidx.car.app.NAVIGATION_TEMPLATES` and `androidx.car.app.ACCESS_SURFACE` permissions,
`automotive_app_desc.xml` (`<uses name="template" />`) and `androidx.car.app.minCarApiLevel = 7`.
The screen uses `MapWithContentTemplate` with a `ListTemplate` content: speed, the planned route
summary (destination, km, ETA and number of charging stops — read from the cached plan when offline),
nearby hazards (with cache timestamp), queued reports and connection state.

Test it with the Android Auto Desktop Head Unit:

```bash
adb forward tcp:5277 tcp:5277
$ANDROID_HOME/extras/google/auto/desktop-head-unit
```

`HostValidator.ALLOW_ALL_HOSTS_VALIDATOR` is used for v0.0.1 (unpublished app); replace it with an
allow-list before any Play Store release.

## What is stubbed in v0.0.1

* **Map**: there is no map renderer or map SDK. The Route tab draws the polyline as a plain Compose
  `Canvas` schematic (no tiles, no pan/zoom); the car screen is still a `MapWithContentTemplate`
  placeholder (host-drawn map area, no `SurfaceCallback`).
* **Routing provider quality**: the gateway proxies `POST /v1/route` to the routing service, which
  uses the straight-line demo provider (70 km/h, synthetic geometry) unless `OSRM_URL` is set. The app
  does not assume road-network quality; distances/durations are whatever the service returns.
* **Estimate fidelity**: the route geometry is thinned with 1 s timestamps as required by the API
  contract, so `POST /v1/trips/estimate` sees a synthetic sampling cadence; its `duration_s` and
  `average_speed_kmh` are therefore not shown. The screen shows energy, fuel, SoC after and altitude
  gain, and takes distance/duration/average speed from `POST /v1/route`. The demo route carries
  `altitude_m = null`, so its energy estimate is flat-road only (the domain zeroes the grade term).
* **Offline coverage**: caching hazards/traffic for the route box plus the 3 km corridor happens after
  a successful route, not before it; `PlanOfflineCoverage` is not called directly by the app. The
  domain's rule is mirrored with the same 3 km padding.
* **Traffic age/ETA** are computed from the device clock. Expired incidents are filtered by the
  traffic service, so the app does not re-filter them; a cached list can contain incidents that
  expired while offline, and the age keeps increasing.
* **Database**: schema version 2 adds `cached_route_plan` and `cached_traffic` with
  `fallbackToDestructiveMigration`; upgrading from v1 drops the old caches (they are re-fetched).
* **Tracking lifetime**: location updates run while the app process is alive; there is no foreground
  service in v0.0.1, so Android may stop them in the background.
* **Hazard votes and profile saves** require connectivity; they are not queued.
* **Charging planning** needs an electric profile saved on the backend (`PUT /v1/vehicle`) and at
  least two route points; with a combustion profile the charging card shows the service error. The
  plan is greedy (farthest reachable station) and comes from the domain, not the app. OBD-II still
  covers the standard PIDs listed above only; EV battery SoC is not one of them, so the telemetry
  sync uploads the profile's saved SoC.
* **Authentication**: none, matching the API contract. Cleartext HTTP is enabled
  (`android:usesCleartextTraffic="true"`) for local development; use HTTPS for any real deployment.
* **Localization**: UI strings live in `res/values*/strings.xml` and the language selector applies
  them without a reinstall; see [Localization](#localization). Technical diagnostics coming from
  the HTTP and Bluetooth layers (for example an API status or a GATT failure) are still passed
  through as the backend/stack wrote them.
* **Search results are not cached**: only the chosen destination is kept, as part of the cached plan.
* **Voice guidance** needs a stream of GPS fixes: it reads the tracking repository (and starts a
  session when none is running), so it is only as live as the location updates, and it announces on
  fixes rather than on a timer. The warning is a fixed phrase at ~300 m with no distance countdown,
  the projection is a nearest-segment search that cannot tell an out-and-back apart, and there is no
  rerouting, lane guidance, street-name inflection or background guidance (still no foreground
  service). `TextToSpeech` output is not covered by the JVM tests; the pure `RouteGuidance` maths and
  the copy mapping are.
* **Proximity alerts** are only as fresh as the last 5 s poll and only run while the app process is
  tracking (no foreground service yet). They are not cached, and neither the banner nor the speech
  is covered by the JVM tests; `HazardAlertTracker` and the `HazardAlert` decoding are.
* **Launcher icon**: simple vector placeholder, no paid assets.
