# Pekwaab Android

Native Android client for [Pekwaab](../../README.md) v0.0.1: energy-aware trip tracking,
vehicle profile, community road hazards, voice interaction ("Conversar"), live Bluetooth OBD-II
telemetry and an Android Auto placeholder screen. Offline is a first-class mode.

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

Currently covered on the JVM:

* `VoiceCommandParserTest` — every spoken command, accents/case, word-boundary false positives,
  unknown phrases, custom keyword sets (12 tests).
* `GeoTest` — haversine distance, bbox query formatting, bbox padding (5 tests).
* `Elm327ClientTest` — ELM327 parsing with a fake transport: echo, `SEARCHING...`/`BUS INIT`,
  `NO DATA`, `?`, prompts, multi-line frames, CAN headers, packed replies, all six readings and DTC
  decoding (17 tests).
* `SerialCommandChannelTest` — one command at a time, FIFO order, timeout of a hung command and the
  channel still being usable afterwards (3 tests).

`VoiceCommandParser`, `Elm327Client` and `SerialCommandChannel` have no Android dependency on
purpose, so their behaviour is tested without a device, Bluetooth or the `SpeechRecognizer` API:
`Elm327Client` only talks to an `Obd2Transport`, and `BleObd2Transport` is a separate implementation
of that interface.

## Architecture

```
app/src/main/java/com/pekwaab/app/
├─ PekwaabApplication.kt        # Application + AppContainer (manual DI)
├─ MainActivity.kt              # Compose host
├─ data/
│  ├─ api/PekwaabApi.kt         # the only class that knows HTTP + JSON (OkHttp + kotlinx.serialization)
│  ├─ model/Models.kt           # API DTOs mirroring docs/API.md
│  ├─ local/                    # Room: cached vehicle, cached hazards, cached estimate, pending reports
│  ├─ repo/                     # VehicleRepository, HazardsRepository, TrackingRepository
│  ├─ obd2/                     # Bluetooth LE OBD-II: transport, ELM327 client, repository
│  ├─ sync/HazardSyncWorker.kt  # WorkManager flush of the offline queue
│  └─ ConnectivityMonitor.kt    # online/offline banner state
├─ util/                        # Geo helpers, permission helpers
├─ voice/                       # VoiceCommand, VoiceCommandParser, VoiceReplies, VoiceAssistant
├─ ui/                          # Compose screens (Dirigir, Veículo, Riscos, Conversar, OBD-II)
└─ car/                         # Car App Library: CarAppService, Session, placeholder Screen
```

The UI only talks to repositories; repositories are the only callers of `PekwaabApi`. Business
rules (energy, sync, coverage) stay in the Rust domain — the app does not recompute them.

### Offline behaviour

* **Vehicle profile** — every successful `GET/PUT /v1/vehicle` is cached in Room (`cached_vehicle`).
  When the API is unreachable the profile is loaded from the cache and the screen says
  "Perfil em cache de HH:mm".
* **Hazards** — `GET /v1/hazards` results are cached (`cached_hazard`) with the fetch timestamp; a
  failed refresh serves the cache and the list header says "Mostrando dados em cache de HH:mm".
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
  `cached_estimate` and shown with "Sem conexão: último cálculo em cache de HH:mm".
* **Android Auto** — the car screen reads the repositories, so it keeps showing GPS speed, the
  cached hazard count and the pending report count without connectivity.
* **Votes and profile writes** are online-only in v0.0.1 and surface a clear error when offline.

### Voice commands ("Conversar")

Push-to-talk: hold the big button, `SpeechRecognizer` (pt-BR) transcribes, `VoiceCommandParser`
decides, the action runs and `TextToSpeech` answers. Recognized commands:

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
coolant temperature, battery voltage and stored trouble codes (DTCs). All new UI copy is English
(the older screens are still inline pt-BR).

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

**Limitations**

* **EV state of charge is not a standard OBD-II PID.** There is no generic way to read a traction
  battery percentage over OBD-II; the fuel PID (`01 2F`) reports the tank level on combustion cars
  and is usually unsupported on EVs, where the field stays "—". Manufacturer-specific modes are out
  of scope for v0.0.1.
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
The screen uses `MapWithContentTemplate` with a `ListTemplate` content: speed, nearby hazards
(with cache timestamp), queued reports and connection state.

Test it with the Android Auto Desktop Head Unit:

```bash
adb forward tcp:5277 tcp:5277
$ANDROID_HOME/extras/google/auto/desktop-head-unit
```

`HostValidator.ALLOW_ALL_HOSTS_VALIDATOR` is used for v0.0.1 (unpublished app); replace it with an
allow-list before any Play Store release.

## What is stubbed in v0.0.1

* **Map**: there is no map renderer or map SDK. The car screen is a `MapWithContentTemplate`
  placeholder (host-drawn map area, no `SurfaceCallback`); the phone UI is list/measurement based.
  No route bbox is available yet, so the "route" box is the recorded trip box; a future routing
  feature should call the domain's `PlanOfflineCoverage` and pass its result to
  `HazardsRepository.refreshForBox`.
* **Tracking lifetime**: location updates run while the app process is alive; there is no foreground
  service in v0.0.1, so Android may stop them in the background.
* **Hazard votes and profile saves** require connectivity; they are not queued.
* **Charging stations and fuel planning**: not implemented (not part of the v0.0.1 feature set).
  OBD-II covers the standard PIDs listed above only; EV battery SoC is not one of them.
* **Authentication**: none, matching the API contract. Cleartext HTTP is enabled
  (`android:usesCleartextTraffic="true"`) for local development; use HTTPS for any real deployment.
* **Localization**: older UI strings are pt-BR and inline; the OBD-II screen is English and inline.
  Move everything to `res/values/strings.xml` before 1.0.
* **Launcher icon**: simple vector placeholder, no paid assets.
