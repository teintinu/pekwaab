# Pekwaab wireframes - Marco 1

Status: **draft for owner review** (Marco 1: map + position, POI layer contract, Settings).

Scope of this document: every screen and state that Marco 1 ships, plus the states that must exist
because they happen to real drivers on day one (no GPS, permission denied, offline, empty garage,
failed save). Later milestones (SEARCH, ROUTE_PREVIEW, NAVIGATING, ARRIVED) are **not** wireframed
here; their entry transitions are in `docs/ux/FLOWS.md` and their reserved surfaces are marked in the
screens below so nothing has to be re-laid-out later.

Tokens referenced here are defined in `docs/ux/DESIGN_TOKENS.md`. Names in `backticks` are token
names, not pixel suggestions.

---

## 0. How to read these wireframes

Reference device: **390 x 844** logical points, portrait, one hand, held at steering-wheel height.
The ASCII frame is 74 columns; one column is roughly 5.3 pt, so the frame maps to the real width.
Vertical scale is compressed: one text row represents roughly 20 pt. Do not measure heights from the
drawing; use the annotated dp values.

| Symbol | Meaning |
|---|---|
| `~` | Map canvas |
| `#` | Platform safe area (status bar / gesture bar); never interactive |
| `.` | Map dimmed by the sheet scrim (`color.bg.scrim`) |
| `[ label ]` | Button, chip or tap target |
| `( )` / `(*)` | Radio, unselected / selected |
| `[on ]` / `[off]` | Switch state |
| `...` | Truncated or dynamic text |
| `>` | Row navigates to another screen |
| `(^)` | Vehicle marker: 44 dp disc, white 3 dp ring, heading wedge pointing up |
| `. - - .` box | GPS accuracy halo, radius = reported accuracy in metres |

Non-negotiable rules that apply to every frame below:

1. **Touch targets:** 44 x 44 minimum, 48 x 48 for anything floating over the map, 56 x 56 for the
   primary action and the bottom anchor. Visual glyphs are smaller than their hit area.
2. **Safe areas:** the map is full-bleed under both insets; only controls respect
   `inset.status.top` and `inset.gesture.bottom`.
3. **Bottom anchor:** Marco 1 reserves the 56 dp bottom bar for the Marco 2 search field. Marco 1
   fills it with the active-vehicle pill so the map inset never changes when search lands.
4. **Never covered:** the vehicle marker, the GPS accuracy halo, the attribution line, the speed-limit
   cluster (later), and the bottom anchor. No sheet may exceed 92% height, so the marker stays
   partially visible.
5. **No modal for degraded states.** No GPS, offline and denied permission are thin banners plus a
   sheet the driver opens, never a blocking dialog.

---

## 1. Global zone map

`Z0 - the same 74-column frame, annotated with the interaction zones`.

```text
┌────────────────────────────────────────────────────────────────────────┐
│######################### status safe area 44 ##########################│
│  [menu]                                         [sound ] [layers]      │
│  TOP ZONE - rare actions, stretched index finger reach.                │
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~ MAP APERTURE - the product. Nothing persistent may sit here.~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~      . - - - - - .      ~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~      |           |      ~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~      |    (^)    |      ~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~      |           |      ~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~      ' - - - - - '      ~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~ Marker sits ~55% of the height from the bottom, never dead centre.~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~(c) OpenStreetMap~~~~~~~~~│
│  THUMB ZONE - everything frequent lives here.                          │
│  [ MG4 electric ]        reserved for search bar                       │
│######################### gesture safe area 34 #########################│
└────────────────────────────────────────────────────────────────────────┘
```

Reach bands on a 390 x 844 device, right-handed thumb:

```text
        ┌──────────────────────────────────────┐
        │ D4  not reachable without regrip     │  0-15%   (status, menu)
        │ D3  stretch, risky while driving     │ 15-35%   (sound, layers)
        │ D2  comfortable                      │ 35-70%   (map, vehicle)
        │ D1  thumb rest, no look needed       │ 70-100%  (pill, actions)
        └──────────────────────────────────────┘
```

Consequences that are design decisions, not preferences:

- The frequent action is **bottom-left** (thumb rest) because the right hand holds the phone and the
  left thumb reaches the near corner. Settings and sound are top, and therefore rare.
- A destructive action never sits in D1 without a confirmation step.
- A sheet that needs a decision opens at 30% (peek) so the map and the marker remain visible and the
  user keeps orientation.

---

## 2. HOME - day, position fixed

`HOME - day - GPS fix - trigger: app open -> exit: map interaction, layer sheet, settings, vehicle`
`picker`. Slot in the state machine: `BOOTING -> HOME_READY`.

```text
┌────────────────────────────────────────────────────────────────────────┐
│######################### status safe area 44 ##########################│
│  [menu]                                         [sound ] [layers]      │
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     . - - - - - - - .     ~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     |               |     ~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     |      (^)      |     ~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     |               |     ~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     ' - - - - - - - '     ~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~ N up while stopped; heading-up above 5 km/h (later milestone).~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~(c) OpenStreetMap~~~~~~~~~│
│  [ MG4 electric ]                                                      │
│######################### gesture safe area 34 #########################│
└────────────────────────────────────────────────────────────────────────┘
```

| Element | Size / position | Behavior |
|---|---|---|
| `[menu]` | 44 x 44, top-left, col 2 | Opens Settings. Marco 9 replaces it with the profile avatar; Settings then moves into that drawer and this control disappears |
| `[sound ]` | 44 x 44, right stack | Cycles Normal / Alerts only / Mute, with a 1.5 s toast. Marco 7; drawn now because the slot is reserved |
| `[layers]` | 44 x 44, right stack, 8 dp below sound | Opens the POI layer sheet (S8) |
| Vehicle marker | 44 disc, 55% height | Not a button. Long-press is reserved for "center on me" later; tap does nothing (avoids accidental camera moves) |
| Accuracy halo | radius = accuracy | Shown when accuracy > 20 m; hidden when the fix is tight |
| Attribution | 11 sp, bottom-right above the anchor | Always visible; required by the tile licence. Never covered by a sheet |
| `[ MG4 electric ]` | 56 dp tall, bottom-left, 16 dp gutter | Opens the vehicle picker (F3). Shows the active vehicle glyph + short name. This is the Marco 1 filler for the reserved search bar |

What must never be covered: the marker + halo, the attribution line, the vehicle pill, the safe areas.
The layer sheet stops at 55%; it never covers the marker.

---

## 3. HOME - night

`HOME - night - GPS fix - trigger: local sunset or Theme = Night -> exit: same as day`.
Layout is **identical**; this frame proves parity, then the palette deltas are listed.

```text
┌────────────────────────────────────────────────────────────────────────┐
│######################### status safe area 44 ##########################│
│  [menu]                                         [sound ] [layers]      │
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     . - - - - - - - .     ~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     |               |     ~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     |      (^)      |     ~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     |               |     ~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     ' - - - - - - - '     ~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~ Dimmed cartography: land #121917, road #2A3532, water #16303A.~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~(c) OpenStreetMap~~~~~~~~~│
│  [ MG4 electric ]                                                      │
│######################### gesture safe area 34 #########################│
└────────────────────────────────────────────────────────────────────────┘
```

What changes (token swap only, no layout change):

| Element | Day | Night |
|---|---|---|
| Status bar icons | Dark on sand | Light on `#0F1715` |
| Map land / road / water | `#EFEDE6` / `#FFFFFF` / `#AFCBD4` | `#121917` / `#2A3532` / `#16303A` |
| Marker disc | `#1B4D3E` with white wedge | `#7FCFB4` with dark wedge |
| Chrome surface | `#FFFFFF` | `#182421` |
| Report button (later) | `#A9502C` + white label | `#E07D52` + **dark** label |
| Theme transition | - | 1 s cross-fade, 150 ms with reduced motion |

Night-specific requirements:

- No white flash when a tile loads: the map canvas paints `map.land` before the first tile.
- No pure black: `#0F1715` on the background, never `#000000`, to avoid halation behind the marker.
- The status/navigation system bars follow `color.bg.app`; a white bar over a night map is a bug.
- Manual override (`Theme = Day`) is allowed and must survive a restart.

---

## 4. HOME - waiting for GPS

`HOME - waiting_for_gps - trigger: app open with permission granted and no fix yet, or fix lost > 5 s`
`-> exit: first accepted fix, or permission error`.

```text
┌────────────────────────────────────────────────────────────────────────┐
│######################### status safe area 44 ##########################│
│  ! No GPS fix yet. The map does not know where you are.    [Why?]      │
│  [menu]                                         [sound ] [layers]      │
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~  . - - - - - - - - - - - - - .  ~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~  |                           |  ~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~  |          (?)              |  ~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~  |                           |  ~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~  . - - - - - - - - - - - - - .  ~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~ Wide halo = unknown accuracy. Marker is grey, never animated.~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~(c) OpenStreetMap~~~~~~~~~│
│  [ MG4 electric ]          position: --                                │
│######################### gesture safe area 34 #########################│
└────────────────────────────────────────────────────────────────────────┘
```

| Aspect | Rule |
|---|---|
| Banner | 40 dp, `state.warning.bg` background, 16 dp warning glyph, one line of text, one text action |
| Marker | `map.vehicle.stale`, no pulse, no breathing halo (nothing pretends to move) |
| Halo | Drawn at a minimum 200 m radius so it reads as "unknown", not as "precise" |
| Still usable | Settings, layer sheet, vehicle picker and map pan/zoom all work. Nothing is blocked except a future "Go" |
| Copy | "Waiting for GPS" as the banner label, "Why?" as the action. No spinner after 20 s; instead "Move to open sky" |
| Recovery | First accepted fix removes the banner in one frame; no animation that delays map stabilisation |
| Announced | Screen readers get "Waiting for GPS position. Map is not following." once, not on every retry |

Never: a modal, a full-screen loader, or a disabled map. The driver can still look at the map.

---

## 5. Permission

Three states, in the order a new driver meets them.

### 5.1 First open - pre-prompt (before the OS dialog)

`PERMISSION - pre_prompt - trigger: first launch, permission not yet asked -> exit: Ask or Not now`.
We explain before the system dialog because a system dialog that appears cold is usually denied.

```text
┌────────────────────────────────────────────────────────────────────────┐
│######################### status safe area 44 ##########################│
│........................................................................│
│........................................................................│
│........................................................................│
│........................................................................│
│........................................................................│
│........................................................................│
│........................................................................│
├────────────────────────────────────────────────────────────────────────┤
│                                 ----- grabber -----                    │
│                                                                        │
│    Show your position on the map                                       │
│                                                                        │
│    Pekwaab needs your location to draw the vehicle and                 │
│    follow the road. It is only used while the app is                   │
│    open, and it never leaves your device without                       │
│    your consent.                                                       │
│                                                                        │
│    Coarse location is enough to start.                                 │
│                                                                        │
│    [      Allow location      ]                                        │
│                                                                        │
│    [        Not now          ]                                         │
│                                                                        │
└────────────────────────────────────────────────────────────────────────┘
```

| Rule | Value |
|---|---|
| Sheet height | 55% (`sheet.snap.half`), scrim over the map, marker not drawn yet |
| Primary | "Allow location" 56 dp, full width minus 32 dp. Tap triggers the **OS** prompt, not a grant |
| Secondary | "Not now" 48 dp, quiet. It leaves the app in `HOME_NO_PERMISSION`, never exits |
| Copy rule | One sentence of why, one of scope, one of privacy. No marketing |
| Timing | Shown once per install. "Not now" does not re-prompt on the next launch; the banner does |

### 5.2 Permission denied

`PERMISSION - denied - trigger: OS denied, or revoked in system settings -> exit: granted, or map`
`browsing mode`. This state must **explain and recover**, never just disable a control (R20).

```text
┌────────────────────────────────────────────────────────────────────────┐
│######################### status safe area 44 ##########################│
│  ! Location is off - the map cannot follow you.         [Details]      │
│  [menu]                                         [sound ] [layers]      │
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     . - - - - - - - - - - .~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     |                     |~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     |    no position      |~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     |                     |~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     ' - - - - - - - - - - '~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~ Map is browsable. Centre stays where the user left it.~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~(c) OpenStreetMap~~~~~~~~~│
│  [ MG4 electric ]                                                      │
├────────────────────────────────────────────────────────────────────────┤
│    Turn location on                                                    │
│                                                                        │
│    1. Open the system settings for Pekwaab.                            │
│    2. Set Location to "While using the app".                           │
│                                                                        │
│    [ Open settings ]   [ Try again ]                                   │
│    or                                                                  │
│    [ Browse the map without my position ]                              │
│                                                                        │
└────────────────────────────────────────────────────────────────────────┘
```

| Aspect | Rule |
|---|---|
| Banner | Danger variant, 40 dp, one line, one action ("Details") |
| Sheet | 30% peek by default; this recovery variant grows to fit its three actions (about 45%). Opened by the banner, or automatically on the first denied return |
| No dead end | The sheet always offers a way forward: system settings, retry, or explicit map browsing |
| Blocked (permanent) | Same sheet, step 2 text becomes "If the setting is missing, the system has blocked it"; the retry action is removed after two failures |
| Never | A greyed-out recenter with no explanation. That is the exact failure R20 forbids |
| Announced | "Location permission is denied. Map browsing is available; the map will not follow." |

Manual fallback: while denied, the vehicle pill shows `[ Set my position ]`, which drops a draggable
pin so a future route can still start from somewhere. The pin is never presented as a GPS position.

---

## 6. HOME - offline

`HOME - offline - trigger: NetworkPort reports no connection, or requests fail -> exit: back online`.
Offline is a first-class mode, not an error toast.

```text
┌────────────────────────────────────────────────────────────────────────┐
│######################### status safe area 44 ##########################│
│  ! Offline - saved map from 14:02.           [Details]                 │
│  [menu]                                         [sound ] [layers]      │
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     . - - - - - - - - - - .~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     |                     |~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     |      (^)            |~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     |                     |~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~     ' - - - - - - - - - - '~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~ Last known position; no live traffic; no live POIs.~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~(c) OpenStreetMap~~~~~~~~~│
│  [ MG4 electric ]                      cached 3 h ago                  │
│######################### gesture safe area 34 #########################│
└────────────────────────────────────────────────────────────────────────┘
```

| Aspect | Rule |
|---|---|
| Banner | 40 dp, info variant, states **what** is stale and **when** it was cached. Never the word "live" |
| Marker | Normal shape, `text.muted` label. The position can still be current if GPS is on: only the map data is stale |
| Timestamp | Every cached surface carries one. A layer with no timestamp is not shown at all |
| POI data | Pins from cache keep their age; pins older than the configured TTL are removed, not dimmed |
| Search (later) | Limited to saved places and recents, labelled "saved" |

### 6.1 No cached map for this area (offline error state)

`HOME - offline_no_tiles - trigger: offline and the viewport was never cached -> exit: online, or pan`
`back to a cached area`.

```text
┌────────────────────────────────────────────────────────────────────────┐
│######################### status safe area 44 ##########################│
│  ! Offline - no saved map here.         [Details]                      │
│  [menu]                                         [sound ] [layers]      │
│                                                                        │
│        No saved map for this area.                                     │
│                                                                        │
│        Open the app while online once, and this area is                │
│        kept for next time.                                             │
│                                                                        │
│        [ Retry ]                                                       │
│                                                                        │
│        Or go back to the last saved area.                              │
│                                                                        │
│        [ Back to saved area ]                                          │
│                                                                        │
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~(c) OpenStreetMap~~~~~~~~~│
│  [ MG4 electric ]                                                      │
│######################### gesture safe area 34 #########################│
└────────────────────────────────────────────────────────────────────────┘
```

Empty vs error: an **empty** area is "nothing here yet"; a **failed** download is an error with a
retry. They never share a message.

---

## 7. HOME - map dragged (recenter)

`HOME - map_dragged - trigger: one-finger drag -> exit: recenter tap, or a new GPS fix > 10 km away`.

```text
┌────────────────────────────────────────────────────────────────────────┐
│######################### status safe area 44 ##########################│
│  [menu]                                         [sound ] [layers]      │
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~[N]~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~    . - - - - - .~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~    |    (^)    |~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~    ' - - - - - '~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
│~~~~ Camera is off the vehicle. Recenter appears; nothing else moves.~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~[ + ]~~~~~~~│
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~[ - ]~~~~~~~│
│  [ MG4 electric ]                                  [recenter]          │
│######################### gesture safe area 34 #########################│
└────────────────────────────────────────────────────────────────────────┘
```

| Element | Size / position | Behavior |
|---|---|---|
| `[recenter]` | 48 x 48, right side, 12 dp above the bottom anchor | **Only exists** after a drag. Tap = camera flies back (`motion.duration.slower`, `motion.ease.inout`) and follow mode resumes |
| `[N]` compass | 44 x 44, top-right of the map | Appears only if the map is rotated. Tap = north up, keep position |
| `[ + ] ` / `[ - ] ` | 44 x 44, 8 dp apart | Optional on touch (pinch is primary); required on desktop |
| Auto-recenter | **Never on HOME** | Only during navigation (later milestone, 10 s) |

Why not auto-recenter on HOME: the driver may be looking at a place on purpose. Snapping the camera
back steals the map. The button is the contract, and it is always in the same slot so muscle memory
works.

---

## 8. POI layer sheet

`LAYERS - sheet_peek - trigger: [layers] -> exit: dismiss, or a switch change`.
This is the map shortcut; the authoritative list is Settings > POI visibility (S12). Both read and
write one state: `PoiVisibility`.

```text
┌────────────────────────────────────────────────────────────────────────┐
│######################### status safe area 44 ##########################│
│........................................................................│
│........................     . - - - - - - - - - - .....................│
│........................     |        (^)          |....................│
│........................     ' - - - - - - - - - - '....................│
│........................................................................│
├────────────────────────────────────────────────────────────────────────┤
│                                 ----- grabber -----                    │
│    Map layers                                                    [ x ] │
│    Shown over the base map                                             │
│    [on ]  Fuel stations                                                │
│    [on ]  Charging points                                              │
│    [off]  Parking                                                      │
│    [off]  Food and coffee                                              │
├────────────────────────────────────────────────────────────────────────┤
│    [on ]  Hazards                            from the community        │
│    [on ]  Police                                                       │
│    [on ]  Speed cameras                                                │
│    [off]  Traffic lights                                               │
│                                                                        │
│    Changes apply immediately. They are remembered.                     │
└────────────────────────────────────────────────────────────────────────┘
```

| Aspect | Rule |
|---|---|
| Height | 55% (`sheet.snap.half`); the marker stays visible above it |
| Row | 48 dp tall: 16 dp glyph, label (`type.body`), switch at the right, 8 dp min gap |
| Grouping | Two groups: places (fuel, charging, parking, food) and safety (hazards, police, cameras, lights). `space.6` between groups |
| Toggle feedback | Switch animates 150 ms; the map updates within one frame; a toast is **not** shown (the map is the feedback) |
| Select-all | Absent on purpose: bulk toggles hide map content the driver may need |
| Persistence | Written on change, no Save button. Read back on next launch |

### 8.1 Loading

`LAYERS - loading - trigger: sheet opened before the layer index is ready`.

```text
├────────────────────────────────────────────────────────────────────────┤
│                                 ----- grabber -----                    │
│    Map layers                                                    [ x ] │
│                                                                        │
│    [....] ........................                                     │
│    [....] ..................                                           │
│    [....] ................                                             │
│    [....] ..............                                               │
│                                                                        │
│    Loading layer data...                                               │
└────────────────────────────────────────────────────────────────────────┘
```

Skeleton rows keep the exact height and rhythm of real rows, so nothing jumps when data arrives.
After 4 s the caption becomes "Still loading - check your connection".

### 8.2 Error

`LAYERS - error - trigger: layer index request failed -> exit: retry, dismiss, or stay cached`.

```text
├────────────────────────────────────────────────────────────────────────┤
│                                 ----- grabber -----                    │
│    Map layers                                                    [ x ] │
│                                                                        │
│    Could not load layer data.                                          │
│    The map still shows your saved layers.                              │
│                                                                        │
│    [ Retry ]     [ Show saved only ]                                   │
│                                                                        │
│    Cached 2 h ago                                                      │
└────────────────────────────────────────────────────────────────────────┘
```

Error copy names the failure, says what still works, and offers exactly two actions. A retry that
fails twice becomes "Retry later" and the cached view stays.

### 8.3 Empty (layer on, no points in view)

`LAYERS - empty_layer - trigger: a category is on and returns zero points in the viewport`.

```text
├────────────────────────────────────────────────────────────────────────┤
│                                 ----- grabber -----                    │
│    Map layers                                                    [ x ] │
│    [on ]  Charging points                                              │
│       No charging points in this area.                                 │
│       Zoom out or move the map.                                        │
└────────────────────────────────────────────────────────────────────────┘
```

The empty note is inline under the row, not a separate screen: the driver must not lose the context
of which layer is empty. Empty is not an error and never shows a retry.

---


---

## 9. Settings - General

`SETTINGS - general - trigger: [menu] -> exit: close, or any choice change (applies immediately)`.
`The sheet is the whole Settings surface; no Save button, because every row persists on change.`

```text
┌────────────────────────────────────────────────────────────────────────┐
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
├────────────────────────────────────────────────────────────────────────┤
│                                 ----- grabber -----                    │
│    Settings                                                      [ x ] │
├────────────────────────────────────────────────────────────────────────┤
│    Appearance                                                          │
│    Theme            (*) Auto  ( ) Day  ( ) Night                       │
│                                                                        │
│    Units                                                               │
│    Distance         (*) Automatic   ( ) km   ( ) miles                 │
│    Speed            (*) km/h  ( ) mph                                  │
│    Consumption      (*) L/100 km   ( ) L/km   ( ) km/L                 │
│       Shown for fuel vehicles only.                                    │
│                                                                        │
│    Map                                                                 │
│    POI visibility                                  8 types         >   │
│    Vehicle                              [car] MG4              >   │
│                                                                        │
│    Language                                        English         >   │
│                                                                        │
│    About Pekwaab                                   0.0.1 alpha     >   │
│                                                                        │
│    Changes are saved on this device.                                   │
└────────────────────────────────────────────────────────────────────────┘
```

| Aspect | Rule |
|---|---|
| Height | 92% of the viewport (`sheet.snap.full`) so long lists scroll without moving the header |
| Row height | 56 dp minimum; a row with two lines is 72 dp; 8 dp gap between groups |
| Label / value | Label left at `type.body`; the current value is right-aligned in `text.muted`; chevron at the right edge |
| Inline choice | Theme, Distance, Speed and Consumption render as a segmented control. Each segment is a 44 dp target and the selected one uses `bg.subtle` + a check, never hue alone |
| Apply on change | No Save. A short toast confirms a change that has a visible side effect (theme, units) |
| Units | Changing Distance also changes the speed unit unless Speed was overridden; consumption follows the active vehicle's energy sources |
| Why no "Advanced" here | Advanced (offline corridor, alpha internals) lands with the offline milestone; it does not belong to Marco 1 |

### 9.1 Units - what each choice changes

| Choice | Affects | Does not affect |
|---|---|---|
| Distance Automatic / km / miles | Distance labels, ETA distance, route cards | Speed limit data (always stored in km/h) |
| Speed km/h / mph | Speedometer number, limit sign style, tolerance values | GPS math |
| Consumption L/100 km, L/km, km/L | Vehicle economy labels only | Stored consumption, which is canonical per 100 km |

Rules that prevent expensive bugs:

- Storage is **canonical**; conversion happens only at display. Never store a converted value.
- Changing a unit must not change a number's meaning in a stored fixture. The spec fixtures pin
  canonical values and the display conversion separately.
- Automatic follows the driver's locale and country, with a manual override that sticks.

---

## 10. Settings - vehicles

`SETTINGS - vehicles_list - trigger: Settings > Vehicle -> exit: pick active, add, edit, remove, back`.

```text
┌────────────────────────────────────────────────────────────────────────┐
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
├────────────────────────────────────────────────────────────────────────┤
│                                 ----- grabber -----                    │
│  [<]  Vehicles                                               [ + Add ] │
├────────────────────────────────────────────────────────────────────────┤
│    Used for energy, cost and range.                                    │
│                                                                        │
│  (*) [car]   MG4                MG4 EV - electric                  >   │
│         Active vehicle                                                 │
│                                                                        │
│  ( ) [moto]  City               CB 300 - gasoline                  >   │
│                                                                        │
│  ( ) [truck] Work               Daily - diesel                     >   │
│                                                                        │
├────────────────────────────────────────────────────────────────────────┤
│    Swipe a row to remove, or open it and choose Remove.                │
│    Removing the active vehicle asks which one becomes active.          │
└────────────────────────────────────────────────────────────────────────┘
```

| Aspect | Rule |
|---|---|
| Row | 56 dp: radio 24, glyph 24, name `type.body.strong`, model `type.caption`, chevron. Tap on the row body opens the editor; tap on the radio makes it active |
| Active | Exactly one active vehicle whenever at least one exists. The radio is never empty |
| Add | `[ + Add ]` in the header (56 dp tall target) opens the editor in "new" mode |
| Remove | Swipe reveals Remove (destructive, `state.danger.fg`); it always confirms, and always asks for a replacement active vehicle |
| Order | Active vehicle first, then most recently used |
| Limit | No hard limit; a warning appears above 10 vehicles ("Long list - the picker will scroll") |

### 10.1 Empty - no vehicle registered

`SETTINGS - vehicles_empty - trigger: first install, or all vehicles removed`.

```text
┌────────────────────────────────────────────────────────────────────────┐
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
├────────────────────────────────────────────────────────────────────────┤
│                                 ----- grabber -----                    │
│  [<]  Vehicles                                                         │
├────────────────────────────────────────────────────────────────────────┤
│                                                                        │
│                                                                        │
│                      ( vehicle glyph )                                 │
│                                                                        │
│                      No vehicle yet                                    │
│          Add the car, motorcycle or truck you drive.                   │
│          Energy, range and cost stay unknown until you do.             │
│                                                                        │
│                  [ Add your first vehicle ]                            │
│                                                                        │
└────────────────────────────────────────────────────────────────────────┘
```

An empty garage is a first-run state, not an error. It must not block the map: the driver can browse
the map without a vehicle, and the bottom pill reads `[ Add vehicle ]` until one exists.

### 10.2 Loading

`SETTINGS - vehicles_loading - trigger: reading local storage on a cold start`.

```text
├────────────────────────────────────────────────────────────────────────┤
│  [<]  Vehicles                                               [ + Add ] │
│                                                                        │
│  [..][....] ..............               ................              │
│      ..........................                                        │
│                                                                        │
│  [..][....] ..............               ................              │
│                                                                        │
│    Loading your vehicles...                                            │
└────────────────────────────────────────────────────────────────────────┘
```

Local reads are usually < 50 ms; the skeleton exists so the sheet never flashes an empty garage
before the data arrives.

### 10.3 Error

`SETTINGS - vehicles_error - trigger: storage read or write failed`.

```text
├────────────────────────────────────────────────────────────────────────┤
│  [<]  Vehicles                                                         │
│                                                                        │
│    Could not load your vehicles.                                       │
│    Storage on this device refused the read.                            │
│                                                                        │
│    [ Retry ]     [ Add vehicle ]                                       │
│                                                                        │
│    Entries already on the device are not deleted.                      │
└────────────────────────────────────────────────────────────────────────┘
```

Error copy names what failed, says what is safe, and offers a retry. Never an empty list with no
explanation: an unexplained empty garage reads as data loss.

### 10.4 Vehicle picker (from the map pill)

`VEHICLE_PICKER - sheet_peek - trigger: tap the bottom pill on HOME -> exit: select, add, dismiss`.

```text
┌────────────────────────────────────────────────────────────────────────┐
│######################### status safe area 44 ##########################│
│.................................................[sound ].[layers]......│
│........................     . - - - - - - - - - - .....................│
│........................     |      (^)            |....................│
│........................     ' - - - - - - - - - - '....................│
├────────────────────────────────────────────────────────────────────────┤
│                                 ----- grabber -----                    │
│    Which vehicle?                                                [ x ] │
│    (*) [car] MG4                 electric - 78%                    >   │
│    ( ) [moto] City               gasoline                          >   │
│    ( ) [truck] Work              diesel                            >   │
├────────────────────────────────────────────────────────────────────────┤
│    [ + Add vehicle ]                                                   │
│                                                                        │
│    Changing the vehicle re-scales range and cost.                      │
└────────────────────────────────────────────────────────────────────────┘
```

The picker is the same state as Settings > Vehicles; it exists on the map because switching vehicle
before a trip must not require a trip through Settings.

---

## 11. Settings - vehicle editor

`VEHICLE_EDIT - form - trigger: Add, or tap a vehicle row -> exit: Save, Cancel, or back with changes`.

```text
┌────────────────────────────────────────────────────────────────────────┐
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
├────────────────────────────────────────────────────────────────────────┤
│                                 ----- grabber -----                    │
│  [<]  Edit vehicle                                           [ Save ]  │
├────────────────────────────────────────────────────────────────────────┤
│    Name                                                                │
│    [ MG4                                                  ]            │
│    2 to 24 characters. Shown on the map.                               │
│                                                                        │
│    Type                                                                │
│    (car)   (truck)   (bus)   (moto)                                    │
│                                                                        │
│    Model                                                               │
│    [car] MG4 EV - electric                         [ Change ]          │
│    Chosen once. Change opens the model search.                         │
│                                                                        │
│    Energy sources                                                      │
│    [on ]  Battery                78%           [ Level ]               │
│    [off]  Gasoline                                                     │
│    [off]  Ethanol        [off] Diesel      [off] CNG                   │
│                                                                        │
│    Consumption per source is added with trip planning.                 │
└────────────────────────────────────────────────────────────────────────┘
```

| Aspect | Rule |
|---|---|
| Header | Back `[<]` is 44 dp; `[ Save ]` is 44 dp tall but visually quiet until the form is dirty |
| Name | 56 dp input, `radius.sm`, `color.border.strong`; helper text stays visible so the rule is never a surprise |
| Type | Four glyph choices, each a 48 dp target with a text label under the glyph (never glyph-only) |
| Model | **Read-only display** of the already chosen model (R43). It is not an input; `[ Change ]` is the only path that re-opens the model search |
| Energy | One switch per source, each 48 dp row. Level is a slider with a numeric value; the label says "Level", never "Consumption" |
| Labels | "Level" is the current charge/fuel; "Consumption" is the rate per 100 km. They never share a label (R43) |
| Save | Enabled when dirty and valid; a failed save keeps every value on screen |
| Cancel / back | With unsaved changes, confirm: "Discard changes?" `[ Discard ]` `[ Keep editing ]` |

### 11.1 Validation error

`VEHICLE_EDIT - validation_error - trigger: Save with an invalid field`.

```text
├────────────────────────────────────────────────────────────────────────┤
│  [<]  Edit vehicle                                           [ Save ]  │
│    Name                                                                │
│    [ A                                                   ]             │
│    Enter a name with at least 2 characters.                            │
│                                                                        │
│    Type                                                                │
│    (car)   (truck)   (bus)   (moto)                                    │
│                                                                        │
│    Fix the highlighted field, then Save again.                         │
└────────────────────────────────────────────────────────────────────────┘
```

The error sits directly under the field, in `state.danger.fg`, and the field border becomes
`state.danger.fg`. Focus moves to the first invalid field. The message says what to do, not
"invalid input".

### 11.2 Keyboard open

`VEHICLE_EDIT - keyboard - trigger: focus the Name field`.

```text
├────────────────────────────────────────────────────────────────────────┤
│  [<]  Edit vehicle                                           [ Save ]  │
│    Name                                                                │
│    [ MG4|                                                 ]            │
│    2 to 24 characters. Shown on the map.                               │
│                                                                        │
│    Model                                                               │
│    [car] MG4 EV - electric                         [ Change ]          │
├────────────────────────────────────────────────────────────────────────┤
│    [            keyboard - occupies 38%            ]                   │
│    Save stays pinned above the keyboard.                               │
└────────────────────────────────────────────────────────────────────────┘
```

The sheet never grows under the keyboard; the content scrolls and the action bar stays pinned. The
keyboard is dismissed by scrolling or by the platform gesture; there is no custom Done bar.

---

## 12. Settings - POI visibility

`SETTINGS - poi_visibility - trigger: Settings > POI visibility (or the map layer sheet footer)`
`-> exit: back, or any switch change (applies immediately)`.

```text
┌────────────────────────────────────────────────────────────────────────┐
│~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~│
├────────────────────────────────────────────────────────────────────────┤
│                                 ----- grabber -----                    │
│  [<]  POI visibility                                                   │
├────────────────────────────────────────────────────────────────────────┤
│    Show places on the map                              [on ]           │
│    Hiding a type hides it here. Nothing is deleted.                    │
│                                                                        │
│    Places                                                              │
│    [on ]  Fuel stations                                                │
│    [on ]  Charging points                                              │
│    [off]  Parking                                                      │
│    [off]  Food, coffee and shops                                       │
│                                                                        │
│    Safety                                                              │
│    [on ]  Road hazards                 community                       │
│    [on ]  Police reports                                               │
│    [on ]  Speed cameras                                                │
│    [off]  Traffic lights                                               │
│                                                                        │
│    Layer data from 14:02, saved on this device.                        │
└────────────────────────────────────────────────────────────────────────┘
```

| Aspect | Rule |
|---|---|
| One state | The map layer sheet (S8) and this screen write the same `PoiVisibility` value. There is no second copy |
| Master switch | "Show places on the map" off collapses the whole map to the base map + vehicle. Per-type switches keep their values and come back exactly as they were |
| Groups | Places and safety. `space.6` between groups, `space.3` inside |
| Row | 48 dp, label left, switch right, 8 dp minimum separation so a thumb cannot hit two switches |
| Apply | Immediate, on change, persisted. No Save |
| Timestamp | The last layer refresh is always shown; if data is stale it uses `state.warning.fg` |
| Offline | Switches stay enabled: they change local state and do not need the network |

### 12.1 POI visibility - offline / unavailable

`SETTINGS - poi_visibility_stale - trigger: layer index older than the TTL`.

```text
├────────────────────────────────────────────────────────────────────────┤
│  [<]  POI visibility                                                   │
│    ! Layer data is 2 days old.             [ Refresh ]                 │
│    Hazard and police layers may be out of date.                        │
│                                                                        │
│    Safety                                                              │
│    [on ]  Road hazards                 stale                           │
│    [on ]  Police reports               stale                           │
│    [on ]  Speed cameras                                                │
└────────────────────────────────────────────────────────────────────────┘
```

A stale layer is labelled, not hidden. Hiding it would silently change what the driver can see.

---

## 13. Component notes

These are the pieces every screen above reuses. Sizes are contracts.

### 13.1 Banner (waiting GPS, offline, permission, stale layers)

```text
 40 dp tall, full width, directly under the status inset
 ┌──────────────────────────────────────────────────────────────┐
 │ !   One line, 15 sp, at most 48 characters      [ Action ]   │
 └──────────────────────────────────────────────────────────────┘
```

| Property | Value |
|---|---|
| Height | 40 dp; grows to 64 dp only when the text wraps at 200% text scale |
| Icon | 16 dp, colored by variant: `state.warning.fg`, `state.info.fg`, `state.danger.fg` |
| Background | The matching `state.*.bg`, 1 px bottom hairline |
| Action | One text button maximum, 44 dp tall hit area, right-aligned |
| Lifetime | As long as the condition is true. Not swipe-dismissible: the condition is the message |
| Interaction | Never focus-trapping, never blocks a map gesture underneath |

### 13.2 List row

```text
 ┌──────────────────────────────────────────────────────────────┐
 │ [icon]  Title, 17 sp                            value  [ > ] │
 │         Subtitle, 13 sp, muted                               │
 └──────────────────────────────────────────────────────────────┘
```

Minimum height 56 dp (72 dp with a subtitle); leading 24 dp, trailing 24 dp, horizontal padding
`space.4`. The whole row is the target, not just the title text.

### 13.3 Switch row

48 dp tall, label left, switch right (52 x 32 track, 28 dp thumb, `radius.pill`). The switch carries
the accessible role and the label; the row is not a second control and does not also toggle.

### 13.4 Button hierarchy

| Kind | Height | Fill | Used for |
|---|---|---|---|
| Primary | 56 dp | `action.primary.bg` | Allow location, Save, Add vehicle |
| Secondary | 48 dp | transparent + `color.border.strong` | Retry, Change, Open settings |
| Quiet | 44 dp | none | Cancel, Not now, Details |
| Destructive | 48 dp | `state.danger.bg` + `state.danger.fg` | Remove vehicle, Discard changes |

One filled accent per state. The destructive action is never the default focus and never the
right-most target in a confirm dialog without an explicit label.

### 13.5 Toast

`bg.inverse`, 15 sp, `radius.md`, above the bottom anchor, 1.5 s, one line. Used for sound mode,
theme change, vehicle changed and "Saved". Not used for layer toggles (the map is the feedback) and
never for errors (errors are inline or in a banner).

### 13.6 Empty state

A 64 dp glyph, `type.heading` title, one sentence in `type.caption`, one primary action, centered
horizontally and biased to 40% of the sheet so it does not float in a void.

---

## 14. State coverage matrix

Every screen exists in every state its data can be in. A dash means the state cannot occur there.

| Screen | Default | Loading | Empty | Error | Offline | No GPS | Denied |
|---|---|---|---|---|---|---|---|
| HOME | S2 / S3 | - | - | S6.1 | S6 | S4 | S5.2 |
| Layer sheet | S8 | S8.1 | S8.3 | S8.2 | cached + timestamp | unchanged | unchanged |
| Settings general | S9 | - | - | - | rows marked cached | - | - |
| Vehicles list | S10 | S10.2 | S10.1 | S10.3 | local, works | - | - |
| Vehicle picker | S10.4 | S10.2 | S10.1 | S10.3 | local, works | - | - |
| Vehicle editor | S11 | - | - | S11.1 | local, works | - | - |
| POI visibility | S12 | skeleton rows | S8.3 per type | S8.2 | S12.1 | - | - |

Rules the matrix enforces:

1. A missing state is a design gap, not an implementation detail. It cannot be invented later.
2. Offline never changes the layout, only labels and the availability of network data.
3. A state that cannot be reached yet (route, navigation) is not drawn with fake controls. A disabled
   mock button is a lie that QA will later test as a feature.

---

## 15. Traceability

Every visual action maps to a business-named use case at the adapter boundary. A tap is never the
domain word (D3).

| UI action (adapter) | Use case (domain) | Screen | Flow |
|---|---|---|---|
| Tap `[layers]` | `OpenPoiLayerSheet` | S2 -> S8 | F4 |
| Toggle a layer switch | `SetPoiTypeVisible` | S8, S12 | F4 |
| Tap `[menu]` | `OpenSettings` | S2 -> S9 | F5 |
| Choose a theme | `SetThemeMode` | S9 | F6 |
| Choose a distance unit | `SetDistanceUnit` | S9 | F5 |
| Tap the `[ MG4 ]` pill | `OpenVehiclePicker` | S2 -> S10.4 | F3 |
| Tap a vehicle row | `SelectVehicle` | S10, S10.4 | F3 |
| Tap `[ + Add ]` | `BeginVehicleRegistration` | S10 -> S11 | F3 |
| Tap `[ Save ]` | `RegisterVehicle` / `UpdateVehicle` | S11 | F3 |
| Swipe, then Remove | `RemoveVehicle` | S10 | F3 |
| Tap `[ Allow location ]` | `RequestLocationPermission` | S5.1 | F2 |
| Tap `[ Open settings ]` | `OpenSystemLocationSettings` | S5.2 | F2 |
| Tap `[recenter]` | `RecenterOnVehicle` | S7 | F1 |
| Drag the map | `PanMap` (sets `isFollowing = false`) | S2 -> S7 | F1 |
| First accepted fix | `OnPositionAcquired` | S4 -> S2 | F1 |

Ports behind fakes, per `AGENTS.md`: `LocationPort`, `PermissionPort`, `MapPort`, `StoragePort`,
`NetworkPort`, `ClockPort`, `AnimationPort`, `LayoutPort`, `LogPort`.

---

## 16. Open questions for the owner

Defaults apply until answered. None blocks Marco 1.

| ID | Question | Default if unanswered |
|---|---|---|
| W1 | Is Settings a full-height sheet (92%) or a real screen with a back stack? | Sheet on phone; routed screen with back stack on web and tablet |
| W2 | Marco 1 bottom anchor: the vehicle pill, or the future "Where to?" bar with no action? | Vehicle pill; search takes the same slot at Marco 2, so the map inset never moves |
| W3 | While permission is denied, may the driver drop a manual pin ("Set my position")? | Yes, clearly labelled as manual, never presented as GPS |
| W4 | Ship the 3-state sound control at Marco 1 although audio arrives at Marco 7? | Yes, visible and honest: it stores the mode and says "Sound arrives with navigation" |
| W5 | Inline segmented choices for units, or a sub-sheet per choice? | Inline segments: fewer taps, all options visible at once |
