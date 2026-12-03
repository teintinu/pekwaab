# Pekwaab navigation flows

Status: **draft for owner review** (Marco 1: map + position, POI layers, Settings).
Owner: UX/UI lead. Consumers: `pekwaab-requirements` (scenarios), `pekwaab-programmer` (use cases),
`pekwaab-qa` (fakes and artifacts).

This document defines **which state the app is in, what moves it, and what it must never lose**.
Screens are in `docs/ux/WIREFRAMES.md`; token names are in `docs/ux/DESIGN_TOKENS.md`.

Scope:

- **Marco 1, in scope:** app open, location permission, vehicle selection and registration, POI layer
  toggles, Settings (units, vehicles, POI visibility), day/night, camera follow and recenter, and the
  degraded modes that exist on day one (no GPS, offline, stale caches).
- **Later milestones, context only:** SEARCH, ROUTE_PREVIEW, NAVIGATING, ARRIVED. They are marked
  **later milestone** everywhere they appear and are not implemented in Marco 1. They are written now
  because Marco 1 must not paint itself into a corner: the transitions and the reserved surfaces are
  part of the acceptance of Marco 1.

Reading rule: a flow is a contract. If the implementation needs a state that is not in this document,
the document changes first.

---

## 1. Notation

| Term | Meaning |
|---|---|
| **State** | A named, testable condition of the app. `SCREAMING_SNAKE`. |
| **Overlay** | A sheet, dialog or banner that sits above a state without replacing it. Multiple overlays may be *possible*; only one is *visible* at a time. |
| **Event** | Something the world does: a GPS fix, a network change, a clock tick. Domain-named. |
| **UI action** | A tap, swipe, drag or key. Lives in the UI adapter, never in the domain. |
| **Guard** | The predicate that must hold for a transition. If false, the transition does not happen and the action must explain why. |
| **Flag** | An orthogonal input to a state (position freshness, network, theme). Flags do not create new states; they change what a state shows. |

Flow IDs: `F<n>` for Marco 1, `L<n>` for later milestones. Scenario seeds: `SF-<n>`.

All transitions are **events plus guards**, not UI copy. The adapter translates a tap into a
business-named use case (D3); the use case decides; the state machine follows.

---

## 2. App state machine

### 2.1 Boot and permission (Marco 1)

```text
BOOT
 |
 +-- permission = granted --------------------------> HOME_READY
 |
 +-- permission = undetermined --> PERMISSION_EXPLAIN
 |        |
 |        +-- "Allow location" --> OS_PERMISSION --grant--> HOME_READY
 |        |                                    --deny---> HOME_NO_PERMISSION
 |        |
 |        +-- "Not now" ---------------------------------> HOME_NO_PERMISSION
 |
 +-- permission = denied ---------------------------> HOME_NO_PERMISSION
                                                           |
                                     banner / Open settings / retry
                                                           v
                                                   PERMISSION_RECOVERY
                                                           |
                                              grant -------+------> HOME_READY
```

`HOME_NO_PERMISSION` is not a dead end and not an error screen: it is HOME with no position, a
permission banner, and a recovery sheet (wireframe S5.2).

### 2.2 HOME and its overlays (Marco 1)

```text
HOME_READY
 |
 |  flags (all orthogonal, any combination is valid):
 |    position : fresh | stale | none
 |    network  : online | offline
 |    theme    : day | night          (auto by sun, or manual override)
 |    garage   : empty | active       (active = exactly one selected vehicle)
 |    layers   : a set of visible POI types + master switch
 |    camera   : following | free
 |
 +-- overlay: LAYERS_SHEET          (POI type toggles, quick access)
 +-- overlay: VEHICLE_PICKER        (select active vehicle)
 +-- overlay: SETTINGS_SHEET
 |      +-- panel GENERAL           (theme, units, language, about)
 |      +-- panel VEHICLES          (list, active radio, add, remove)
 |      +-- panel VEHICLE_EDIT      (register / edit)
 |      +-- panel POI_VISIBILITY    (same state as LAYERS_SHEET)
 +-- overlay: PERMISSION_SHEET      (explain / recover)
 +-- overlay: CONFIRM               (discard changes, remove vehicle)
```

Rules for overlays:

1. At most **one** overlay is visible. Opening another replaces it (with the same sheet geometry) or
   is refused while a form is dirty.
2. Overlay stack depth is at most two: `SETTINGS_SHEET > VEHICLE_EDIT` or `SETTINGS_SHEET >
   POI_VISIBILITY`. A third level is a design smell: use a panel inside the same sheet.
3. Dismissing the deepest overlay returns to the one below; dismissing the last returns to
   `HOME_READY` with the camera and flags untouched.
4. No overlay may reach 100% height: the marker stays visible.

### 2.3 Later milestone chain (context only)

```text
HOME_READY --"Where to?"--> SEARCH
SEARCH --select result--> ROUTE_PREVIEW
SEARCH --back--> HOME_READY
ROUTE_PREVIEW --"Go"--> NAVIGATING
ROUTE_PREVIEW --back--> SEARCH
       (or HOME_READY when the destination came from a shortcut)
NAVIGATING --arrive--> ARRIVED --done--> HOME_READY
NAVIGATING --"End trip"--> CONFIRM_END --yes--> HOME_READY
NAVIGATING --off-route--> REROUTING --new route--> NAVIGATING
```

Each later state is a **full screen replacement**, not an overlay, except `CONFIRM_END` (dialog) and
`REROUTING` (banner on top of `NAVIGATING`).

### 2.4 State catalog

| State | Wireframe | Visible when | Owns |
|---|---|---|---|
| `BOOT` | none (last frame or solid `bg.app`) | Process start | Theme resolution, storage read, permission query |
| `PERMISSION_EXPLAIN` | S5.1 | Permission undetermined | `RequestLocationPermission` |
| `OS_PERMISSION` | system | Native/system dialog | - |
| `HOME_READY` | S2 / S3 | Permission granted | Map follow, POI rendering, theme |
| `HOME_NO_PERMISSION` | S5.2 | Denied or blocked | Manual position fallback, recovery |
| `HOME_WAITING_GPS` | S4 | Granted, no fix | Waiting banner, escalation |
| `HOME_OFFLINE` | S6 | Offline flag | Cached labels, timestamps |
| `LAYERS_SHEET` | S8 + states | Overlay | `PoiVisibility` |
| `VEHICLE_PICKER` | S10.4 | Overlay | `SelectVehicle` |
| `SETTINGS_SHEET` | S9 | Overlay | Preferences |
| `SETTINGS_VEHICLES` | S10 | Panel | Vehicle list |
| `VEHICLE_EDIT` | S11 | Panel | `RegisterVehicle`, `UpdateVehicle`, `RemoveVehicle` |
| `POI_VISIBILITY` | S12 | Panel | `PoiVisibility` (same store as `LAYERS_SHEET`) |
| `SEARCH` | later milestone | later milestone | `SearchPlace` (later milestone) |
| `ROUTE_PREVIEW` | later milestone | later milestone | `PlanTrip` (later milestone) |
| `NAVIGATING` | later milestone | later milestone | `StartNavigation` (later milestone) |
| `ARRIVED` | later milestone | later milestone | `EndTrip` (later milestone) |

`HOME_WAITING_GPS` and `HOME_OFFLINE` are **flags rendered on `HOME_READY`**, not separate screens.
They are listed here because QA needs a name to assert against.

---

## 3. Invariants that hold in every state

These are testable and are expected as invariants in every runtime domain.

1. **One active vehicle at a time**, or none. The active vehicle is never a dangling reference; if the
   active vehicle is removed, a replacement is chosen in the same transaction.
2. **Position freshness is explicit.** Every consumer knows whether the last fix is fresh, stale or
   absent. Nothing renders a stale position as live.
3. **The map is never blocked.** No overlay, banner or permission state removes pan, zoom or the
   recenter control.
4. **Settings persist on change.** There is no "Save" for preferences; only forms (vehicle, language)
   have an explicit commit.
5. **A unit is a display concern only.** Canonical values are stored per `docs/REQUIREMENTS.md` R39.
6. **A hidden POI type is still known.** Turning a layer off never deletes cached data or a
   preference; turning it back on restores exactly the previous state.
7. **Every degraded mode is recoverable without restarting**: permission, GPS, network, storage.
8. **The theme is derived, not stored as "current color".** `AUTO` resolves at render time from the
   clock and location; `DAY`/`NIGHT` are explicit overrides.
9. **No state transition depends on a toast or an animation completing.** Animation is decoration on
   top of an already-committed state.
10. **Back always has a defined meaning** (see §3.1).

### 3.1 What "back" means in every state

| State | System back / Escape does |
|---|---|
| `HOME_READY` | Nothing is dismissed. On web, the browser back leaves the app (never traps history) |
| `PERMISSION_EXPLAIN` | Same as "Not now" -> `HOME_NO_PERMISSION` |
| `PERMISSION_RECOVERY` | Dismisses the sheet, stays in `HOME_NO_PERMISSION` |
| `LAYERS_SHEET`, `VEHICLE_PICKER` | Closes the overlay, no other change |
| `SETTINGS_SHEET` (general) | Closes Settings |
| `SETTINGS_VEHICLES` | Returns to the general panel |
| `VEHICLE_EDIT` (clean) | Returns to `SETTINGS_VEHICLES` |
| `VEHICLE_EDIT` (dirty) | Opens `CONFIRM` ("Discard changes?"); back again keeps editing |
| `POI_VISIBILITY` | Returns to the general panel |
| `SEARCH` (later) | Returns to `HOME_READY` |
| `ROUTE_PREVIEW` (later) | Returns to `SEARCH`, or `HOME_READY` |
| `NAVIGATING` (later) | Opens `CONFIRM_END`; never ends navigation from a single back |

A destructive transition never happens on a single back press.

---

## 4. Marco 1 flows

Each flow has: trigger, preconditions, the step table, and the rules that are easy to lose.

### F1 - App open to map

**Trigger:** process start, or return from background.
**Preconditions:** none (this is the first flow).
**Outcome:** `HOME_READY` with a follow-mode camera and the last theme, or a named degraded state.

| # | Event / action | Guard | State after | Use case / port | Failure |
|---|---|---|---|---|---|
| 1 | Process start | - | `BOOT` | `RestoreSession` / `StoragePort` | Storage unreadable -> defaults, banner not shown |
| 2 | Theme resolved | - | `BOOT` | `ResolveTheme` / `ClockPort`, `LocationPort` | No location yet -> time-based `AUTO` from the device clock |
| 3 | Permission queried | - | `BOOT` | `QueryLocationPermission` / `PermissionPort` | Permission API unavailable -> treat as `undetermined` |
| 4 | Permission granted | yes | `HOME_READY` + `HOME_WAITING_GPS` | `StartPositionWatch` / `LocationPort` | Watch fails -> waiting banner with "Why?" |
| 5 | Permission undetermined | - | `PERMISSION_EXPLAIN` | `OpenPermissionExplain` | - |
| 6 | Permission denied | - | `HOME_NO_PERMISSION` | `OpenPermissionRecovery` | - |
| 7 | First accepted fix | accuracy ≤ 100 m | `HOME_READY` (position fresh) | `OnPositionAcquired` / `LocationPort` | Bad accuracy -> stay waiting, do not jump the camera |
| 8 | Map style loaded | - | unchanged | `MapPort.setStyle(day-or-night)` | Style fails -> solid `map.land` background, banner "Map style unavailable" |
| 9 | Camera placed | fix accepted | unchanged | `MapPort.followVehicle()` | - |

Rules:

- The map is visible **before** the first tile arrives: paint `map.land`, then tiles. No spinner over
  the whole map, ever.
- The camera does not fly to the first fix. It appears where the fix is and stays; a 700 ms flight
  from an arbitrary world view reads as a glitch.
- Boot must complete within 1 s on a mid-range device with a cold cache; the only acceptable blocking
  work is the theme decision (no network, no search) .
- Returning from background does **not** re-run the explain sheet. It re-queries permission and
  resumes.
- Restoring the session restores: theme override, units, active vehicle, POI visibility, last camera
  (position + zoom + bearing) and last map style.
- If the restored vehicle no longer exists, fall back to the first vehicle, and to `garage: empty`
  with the pill reading `[ Add vehicle ]`.

**Never covered:** the map itself, the marker once placed, the attribution line.

---

### F2 - Location permission

**Trigger:** first launch (`undetermined`), a denied state, or an OS revocation detected on foreground.
**Outcome:** `HOME_READY` with a position watch, or `HOME_NO_PERMISSION` with a recovery path.

```text
undetermined --explain shown--> PERMISSION_EXPLAIN
PERMISSION_EXPLAIN --Allow--> OS_PERMISSION --grant--> HOME_READY
PERMISSION_EXPLAIN --Not now--> HOME_NO_PERMISSION
OS_PERMISSION --deny--> HOME_NO_PERMISSION
HOME_NO_PERMISSION --Open settings--> system settings --grant--> HOME_READY
HOME_NO_PERMISSION --Try again--> OS_PERMISSION
       (only if the OS still shows a prompt)
HOME_NO_PERMISSION --Browse--> HOME_NO_PERMISSION without banner
       (manual browsing mode)
```

| # | Event / action | Guard | State after | Use case / port |
|---|---|---|---|---|
| 1 | Tap "Allow location" | undetermined | `OS_PERMISSION` | `RequestLocationPermission` / `PermissionPort` |
| 2 | OS grant | - | `HOME_READY` | `StartPositionWatch` |
| 3 | OS deny | - | `HOME_NO_PERMISSION` | `RecordPermissionDenied` |
| 4 | Tap "Not now" | - | `HOME_NO_PERMISSION`, no re-prompt this launch | `DeferLocationPermission` |
| 5 | Tap "Open settings" | denied | Leaves the app to system settings | `OpenSystemLocationSettings` / `PermissionPort.openSettings` |
| 6 | Foreground with grant | was denied | `HOME_READY` | `OnPermissionChanged` |
| 7 | Foreground with deny | - | `HOME_NO_PERMISSION` | `OnPermissionChanged` |
| 8 | Tap "Set my position" | denied | Manual pin mode (`camera: free`) | `SetManualPosition` |

Rules:

- **Explain before the OS dialog.** A cold system prompt is denied more often than an explained one.
- The explain sheet appears **once per install**; after "Not now" the banner is the only reminder.
  Never re-prompt on every launch.
- Denied is recoverable **without restarting** the app on Android and web; iOS may require a
  foreground cycle, which the app must handle by re-querying on `visibilitychange`.
- A revoked permission while backgrounded moves the app to `HOME_NO_PERMISSION` on the next
  foreground, not mid-render.
- **Never** a greyed-out recenter with no explanation (R20). The control explains, then offers the fix.
- The manual position is labelled "manual" everywhere and is discarded as soon as a real fix arrives.
- Copy is one sentence of why and one of scope; it lives in the localization catalog.

---

### F3 - Vehicle selection, registration and editing

**Trigger:** tap the bottom pill, tap `Settings > Vehicle`, or first run with an empty garage.
**Outcome:** exactly one active vehicle, or a deliberate empty garage.

```text
HOME_READY --pill--> VEHICLE_PICKER --row--> SelectVehicle --> HOME_READY
VEHICLE_PICKER --Add--> VEHICLE_EDIT(new)
VEHICLE_EDIT(new) --Save--> SETTINGS_VEHICLES --> HOME_READY
SETTINGS_VEHICLES --row--> VEHICLE_EDIT(existing) --Save--> SETTINGS_VEHICLES
SETTINGS_VEHICLES --Remove--> CONFIRM --yes--> choose replacement
                                              --> SETTINGS_VEHICLES
```

| # | Event / action | Guard | State after | Use case / port |
|---|---|---|---|---|
| 1 | Tap pill | garage ≥ 1 | `VEHICLE_PICKER` | `OpenVehiclePicker` |
| 2 | Tap pill | garage = 0 | `VEHICLE_EDIT` (new) | `BeginVehicleRegistration` |
| 3 | Tap a vehicle row | - | `HOME_READY`, pill updated | `SelectVehicle` / `StoragePort.save` |
| 4 | Tap `[ + Add ]` | - | `VEHICLE_EDIT` (new) | `BeginVehicleRegistration` |
| 5 | Tap a vehicle row in Settings | - | `VEHICLE_EDIT` (existing) | `EditVehicle` |
| 6 | Save with valid form | - | list updated, active preserved | `RegisterVehicle` / `UpdateVehicle` |
| 7 | Save with invalid form | - | same panel, field error | validation error from the domain |
| 8 | Remove active vehicle | > 1 vehicle | confirm, then "which one is active?" | `RemoveVehicle` then `SelectVehicle` |
| 9 | Remove last vehicle | garage = 1 | confirm; garage becomes empty | `RemoveVehicle` |
| 10 | Save fails (storage) | - | same panel, values kept, error shown | `StoragePort` failure |

Rules:

- **Selecting a vehicle is one tap** from the map; registration is a form, selecting is not.
- Registering a vehicle never blocks the map. The garage can be empty indefinitely; energy, range and
  cost are simply unknown (never zero).
- The model is chosen once and stays visible; the form never re-asks for a model the driver already
  picked (R43).
- "Level" (current charge/fuel) and "Consumption" (rate per 100 km) are different labels and different
  fields; merging them is a defect (R43).
- Removing the active vehicle always asks for a replacement in the same flow. There is no state with
  vehicles present and no active one.
- No hard limit on vehicles; the picker scrolls.
- The pill shows glyph + short name. If the name is long, it truncates with an ellipsis; the glyph never
  truncates.
- Saving is local-first: the map updates immediately; a future backend sync must not gate the UI.
- Registered vehicle data is a domain entity; the form only validates what the domain rejects.

---

### F4 - POI layers on the map

**Trigger:** tap `[layers]`, or change a switch in `Settings > POI visibility`.
**Outcome:** the map shows exactly the types marked visible; the choice survives a restart.

```text
HOME_READY --[layers]--> LAYERS_SHEET --toggle--> SetPoiTypeVisible
                                              --> LAYERS_SHEET (map updates)
LAYERS_SHEET --dismiss--> HOME_READY
HOME_READY --Settings > POI visibility--> POI_VISIBILITY
POI_VISIBILITY --toggle--> same state
POI_VISIBILITY --back--> SETTINGS_SHEET
```

| # | Event / action | Guard | State after | Use case / port |
|---|---|---|---|---|
| 1 | Open layer sheet | - | `LAYERS_SHEET` | `OpenPoiLayerSheet` |
| 2 | Toggle a type | - | `LAYERS_SHEET`, map updates in one frame | `SetPoiTypeVisible` |
| 3 | Toggle the master switch | - | all types hidden/shown, per-type values preserved | `SetPoiLayerEnabled` |
| 4 | Layer data fetch needed | online | sheet shows rows, map shows pins | `LoadPoiLayers` / `NetworkPort` |
| 5 | Fetch fails | - | sheet error state, cached pins remain | `LoadPoiLayers` failure |
| 6 | No points in viewport | type visible | inline "nothing in this area" note | `LoadPoiLayers` empty result |
| 7 | Offline | - | switches work; labels carry the cache age | `StoragePort` only |
| 8 | Zoom out below the layer threshold | - | layer collapses to clusters, not to nothing | `MapPort.setLayer` |

Rules:

- Layer visibility is a **preference**, cached data is a **cache**. They are stored separately and one
  never implies the other.
- Toggling is instant and needs no network. If data must be fetched, the switch flips first and the
  map fills in.
- A hidden layer stops rendering **and** stops requesting tiles/data: hidden means no battery cost.
- Hiding a type never deletes its cached points.
- POI pins are non-interactive in Marco 1: tapping one does nothing (a place card is a later
  milestone). Do not ship a pin that opens an empty card.
- The sheet is a shortcut, not a second source of truth: it and Settings write one `PoiVisibility`.
- Every rendered pin has a glyph as well as a color (accessibility, not styling).

---

### F5 - Settings: units, vehicles entry, POI visibility

**Trigger:** tap `[menu]`.
**Outcome:** preferences applied immediately, persisted, and reflected on the map before the sheet
closes.

| # | Event / action | Guard | State after | Use case / port |
|---|---|---|---|---|
| 1 | Open Settings | - | `SETTINGS_SHEET` | `OpenSettings` |
| 2 | Choose theme | - | `SETTINGS_SHEET`, map cross-fades 1 s | `SetThemeMode` |
| 3 | Choose distance unit | - | labels update in place | `SetDistanceUnit` |
| 4 | Choose speed unit | - | labels update in place | `SetSpeedUnit` |
| 5 | Choose consumption unit | fuel vehicle | labels update | `SetConsumptionUnit` |
| 6 | Open `Vehicle` | - | `SETTINGS_VEHICLES` | `OpenVehicleSettings` |
| 7 | Open `POI visibility` | - | `POI_VISIBILITY` | `OpenPoiVisibility` |
| 8 | Open `Language` | later | list (R40) | `SetLanguage` |
| 9 | Close | - | `HOME_READY` | `CloseSettings` |

Rules:

- Settings is a surface of **immediate** effects: no Save, no "apply" button, no dirty state.
- Units are canonical-first. Changing a unit must not change a stored value, and the change must be
  visible on the map without closing Settings.
- Settings is reachable from every non-form state. It is never disabled by no-GPS, offline or denied
  permission.
- Settings opens on the **last used panel** only within a session; after a restart it opens on General.
  Rationale: reopening Settings after a restart should not land the driver in a subtask they forgot.
- A settings write that fails (storage full) keeps the visible value and shows an inline error; it does
  not silently revert (silent revert reads as "the app ignores me").

---

### F6 - Day and night

**Trigger:** local sunset/sunrise, a manual override, or app foreground.
**Outcome:** the whole UI and map style switch together within 1 s; no layout change.

```text
AUTO --sunset--> NIGHT --sunrise--> DAY
AUTO --manual override in Settings--> DAY or NIGHT
       (sticky until set back to AUTO)
DAY/NIGHT --foreground--> recompute from clock + last known position
```

| # | Event / action | Guard | State after | Use case / port |
|---|---|---|---|---|
| 1 | Boot | - | theme applied before the first frame | `ResolveTheme` / `ClockPort`, `LocationPort` |
| 2 | Timer tick (60 s) | mode = auto | theme switched or unchanged | `ResolveTheme` |
| 3 | Foreground | mode = auto | recomputed before the first frame | `ResolveTheme` |
| 4 | Tap a theme segment | - | override stored, palette applies | `SetThemeMode` |
| 5 | Timezone or large position change | mode = auto | recomputed from the new position | `ResolveTheme` |

Rules:

- `AUTO` resolves from the **device clock and the last known position**, not from a server. With no
  position and no location permission, fall back to the device clock and a fixed 06:00/18:00 window,
  and say so in the About/theme description.
- A manual override is explicit and sticky; it is never silently reset by a reboot or an update.
- The switch is one cross-fade for the map style and the UI palette together. Never a map-first,
  chrome-later sequence: for a moment the chrome would sit on the wrong background.
- Reduced motion: a 150 ms opacity cross-fade instead of 1 s.
- Night mode never changes layout, and never a second component tree.
- The status and navigation bars follow the theme; a white system bar over a night map is a defect.
- No white flash on tile load in night mode: the canvas paints `map.land` first.

---

### F7 - Camera follow and recenter

**Trigger:** a single-finger drag, or the recenter control.
**Outcome:** the camera either follows the vehicle or is deliberately free; the app never lies about
which one is active.

```text
HOME_READY(camera: following) --drag--> HOME_READY(camera: free) + [recenter]
HOME_READY(camera: free) --[recenter]--> camera flight --> following
HOME_READY(camera: free) --new fix > 10 km away--> stays free (no silent snap)
```

| # | Event / action | Guard | State after | Use case / port |
|---|---|---|---|---|
| 1 | Drag | - | `camera: free`, recenter appears | `PanMap` |
| 2 | Pinch / rotate | - | `camera: free` (same rule) | `MapPort` |
| 3 | Tap recenter | - | 500 ms flight, `camera: following` | `RecenterOnVehicle` |
| 4 | First fix after boot | - | `camera: following` | `FollowVehicle` |
| 5 | Fix lost > 5 s | - | no camera move, marker greys | `OnPositionLost` |

Rules:

- Recenter **only exists** after the camera leaves the vehicle. It is not a permanent button.
- On HOME the camera never snaps back on a timer. Auto-recenter is a navigation-only behavior (later
  milestone, 10 s), and even there the user can disable it.
- Panning does not stop the position watch; the marker keeps updating where it is, off-screen.
- Recenter is not blocked by offline, no-GPS or denied permission; it does what it can and explains
  the rest.
- Compass appears only when the map is rotated; north-up restores it without moving the camera.

---

### F8 - Degraded modes (cross-cutting)

Not a screen: a set of rules that apply inside every state above.

| Condition | Detected by | Banner | What still works | What is refused, and how |
|---|---|---|---|---|
| No GPS fix yet | `LocationPort`: no accepted fix after 2 s | waiting (warning) | Map, settings, layers, vehicle | Recenter keeps the camera; it says "No position yet" |
| Fix stale > 5 s | `LocationPort` sample gap | waiting | Everything else | The marker is greyed; no dead-reckoning in Marco 1 |
| Permission revoked | `OnPermissionChanged` on foreground | denied (danger) | Map browsing, settings | Follow mode stops; recovery sheet offered |
| Offline | `NetworkPort` change or failed request | offline (info) | Map from cache, settings, vehicles | Live POI refresh refused; cached pins labelled with age |
| No cached tiles for the area | tile request failure | offline | Panning, settings | Empty canvas with retry and "back to saved area" |
| Layer data stale > TTL | cache timestamp | none (row label) | Everything | The stale row is labelled, not hidden |
| Storage write fails | `StoragePort` error | none (inline) | Everything in memory | Save is refused with an inline error and keeps the values |
| Map style fails to load | `MapPort` error | info | Settings, vehicles | Solid `map.land`; retry on next foreground |

Rules:

- One banner at a time, by priority: permission > offline > no GPS > stale layer. Two banners stacked
  is a bug.
- A banner is never a modal and never traps focus.
- The most important rule: **cached never looks live.** Every cached surface carries a timestamp.

---

## 5. Later milestone transitions (context only)

**Status of everything in this section: later milestone.** These are written so Marco 1 reserves the
right things. **Do not implement them yet.**

### L1 - SEARCH (later milestone)

`HOME_READY --"Where to?"--> SEARCH`. The search surface replaces the whole screen, rises 300 ms, and
focuses the field. Coming back restores the map exactly (camera, layers, marker). Guard for *Go*:
a position or an explicit origin exists.

Marco 1 obligation: the 56 dp bottom anchor is already the search slot, and the map inset already
reserves the bar plus a shortcuts row. Nothing may be drawn in that reserved space.

### L2 - ROUTE_PREVIEW (later milestone)

`SEARCH --select--> ROUTE_PREVIEW`. Requires: destination set, route result (or an explicit "no route"
state), and a vehicle (energy/cost unknown is allowed with an explicit unknown label). Alternatives
are 2–3; time bubbles are placed on the map; the bottom sheet holds origin, destination, time,
distance, energy and cost. `Go` requires a valid route.

Marco 1 obligation: `Vehicle` must already carry energy sources and consumption fields, so the preview
does not need a schema change. The cost is shown only if the price and the currency conversion exist;
otherwise "unknown", never zero (`AGENTS.md`).

### L3 - NAVIGATING (later milestone)

`ROUTE_PREVIEW --Go--> NAVIGATING`. This is a full screen replacement with its own chrome: maneuver
banner, ETA bar, speed cluster, report button, sound. It has its own non-coverable set (banner, ETA
bar, speedometer, limit sign), which is why Marco 1 Home never places a permanent element where those
will live.

`REROUTING` is a banner state, not a screen. `CONFIRM_END` is a dialog: back opens it, back again
cancels.

### L4 - ARRIVED (later milestone)

`NAVIGATING --arrive--> ARRIVED`. Requires: destination reached (radius rule from the routing
service), then a summary card. `Done` returns to `HOME_READY` with north-up and zoom 16.

### Transition table (later milestone)

| From | To | Trigger | Guard | Cancel / back |
|---|---|---|---|---|
| `HOME_READY` | `SEARCH` | "Where to?" | - | back to `HOME_READY`, map restored |
| `SEARCH` | `ROUTE_PREVIEW` | select a result | result resolvable | back to `SEARCH`, query kept |
| `SEARCH` | `HOME_READY` | back / dismiss | - | - |
| `ROUTE_PREVIEW` | `NAVIGATING` | "Go" | route valid, position or origin | back to preview |
| `ROUTE_PREVIEW` | `SEARCH` | "Add stop" | < stop limit | returns to preview after a stop is added |
| `NAVIGATING` | `NAVIGATING` | route recalculated | off-route > 40 m for 3 s | old line grey 300 ms, new draws 500 ms |
| `NAVIGATING` | `ARRIVED` | arrival radius met | - | - |
| `NAVIGATING` | `HOME_READY` | "End trip" confirmed | - | back cancels the dialog |
| `ARRIVED` | `HOME_READY` | "Done" | - | - |

---

## 6. Interruption and recovery matrix

| Interruption | What happens | What must be restored | What must not happen |
|---|---|---|---|
| Background -> foreground | No transition; flags re-queried | Theme, permission, network, position watch | Re-running the explain sheet; camera snap |
| Rotation / resize | None; layout reflows | Camera, overlay, form values | Losing a dirty form; closing a sheet |
| Keyboard open/close | None | Scroll position, focused field | Resizing the map to zero |
| Permission revoked | `HOME_NO_PERMISSION` on next foreground | Camera, layers, vehicle | Crashing the position watch |
| Network lost/restored | `HOME_OFFLINE` flag toggles | Cached data and timestamps | Clearing the map to blank |
| Sunset crossing | Theme cross-fade | Camera, everything else | Touching the map style mid-gesture |
| Process death | Cold boot to the restored session | Theme, units, vehicle, layers, camera | A blank map with default settings |
| Storage full | Inline error on the write | In-memory value | Silent revert |
| Locale change | Strings update on next launch | Preferences | Reformatting stored numbers |
| Screen lock / unlock | Wake lock rule only applies in navigation (later) | - | - |
| Deep link (later) | `SEARCH` or `ROUTE_PREVIEW` opens over `HOME_READY` | Map behind it | Losing the previous route |

---

## 7. Timing and expiry

Every value here is a **starting value** (suggestion class), configurable per platform if a device
proves otherwise, and pinned in a fixture so the three clients cannot drift.

| Rule | Value | On expiry | Notes |
|---|---|---|---|
| Boot to first map frame | ≤ 1 s | - | No network in the boot path |
| GPS waiting banner | appears after 2 s without a fix | - | Not at process start (avoids a flash) |
| GPS escalation copy | 20 s | "Move to open sky" | No spinner forever |
| Fix considered stale | 5 s | marker greys, banner | Freshness is explicit |
| Theme re-evaluation | 60 s, plus foreground | recompute | Cheap; no network |
| Toast | 1.5 s | auto-dismiss | Never carries a required action |
| Theme cross-fade | 1 s | - | 150 ms with reduced motion |
| Recenter flight | 500 ms | - | No auto-recenter on HOME |
| Layer data TTL | 24 h | row labelled stale | Configurable later with the offline milestone |
| Settings write coalescing | 250 ms | flushed | One write per burst, not per keystroke |
| Confirm dialog timeout | none | - | A confirmation never expires by itself |
| Offline banner | immediate on state change | removed on success | No timer, no flicker: hysteresis of 2 s |

Rule of thumb: **anything that expires has a visible progress indicator and a safe default.** Nothing
destructive expires into "yes".

---

## 8. Events and logging (for fakes and QA)

Every port call is logged by fakes and real adapters in the same shape (`AGENTS.md`):

```json
{"ts":"2026-12-03T14:02:11.412-03:00","port":"LocationPort","call":"watch","input":{},"output":{"firstFix":true},"fake":true}
```

Event names the flows expect (domain-named, not UI-named):

| Event | Emitted when | Consumed by |
|---|---|---|
| `SessionRestored` | boot finished reading storage | `ResolveTheme`, map restore |
| `PermissionChanged` | grant, deny, revoke, or foreground re-check | `OnPermissionChanged` |
| `PositionAcquired` | a fix passes the accuracy/age filter | `OnPositionAcquired` |
| `PositionLost` | 5 s without a fix | `OnPositionLost` |
| `NetworkChanged` | online/offline transition | offline flag |
| `VehicleSelected` | active vehicle changed | pill, future planning |
| `VehicleRegistered` / `VehicleUpdated` / `VehicleRemoved` | form committed | list, pill |
| `PoiVisibilityChanged` | any switch | map layers |
| `ThemeResolved` | `AUTO` recomputed | map style + palette |
| `UnitChanged` | any unit preference | labels |
| `StorageWriteFailed` | write error | inline error |

QA compares the fake log with the real adapter log for the same scenario; a difference is either a bug
or a documented adapter limitation.

---

## 9. Scenario seeds

Each seed is a deterministic script for fakes plus the assertion. These become
`spec/scenarios` Gherkin and `spec/fixtures` inputs.

| ID | Flow | Fake script | Expected |
|---|---|---|---|
| `SF-01` | F1 | granted; one fix at Praia das Fontes, accuracy 8 m | `HOME_READY`, follow mode, no banner, 1 map frame ≤ 1 s |
| `SF-02` | F1 | granted; no fix for 30 s | `HOME_WAITING_GPS`, grey marker, escalation copy at 20 s |
| `SF-03` | F2 | undetermined; user taps Allow; OS grants | explain once, `HOME_READY`, explain never shown again |
| `SF-04` | F2 | undetermined; user taps Not now | `HOME_NO_PERMISSION`, banner, no re-prompt on relaunch |
| `SF-05` | F2 | denied; grant in settings; foreground | `HOME_READY` without restart |
| `SF-06` | F3 | empty garage; register "MG4" | one vehicle, active, pill updates, persists |
| `SF-07` | F3 | 2 vehicles; remove active | confirm, replacement chosen, never zero active while vehicles exist |
| `SF-08` | F4 | toggle Parking off then restart | map hides parking, preference restored, cache intact |
| `SF-09` | F5 | distance `miles`, `mph`, restart | every distance/speed label converted, stored canonical value unchanged |
| `SF-10` | F6 | 18:10 local, mode auto; then manual `DAY` | night on first launch; day after override; override survives restart |
| `SF-11` | F7 | drag 300 px then recenter | recenter exists only after the drag; camera returns in 500 ms |
| `SF-12` | F8 | offline at boot, area cached | offline banner with cache timestamp; no live label anywhere |
| `SF-13` | F8 | storage write fails on Save | form keeps values, inline error, no duplicate vehicle |
| `SF-14` | F5 | permission denied; open Settings | Settings fully usable, no blocked panel |

The S1 acceptance scenario (`docs/REQUIREMENTS.md` R44) is a later-milestone trip scenario and does
not replace these seeds.

---

## 10. Traceability to requirements

| Requirement | Where it is honored |
|---|---|
| R20 (explain location failures, do not just disable) | F2, S5.2, §3 invariant 7 |
| R39 (units: automatic, km, miles; consumption) | F5, S9, §9.1 of the wireframes |
| R40 (language first, connection as icon) | F5 (Language row), later milestone for the full picker |
| R42 (Settings tabs, garage without forcing a new form) | F5, S9, S10 |
| R43 (vehicle form keeps the model, free glyphs, level vs consumption) | F3, S11 |
| D2 (Marco 1 + POI layers + Settings) | Whole document |
| D3 (business-named use cases, UI actions at the adapter) | Every flow table, wireframes §15 |
| Offline first-class (`AGENTS.md`) | F8, §6, §7 |

---

## 11. Open questions for the owner

Defaults apply until answered. Each has a design default so work can continue.

| ID | Question | Default if unanswered |
|---|---|---|
| UX-1 | Does Marco 1 include the first-run language picker (R40 says language is the first action)? It has no wireframe yet. | Not in Marco 1: follow the system language, expose the Settings row, add the picker with Marco 2 |
| UX-2 | On first denial, should the recovery sheet open automatically, or wait for the banner tap? | Automatically once, then only from the banner |
| UX-3 | Is the manual position ("Set my position") allowed while denied, given it can be mistaken for GPS? | Yes, clearly labelled manual, discarded on the first real fix |
| UX-4 | Should the layer data TTL be 24 h for hazards (they age fast) while places last longer? | Hazards 6 h, places 24 h, both labelled |
| UX-5 | Should `AUTO` theme fall back to 06:00/18:00 when permission is denied? | Yes, documented in the About/theme helper text |
