# Pekwaab frontend architecture

Status: **draft for owner approval** — 2026-12-03.
Owner decisions: D2 (Marco 1 plus POI layers and Settings), D3 (Bun workspace, native packages per
platform, business-named UI actions, fake-adapter domain tests), D5 (spec + fixtures), D7 (MapLibre GL),
D8 (self-hosted PostGIS POIs), D9 (requirements prototype + Playwright).
Depends on: [SYSTEM.md](SYSTEM.md). Data shapes: [DATA.md](DATA.md). Parity: [CROSS_PLATFORM.md](CROSS_PLATFORM.md).

This document covers the PWA. Android and iOS reuse the same *shape* — domain, ui-domain, UI adapters —
in Kotlin and Swift, with their own platform adapters; they share the contract, not the code.

## 1. Scope

The PWA is a Bun workspace. The browser is a detail behind ports: the UI can be rendered, driven and
measured with fakes, without a browser, a network, a clock or a user.

Three separations drive the whole document:

1. **Domain vs UI state.** Business rules (units, hazards, queue, forecasts) live in
   `packages/domain`. Presentation state (which sheet is open, scroll position, focus, animation) lives
   in `packages/ui-domain`. Neither imports React.
2. **UI state vs rendering.** `ui-domain` produces view models and commands. `ui-web` renders them.
   A component never computes a business result.
3. **Rendering vs the browser.** Every browser capability sits behind a UI port with a fake. `click`
   exists only inside `ui-web`; the domain only knows `StartNavigation`, `SelectDestination`,
   `SetPoiVisibility`.

## 2. Bun workspace

```text
package.json                 workspaces: ["packages/*", "apps/*"], scripts
bunfig.toml                  install/test config
tsconfig.base.json           strict, noUncheckedIndexedAccess, exactOptionalPropertyTypes
packages/
├─ domain/                   @pekwaab/domain        business models, use cases, ports (no DOM)
├─ adapters-fake/            @pekwaab/adapters-fake deterministic fakes + contract suites
├─ adapters-web/             @pekwaab/adapters-web  browser implementations of domain ports
├─ ui-domain/                @pekwaab/ui-domain     UI state machines, controllers, view models, UI ports
└─ ui-web/                   @pekwaab/ui-web        React components, web UI adapters, i18n, tokens
apps/
└─ web/                      @pekwaab/web           PWA shell: wiring, routing, service worker, manifest
```

### 2.1 Package graph

```text
                 apps/web   (wiring: the only place that knows concrete adapters)
                     │
     ┌───────────────┼─────────────────┬──────────────────┐
     ▼               ▼                 ▼                  ▼
  ui-web          ui-domain       adapters-web      adapters-fake (tests, demo)
     │               │                 │                  │
     └────► ui-domain│                 │                  │
                     └─────────────────┴──────────────────┘
                                       ▼
                                    domain
```

Dependencies point inward and never sideways: `ui-web` knows `ui-domain`, never `adapters-web`;
adapters know `domain`, never `ui-domain`; `domain` knows nothing from the workspace.

| Package | May import | Must not import |
|---|---|---|
| `domain` | nothing from the workspace | React, DOM/Node types, fetch, storage, `Date`, `Math.random`, any adapter |
| `adapters-fake` | `domain` | React, ui packages |
| `adapters-web` | `domain` | React, ui-domain, ui-web |
| `ui-domain` | `domain` | React, DOM, adapters-web, adapters-fake |
| `ui-web` | `ui-domain`, `domain` (types only) | adapter implementations at import time; ports arrive through React context |
| `apps/web` | all of the above | another app |

`apps/web` is the only place that names concrete adapters. That is the PWA's composition root, and it
is why every screen stays testable with fakes.

### 2.2 Enforcement

- `packages/domain/tsconfig.json` sets `"lib": ["ES2022"]` — no `DOM`, no `@types/node`. Using
  `window`, `document`, `fetch` or `crypto` becomes a type error.
- ESLint `no-restricted-globals` and `no-restricted-imports` ban `Date`, `Math.random`, `localStorage`,
  `console`, `fetch`, React and cross-package imports outside the table above.
- `dependency-cruiser` (or an equivalent Bun check) asserts the package graph; a new edge fails
  `bun run lint`.
- A test that needs a real port implementation instead of a fake is rejected in review.

## 3. The TypeScript domain

### 3.1 Contents

```text
packages/domain/src/
├─ model/          entities and value objects: vehicle, station, route, hazard, place,
│                  forecast, settings, money, units, geo, time, ids
├─ use_case/       VerbNoun, one operation each
├─ policy/         pure functions shared by use cases (ttl, dedupe, cone, corridor, rounding)
├─ port/           interfaces with doc comments + Result types
└─ result.ts       Result<T, DomainError>
```

Rules:

- No `class` inheritance for entities. `readonly` interfaces plus constructor functions
  (`makeVehicle(input): Result<Vehicle, ValidationError>`) that enforce invariants.
- `Result<T, E>` for expected failure; no `throw` for validation, missing data or provider failure.
  `throw` is reserved for programmer error and is never caught to recover.
- Canonical SI only: meters, seconds, m/s, kWh, liters, kg, degrees, milliseconds. Money is
  `{ amountMinor: number; currency: CurrencyCode }` with integer minor units.
- No formatted strings. A domain value never contains "12 min", "R$ 0,84" or "km". Formatting is a UI
  concern and localized copy lives in catalogs.
- No ambient time, randomness or I/O: `Clock`, `IdGenerator` and the provider ports supply them.
- `readonly` everywhere; a use case returns new values instead of mutating arguments.

### 3.2 Domain ports

Same list as the server where the rule is shared, plus client-only capabilities:

| Port | Methods | Implemented by |
|---|---|---|
| `ApiTransport` | `send(ApiRequest): Promise<ApiResponse>` | `adapters-web/http` (the only place `fetch` exists) |
| `Clock` | `nowMs()` | `adapters-web` or fake |
| `IdGenerator` | `newId()`, `newIdempotencyKey()` | `adapters-web/crypto` or fake |
| `StorageStore` | typed get/put/list/delete per store | `adapters-web/indexeddb` or fake |
| `ConnectivityProbe` | `isOnline()`, `connectionQuality()` | `adapters-web/network` or fake |
| `RoutingSource` | `route(request)` | server API or fake |
| `HazardSource` | `listInBox(bbox)`, `report(report, key)` | server API or fake |
| `PlaceSource` | `search(query, bbox, limit)` | server API or fake |
| `StationSource` | `chargingInBox(bbox)`, `fuelInBox(bbox)` | server API or fake |
| `ForecastSource` | `forecast(request)` | server API or fake |
| `TileSource` | `urlFor(z, x, y)` | tile origin or fake |

`ApiTransport` is the boundary that keeps HTTP out of use cases even though several adapters speak HTTP.
Each remote adapter builds its request DTO, calls the transport and maps the response — including errors
— into domain values or `DomainError`.

## 4. The UI-state domain

`packages/ui-domain` decides *what the driver is looking at and what can happen next*. It contains no
business rule and no rendering.

```text
packages/ui-domain/src/
├─ screen/         one controller per screen or overlay (see §4.2)
├─ state/          state machines: Idle · ChoosingDestination · ReviewingRoute ·
│                  Navigating · Arrived · Offline · PermissionBlocked
├─ view_model/     pure data the UI renders (properties = inputs or displayed values)
├─ command/        business-named commands exposed to the UI (§5)
├─ port/           the UI ports of §6 (window, map, audio, …)
└─ format/         DisplayValue construction: number + unit key + decimals + sign
```

### 4.1 Rules

- A controller receives its domain use cases and UI ports through its constructor; it never imports an
  adapter or a browser global.
- State transitions are explicit functions: `reduce(state, event) -> [nextState, effects]`. Effects are
  UI port calls, executed by the controller after the state is committed.
- A view model is pure data. Every property is either an input (something the adapter told us) or a
  displayed value (something computed for display). No React element, no callback in a view model;
  callbacks live in the command object.
- Display values are structured, not strings:
  `{ kind: "number", value: 12, unitKey: "unit.minute", decimals: 0 }`. `ui-web` renders them with
  `Intl` and the active locale.

### 4.2 Controllers and their commands

| Controller | Business-named commands | Domain use cases it calls |
|---|---|---|
| `DrivingSurfaceController` | `recenterOnVehicle`, `setPoiVisibility`, `setMapTheme`, `openDestinationSearch` | `SetPoiVisibility`, `SetMapTheme` |
| `DestinationSearchController` | `searchDestinations`, `selectDestination`, `selectSavedPlace`, `startVoiceSearch` | `SearchPlaces`, `SelectDestination` |
| `RoutePreviewController` | `previewRoute`, `selectAlternative`, `setStopOrder`, `addStop`, `startNavigation` | `PreviewRoute`, `SelectAlternative`, `ReorderStops`, `StartNavigation` |
| `GuidanceController` | `endNavigation`, `reportHazard`, `confirmHazard`, `dismissHazardAlert`, `muteVoice`, `recalculate` | `EndNavigation`, `ReportHazard`, `ConfirmHazard`, `DismissHazardAlert`, `MuteVoice`, `RecalculateRoute` |
| `SettingsController` | `setVehicle`, `removeVehicle`, `setUnitSystem`, `setReferenceCurrency`, `setExchangeRate`, `setOfflineCorridor`, `setLanguage` | `SetVehicle`, `RemoveVehicle`, `SetUnitSystem`, `SetReferenceCurrency`, `SetExchangeRate`, `SetOfflineCorridor`, `SetLanguage` |
| `OfflineController` | `planOfflineCoverage`, `downloadCoverage`, `removeCoverage`, `retryPendingReports` | `PlanOfflineCoverage`, `DownloadCoverage`, `RemoveCoverage`, `SyncOfflineReports` |

Notice the words: no `openModal`, `closeSheet`, `toggle`, `showPopup`. "Open the destination search" is
a navigation action, so it is `openDestinationSearch` — an adapter-facing UI action, not a domain rule.
Everything that changes business state uses a business verb.

## 5. The UI adapter model

The owner's rule, made precise:

- **Properties are inputs or displayed values.** `MapPort.camera` is what the map must display;
  `WindowPort.safeAreaInsetsPx` is an input the layout must respect; `AudioPort.isMuted` is a displayed
  state.
- **Methods are UI actions.** A tap, a swipe, a drag, a voice command, a platform gesture. The adapter
  performs the platform action or emits the UI-level event.
- **Ports reference each other by property, never by import.** `CarSurfacePort.driverDistractionRules`
  is derived from the surface; `MapPort.theme` is set from settings by `ui-domain`. No adapter imports
  another adapter's implementation; the composition root wires them.
- **Input events are translated into business use cases by `ui-domain`**, never by the adapter and never
  by a component.

### 5.1 Naming by layer

| Layer | Vocabulary | Example |
|---|---|---|
| DOM event handler (`ui-web` component) | DOM terms | `onClick`, `onPointerDown`, `onKeyDown` |
| UI adapter method (`ui-web` / platform) | UI action terms | `followVehicle()`, `vibrate()`, `enterFullscreen()` |
| UI port input event | platform term, past tense | `mapLongPressed`, `transcriptReceived` |
| UI-domain command | business term | `startNavigation()`, `selectDestination()` |
| Domain use case | business term | `StartNavigation`, `SelectDestination` |
| Domain port | business term + units | `RoutingSource.route()` |

The word `click` may appear in `ui-web` handlers and nowhere else. `tap`, `swipe`, `modal`, `popup`,
`toast`, `sheet` are allowed in `ui-web` and `ui-domain` internals but never in `packages/domain`.

## 6. UI adapter matrix

Every row is a port in `packages/ui-domain/src/port/`, implemented twice (fake, real), covered by one
contract test that both implementations run.

| # | Port | Properties (inputs / displayed values) | Methods (UI actions) | Inputs translated to a use case | Fake | Real (web) |
|---|---|---|---|---|---|---|
| 1 | `WindowPort` | `viewportWidthPx`, `viewportHeightPx`, `pixelRatio`, `safeAreaInsetsPx`, `orientation`, `isFullscreen`, `isStandalone` | `enterFullscreen()`, `exitFullscreen()`, `lockOrientation(o)`, `applySafeAreaInsets()` | `viewportChanged` → `ReflowDrivingSurface` | 390×844 @3, insets 0, standalone true | `window`, `visualViewport`, `screen.orientation`, CSS `env(safe-area-inset-*)` |
| 2 | `FocusVisibilityPort` | `isVisible`, `hasFocus`, `lastInteractionAtMs` | `requestFocus()` | `visibilityChanged` → `SuspendGuidance` / `ResumeGuidance`; `focusLost` → `PauseVoicePrompt` | always visible and focused | `document.visibilityState`, `focus`/`blur` |
| 3 | `LayoutKeyboardPort` | `keyboardInsetPx`, `isKeyboardOpen`, `safeAreaBottomPx`, `bottomSheetMaxHeightPx`, `oneHandReachMaxPx` | `dismissKeyboard()`, `scrollToAnchor(anchor)` | `insetsChanged` → `ReflowBottomSheet` | 0 inset, closed keyboard | `visualViewport` resize, `scrollIntoView` |
| 4 | `NavigationPort` | `currentSurface`, `historyDepth`, `canGoBack`, `pendingDeepLink` | `showSurface(surface)`, `goBack()`, `openExternalUrl(url)`, `replaceHistory(surface)` | `backRequested` → `LeaveSurface` / `ConfirmEndNavigation`; `deepLinkReceived` → `ResolveDeepLink` | in-memory stack | History API, URL, `pekwaab://` deep links |
| 5 | `AnimationPort` | `reducedMotion`, `transitionDurationMs`, `isTransitioning` | `playTransition(name, durationMs)`, `cancelTransition(name)`, `scrollTo(position, durationMs)` | `transitionFinished` → `AdvanceOverlayState` | instant (0 ms), records calls | CSS transitions, Web Animations API, `prefers-reduced-motion` |
| 6 | `ClockPort` | `nowMs`, `monotonicMs`, `timeZoneId`, `isSimulated` | `scheduleOnce(timerId, delayMs)`, `cancel(timerId)` | `timerFired` → `RecalculateRoute` / `DismissHazardAlert` / `ExpireCachedData` | manual `advance(ms)`, no wall clock | `Date.now`, `performance.now`, `setTimeout` |
| 7 | `IdPort` | — | `newId()`, `newIdempotencyKey()` | — (called by `ReportHazard`) | `fake-0001`, `fake-0002`, … | `crypto.randomUUID()` |
| 8 | `StoragePort` | `quotaBytes`, `usedBytes`, `isPersistent`, `availableStores` | `read(store, key)`, `write(store, key, value)`, `delete(store, key)`, `list(store)`, `clear(store)`, `requestPersistence()` | `storeFull` → `TrimCachedData` | in-memory `Map`, records I/O | IndexedDB; Cache Storage for tiles |
| 9 | `NetworkPort` | `isOnline`, `connectionKind`, `isDataSaver`, `isRoaming`, `measuredRttMs` | `probeConnectivity()` | `connectivityChanged` → `ReevaluateNetworkPolicy`, `ReevaluatePendingSync` | scripted online/offline/slow | `online`/`offline` events, Network Information API when present |
| 10 | `GeolocationPort` | `permissionState`, `lastFix` (lat/lon/accuracy/heading/speed/altitude/atMs), `isWatching`, `fixAgeMs` | `startWatching(accuracy)`, `stopWatching()`, `requestPermission()` | `fixReceived` → `UpdateDriverPosition`; `fixLost` → `MarkPositionStale` | scripted track at fixed cadence, fixed accuracy | `navigator.geolocation.watchPosition` |
| 11 | `PermissionPort` | `states` for location, notifications, microphone, camera, backgroundLocation, motion | `request(permission)`, `openAppSettings()` | `permissionChanged` → `ReevaluateCapability` | scripted grant/deny/prompt | Permissions API, platform prompts |
| 12 | `MapPort` | `camera` (center/zoom/bearing/tilt), `vehicleMarker`, `routeLine`, `stopMarkers`, `hazardMarkers`, `poiMarkers`, `trafficOverlay`, `layerVisibility`, `theme`, `isFollowingVehicle`, `tileSource` | `followVehicle()`, `fitRoute(bounds)`, `overviewRoute()`, `setCamera(camera)`, `setLayerVisibility(poiKind, visible)` | `mapLongPressed` → `SelectMapPoint`; `markerSelected` → `SelectPoi`; `cameraMoved` → `ExitFollowMode` | records camera and overlay calls; renders nothing | MapLibre GL (PMTiles) or Leaflet (raster), behind the same port |
| 13 | `AudioPort` + `SpeechPort` | `isMuted`, `volume`, `isDucked`, `isSpeaking`, `outputRoute`, `speechAvailable`, `speechLocale` | `playInstruction(key, args, leadDistanceM)`, `playAlert(key)`, `duckOtherAudio(percent)`, `stopAll()`, `startListening(vocabulary)`, `stopListening()` | `utteranceFinished` → `AdvanceVoicePromptQueue`; `transcriptReceived` → `ResolveVoiceDestination` | records utterances and dubbing | Web Audio / `HTMLAudioElement`; Web Speech where available |
| 14 | `HapticsPort` + `WakeLockPort` | `isSupported`, `isWakeLockHeld` | `vibrate(patternId)`, `holdWakeLock()`, `releaseWakeLock()` | `wakeLockReleased` → `SuspendGuidance` | records calls | `navigator.vibrate`, Screen Wake Lock API |
| 15 | `AutomationPort` | `mode` (real/simulated), `scenarioId`, `simulatedSpeedKmh`, `simulatedNowMs`, `isPaused`, `isFastForwardAvailable` | `advanceSimulatedTime(ms)`, `setSimulatedSpeed(kmh)`, `pause()`, `resume()`, `run()`, `reset()` | `scenarioFinished` → `CompleteSimulatedTrip` | deterministic scenario, no timers | alpha only: a visible simulator panel; never in beta/production |
| 16 | `TelemetryPort` | `connectionState`, `lastSample` (speedKmh, socPercent, rpm, voltage, atMs), `deviceName`, `supportedPids` | `connect(deviceId)`, `disconnect()`, `startStreaming(pids)` | `sampleReceived` → `ApplyTelemetrySample` | scripted OBD-II frames | Web Bluetooth where available; otherwise unavailable state |
| 17 | `CarSurfacePort` | `isConnected`, `surface` (androidAuto/carPlay/none), `template`, `driverDistractionRules`, `maxListItems` | `renderTemplate(template)`, `showAlertBanner(alert)`, `setVoiceActive(active)` | `templateActionSelected` → the mapped business use case | scripted template, records renders | not used on the PWA; the port exists so `ui-domain` is surface-agnostic |
| 18 | `LoggingPort` | `level`, `sessionId`, `sink` | `log(event)`, `flush()` | — | in-memory ring buffer + JSONL export | console in dev, batched OTLP/HTTP in alpha |
| 19 | `PoiSourcePort` | `layers`, `lastFetchedAt`, `isStale`, `coverageBbox` | `queryPois(bbox, zoom, layerIds)`, `clearCache(layerId)` | `poisChanged` → `RefreshPoiLayer`; `poiSelected` → `SelectPoi` | fixture set per layer with a fixed bbox; logs every query | Rust POI service -> self-hosted PostGIS (D8); IndexedDB cache for offline |

### 6.1 Contract tests

One test function per port, run by both implementations:

| Port | Contract test asserts |
|---|---|
| `WindowPort` | reported insets never cover the pinned driving zone; orientation lock is idempotent |
| `FocusVisibilityPort` | visibility changes are delivered exactly once and in order |
| `LayoutKeyboardPort` | keyboard inset is applied before the next layout read |
| `NavigationPort` | `showSurface` is reflected in `currentSurface`; back at depth 0 is a no-op that emits `backRequested` |
| `AnimationPort` | reduced motion yields duration 0; `transitionFinished` fires exactly once |
| `ClockPort` | timers fire only after `advance` (fake) or delay (real); cancel after fire is a no-op |
| `IdPort` | ids are unique within a session; idempotency keys are unique across restarts |
| `StoragePort` | write-then-read round-trips values; quota errors are typed, not thrown |
| `NetworkPort` | transitions are delivered once and carry the new kind |
| `GeolocationPort` | fixes carry all fields with units; permission denial is a state, not an exception |
| `PermissionPort` | denial is reportable and `openAppSettings` is available when denied permanently |
| `MapPort` | layer visibility is applied per layer and survives a camera change |
| `PoiSourcePort` | a bbox query returns only enabled layers; stale cache is flagged with its timestamp |
| `AudioPort` | only one instruction plays at a time; muting suppresses without dropping the queue |
| `HapticsPort` | patterns are recorded even when unsupported (the caller decides what to show) |
| `AutomationPort` | fast-forward stops at stop, destination or traffic control (ADR 0007) |
| `TelemetryPort` | an invalid sample is rejected with a typed error and does not mutate the last value |
| `CarSurfacePort` | templates never exceed `maxListItems`; alert banner is non-blocking |
| `LoggingPort` | every event is one JSON object with `ts`, `port`, `call`, `input`, `output`, `fake` |

## 7. Component rules

1. A component receives `viewModel` and `actions`. It renders; it never computes a business result.
2. No arithmetic on domain values in a component — no currency math, no unit conversion, no date math,
   no percentile, no ETA guess. Ask `ui-domain` for a `DisplayValue`.
3. No browser API in a component: no `fetch`, `navigator`, `window`, `document` (except through refs for
   map mounting), `localStorage`, `Date`, `Math.random`. These arrive as ports through context.
4. No user-facing string in source. Copy lives in `packages/ui-web/src/i18n/<locale>.json`; components
   use typed keys, and a missing key fails the build.
5. Accessibility: minimum 44×44 CSS px targets, visible focus, an accessible name on every interactive
   element, `aria-live` only for driving-relevant alerts, correct contrast in day and night tokens.
6. One-handed driving: one primary action per surface, primary action inside the reachable zone,
   destructive actions require a confirm, no typing while moving (voice or a list of recent places).
7. Day/night is a token swap. It never changes layout, spacing or information hierarchy.
8. Components are named after the product concept (`VehiclePicker`, `RoutePreviewSheet`,
   `HazardAlertBanner`). Reusable primitives live in `ui-web/src/primitives/` (`Button`, `Sheet`, `List`).
9. A component may render nothing, a skeleton, an empty state or an error state — all four are designed,
   not improvised. Offline and permission-denied are designed states, not fallbacks.
10. No component imports `adapters-web`. Ports come from `apps/web` through a typed context.

## 8. Fake logging

Every fake emits one JSON object per call so QA can compare the emulated run with the real-adapter run
of the same scenario.

```json
{"ts":"2026-12-03T13:00:00.000Z","session":"s1-car-mg4","port":"GeolocationPort","call":"watch",
 "input":{"accuracy":"high"},"output":{"fixCount":1},"fake":true,"adapter":"fake","seq":42}
```

Rules:

- `ts` comes from the `ClockPort` fake, so a frozen clock produces a stable log (byte-for-byte across
  runs when the scenario is the same).
- `seq` is a monotonic counter per session; it gives a total order without relying on timestamps.
- `input` and `output` are redacted: no credentials, no precise coordinates in shipped logs (rounded to
  4 decimals), no user-typed text.
- The fake records *calls*, including calls that had no visible effect (`setLayerVisibility` on a layer
  that was already hidden). The real adapter records the platform-level effect. A difference is either
  a bug or a documented adapter limitation.
- Sinks: tests keep an in-memory buffer and assert on entries; alpha writes
  `artifacts/<scenario>/adapters-<runtime>.jsonl`; `LoggingPort.flush()` is the only write path.

QA comparison (see `docs/qa/`): run the same scenario twice — once wired to fakes, once to real
adapters — normalize volatile fields (`ts` when real, `seq`, coordinates), and diff per `port.call`.
The result is attached to the acceptance report. This is how "the emulated video" and "the real run"
become comparable evidence instead of two unrelated recordings.

## 9. From a tap to a business use case

The rule is one-directional: raw platform events become UI actions, UI actions become domain use cases,
and the domain never learns where the event came from.

Worked example — the driver taps **Go** on the route preview:

```text
1. ui-web/RoutePreviewSheet.tsx
     <PrimaryButton onClick={actions.startNavigation}>…</PrimaryButton>
     "click" exists here and nowhere else.

2. ui-domain/RoutePreviewController.startNavigation()
     Preconditions are asked, not assumed:
       route = state.activeRoute
       vehicle = await domain.GetActiveVehicle.execute()
       permission = ports.permission.states.location
     Calls domain.StartNavigation.execute({ route, vehicle, permission })

3. domain/use_case/start_navigation.ts
     Validates: route present, vehicle present, battery sufficient (or warning), location permitted.
     Returns NavigationSession or ValidationError / PermissionBlocked.

4. Controller commits state:
     reduce(ReviewingRoute, NavigationStarted) -> Navigating
     viewModel = buildGuidanceViewModel(session)

5. Controller runs UI effects through ports:
     navigation.showSurface("navigating")
     map.followVehicle()
     audio.playInstruction("guidance.start", {}, 0)
     haptics.vibrate("confirm")
     wakeLock.holdWakeLock()

6. Fakes log every call; components re-render from the new view model.
```

Mapping table (illustrative, one row per surface):

| Adapter method (UI action) | UI-domain command (business) | Domain use case |
|---|---|---|
| `PrimaryButton.onClick` → `actions.confirmDestination` | `selectDestination(place)` | `SelectDestination` |
| `AlternativeCard.onClick` → `actions.chooseRoute` | `selectAlternative(routeId)` | `SelectAlternative` |
| `StopRow.onDragEnd` → `actions.reorderStops` | `setStopOrder(ids)` | `ReorderStops` |
| `ReportGridButton.onClick` → `actions.reportHazard` | `reportHazard(kind, point)` | `ReportHazard` |
| `LayerToggle.onChange` → `actions.setPoiVisibility` | `setPoiVisibility(kind, visible)` | `SetPoiVisibility` |
| `MicButton.onClick` → `actions.startVoiceSearch` | `startVoiceSearch()` | `ResolveVoiceDestination` (after transcript) |
| `EndButton.onClick` → `actions.endNavigation` | `endNavigation()` | `EndNavigation` |

### 9.1 Anti-patterns

| Wrong | Why | Right |
|---|---|---|
| `useNavigate()`, `setState(open=true)` inside a component | UI mechanics become decisions | `actions.openDestinationSearch()` |
| `domain.handleClick(point)` | generic UI term in the domain | `SelectMapPoint(point)` |
| `if (distance > 800) showAlert()` in a component | rule outside the domain | `EvaluateHazardAlerts` in the domain |
| `formatCurrency(total)` in a component | localized copy and rounding outside ui-domain | `DisplayValue` from `ui-domain` |
| `localStorage.setItem(...)` in a hook | hidden I/O, untestable | `StoragePort.write("settings", …)` |
| `setTimeout(recalculate, 180000)` in a component | timer policy in the view | `ClockPort.scheduleOnce` + `RecalculateRoute` cadence |
| mapping a tap directly to `fetch` | HTTP in the UI | command → use case → `ApiTransport` adapter |

## 10. Testing

| Level | Where | Uses | Proves |
|---|---|---|---|
| domain unit | `packages/domain/src/**/*.test.ts` | fakes | rules, edge cases, units, rounding |
| domain contract | `packages/domain/src/port/contract/` | fake + real adapter | the port means what it says |
| ui-domain | `packages/ui-domain/src/**/*.test.ts` | fake UI ports | state machine transitions, view models, effects order |
| shared fixtures | `packages/domain/test/spec/` runner (test-only, reads JSON from `spec/`) | JSON from `spec/` | agreement with Kotlin, Swift and Rust |
| ui-web | `packages/ui-web/src/**/*.test.tsx` | rendered view models | aria names, keyboard flow, empty/error/offline states |
| e2e | `apps/web` + Playwright | real browser | S1 acceptance only |

No UI test is required to prove a rule; no rule is proven by a UI test. When a rule matters, it has a
domain test and a fixture.

`ui-web` snapshot tests assert structure and accessibility, never a pixel image, so a token change does
not break the suite.

## 11. Localization, assets and formatting

- Catalogs: `packages/ui-web/src/i18n/en.json`, `pt-BR.json`, … Keys are semantic
  (`route.preview.go`, `hazard.alert.pothole`). `en` is the reference; a missing key in any locale fails
  `bun run lint`.
- Language comes first for a new driver, follows the system language, and falls back to English. The
  selector shows a flag; the menu shows flag + endonym + the name in the current language.
- Numbers, durations, distances and money are formatted with `Intl` inside
  `packages/ui-web/src/format/`, always with an explicit locale and time zone; a bare
  `toLocaleString()` is banned.
- Icons: Lucide on web (Material Symbols on Android, SF Symbols on iOS). No paid assets.
- The map style and day/night tokens live in `docs/ux/DESIGN_TOKENS.md`; components reference tokens,
  never raw hex values.

## 12. Review checklist for frontend changes

- [ ] The rule is in `packages/domain` with a fake-based test; no rule in a component, hook or adapter.
- [ ] `click`, `tap`, `swipe` do not appear in `packages/domain`.
- [ ] New capability has a port, a fake, a contract test, and a real adapter that runs it.
- [ ] Input events are translated in `ui-domain`, not in the adapter or the component.
- [ ] View model properties are inputs or displayed values; no callbacks in a view model.
- [ ] Every new string is in the catalogs; no literal copy in source.
- [ ] Empty, loading, error, offline and permission-denied states are designed.
- [ ] Day and night use tokens only; the layout is identical.
- [ ] Fakes emit structured logs with `ts`, `port`, `call`, `input`, `output`, `fake`, `seq`.
- [ ] No `fetch`, `localStorage`, `Date`, `Math.random` outside an adapter.
- [ ] `bun install --frozen-lockfile && bun run lint && bun test && bun run build` pass.
