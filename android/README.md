# Pekwaab Android

Native Android client for [Pekwaab](../../README.md) v0.0.1: energy-aware trip tracking,
vehicle profile, community road hazards, voice interaction ("Conversar") and an Android Auto
placeholder screen. Offline is a first-class mode.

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

The app requests location, microphone (only when you use "Conversar") and network access at runtime.

## Tests

```bash
./gradlew :app:testDebugUnitTest
```

Currently covered on the JVM:

* `VoiceCommandParserTest` — every spoken command, accents/case, word-boundary false positives,
  unknown phrases, custom keyword sets (12 tests).
* `GeoTest` — haversine distance, bbox query formatting, bbox padding (5 tests).

The parser (`voice/VoiceCommandParser.kt`) has no Android dependency on purpose, so the voice
behaviour is tested without a device or the `SpeechRecognizer` API.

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
│  ├─ sync/HazardSyncWorker.kt  # WorkManager flush of the offline queue
│  └─ ConnectivityMonitor.kt    # online/offline banner state
├─ util/                        # Geo helpers, permission helpers
├─ voice/                       # VoiceCommand, VoiceCommandParser, VoiceReplies, VoiceAssistant
├─ ui/                          # Compose screens (Dirigir, Veículo, Riscos, Conversar)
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
* **Charging stations, OBD-II, fuel planning**: not implemented (not part of the v0.0.1 feature set).
* **Authentication**: none, matching the API contract. Cleartext HTTP is enabled
  (`android:usesCleartextTraffic="true"`) for local development; use HTTPS for any real deployment.
* **Localization**: UI strings are pt-BR and inline; move them to `res/values/strings.xml` before 1.0.
* **Launcher icon**: simple vector placeholder, no paid assets.
