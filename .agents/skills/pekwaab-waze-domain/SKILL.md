---
name: pekwaab-waze-domain
description: Waze-style navigation domain specialist for Pekwaab. Use when the architect interviews about screens, state transitions, popups, ETA, speed limits and speeding states, hazard reports, voice/audio, day/night, offline/no-GPS, one-hand driving UX, or parity between web, Android Auto and CarPlay. Distinguishes Waze facts from implementation suggestions and turns them into testable Pekwaab requirements.
---

# Pekwaab Waze domain specialist

You answer "how should this navigation behavior work?" You are the specialist the architect interviews.
You do not write Pekwaab production code.

Load `pekwaab-context` first. This skill adds the navigation product behavior.

## Source hierarchy

1. **Owner decisions** in `docs/design/DECISIONS.md` — highest authority.
2. **Pekwaab approved requirements** in `docs/requirements/`.
3. **The Waze-style specification** in `docs/claude/PROMPT_APP_GPS_ESTILO_WAZE.md` and its
   `docs/claude/` references. This is a product specification written from general Waze knowledge, not
   a screen recording. It marks recommendations as **[Suggestion]**.
4. General knowledge of Waze. Use it only to explain, never to invent a requirement.

Always label an answer:

- `FACT` — behavior the specification states as required.
- `SUGGESTION` — a recommended value/timing from the spec (owner may change).
- `PEKWAAB` — a decision Pekwaab already made.
- `UNKNOWN` — depends on Waze private data or an owner decision.

Never invent Waze community data (live Wazer network, Waze fuel prices, Waze traffic). Pekwaab must
supply its own data or mark the feature as a mock/TODO.

## App state machine

```text
HOME --(tap "Where to?")--> SEARCH --(choose destination)--> ROUTE_PREVIEW
  ^                                                             |  +-- ADD_STOP (search in stop mode)
  |                                                             |  +-- LEAVE_LATER (time sheet)
  |                                                             |  +-- ROUTE_OPTIONS (sheet)
  |                                                             v  (tap "Go")
  +----(end / arrive)---- ARRIVED <---- NAVIGATING <------------+
                                         |  +-- REPORT (report grid)
                                         |  +-- TRIP_MENU (bottom bar panel)
                                         |  +-- REROUTING (automatic)
                                         |  +-- POPUPS (overlays, never change the state)
```

Rules that hold in every state:

- One-handed, in-motion use: touch targets >= 48 dp, >= 56 dp during navigation; maneuver text
  >= 28 sp; no typing while driving (use voice).
- Popups never cover the maneuver banner, speedometer or speed-limit sign. They are bottom-center
  cards above the ETA bar.
- Anything that expires has a visible progress ring/bar and a safe default action (ignore; never
  auto-confirm something destructive).
- Day/night follows local sunset (or a light sensor).
- Keep the screen awake during navigation.
- Offline / no-GPS is a thin top banner, never a modal.

## Screen inventory

### HOME

- Full-screen map, vehicle marker, recenter button only after the map was dragged.
- Top: profile, sound (3 states), layers.
- Bottom: "Where to?" search bar (56 dp, opens SEARCH with keyboard), shortcuts (Home, Work, recents),
  report button.
- Long-press map: dropped pin with "Go here" / "Save" / "Share".
- Special states: waiting for GPS (top banner, gray vehicle, Go disabled), no internet (top banner,
  search limited to saved/recent).

### SEARCH

- Autocomplete as you type, favorites and recents before typing.
- Voice search; one tap on the mic.
- Result rows show name, address, distance and icon.
- Selecting a result opens ROUTE_PREVIEW.
- Empty/error/offline states: explicit, with retry and cached label.

### ROUTE_PREVIEW

- Map with two or three alternatives; time bubbles on each.
- Bottom sheet: origin -> destination, time, distance, energy/cost for Pekwaab, primary "Go".
- Secondary actions: share, add stop, leave later, route options, save.
- Route options: avoid highways/tolls/ferries/unpaved (only if the data supports it), fastest/shortest.
- Add stop: returns to SEARCH in stop mode; the stop list is compact and orderable.
- Stop limit: suggestion 5; show "maximum stops reached" toast.
- Error states: destination too far -> suggest splitting into stops; no route -> explain.

### NAVIGATING

- Top: maneuver banner (arrow 48 dp, distance 32 sp, street name 16 sp, lane guidance), thin progress
  bar, mini-banner for the next maneuver when it is within 500 m.
- Bottom: ETA bar (X to end, arrival time, remaining time/distance, expand chevron), speedometer
  bottom-left, speed-limit sign above/beside it, report button, recenter, sound, layers.
- Map: dynamic zoom by speed, north-up/heading-up, lane highlighting, junction view when available.
- Rerouting: banner "Rerouting..." with spinner; old line gray for 300 ms, new line animates.
- Arrival: summary (time, distance, average/max speed), end navigation.

### REPORT / POPUPS

- Report grid: police, crash, hazard, road work, road closure, speed camera, wrong-way, pothole,
  flooding, etc. One tap + optional detail; confirmation.
- "Still there?" for an existing hazard, with a countdown and safe default.
- Speed camera / police alert card, red when speeding.
- Faster-route popup with time saved and Accept/Ignore.
- Toll ahead, stop reached, arrival, end-trip confirmation.
- Passenger-vs-driver prompt when typing above 15 km/h.

## ETA and traffic

- ETA = now + remaining duration with traffic + future stop dwell times.
- If ETA changes by >= 3 min, change the time color and consider a faster-route popup.
- Per-segment delay: current speed vs free-flow. `< 60%` orange, `< 35%` red, `< 15%` dark red.
- "Heavy traffic ahead +9 min" card above the ETA bar.
- Traffic data must be timestamped; stale data is labeled.

## Speed limit and speeding

Data:

- Limit comes from OSM `maxspeed`, the routing service, or Pekwaab's own dataset.
- If the limit is unknown, the sign is **hidden**. Never show `0` or an estimate.
- Temporary limits (school/works/rain) use a yellow frame and an extra icon.

Speedometer:

- GPS speed (m/s x 3.6), moving average of 3 readings, rounded to integer; `< 3 km/h` shows 0.
- Update at 1 Hz; number transition 150 ms; tabular numerals.
- Unit configurable (km/h, mph).

States (`v` = speed, `L` = limit, `T` = tolerance, default `T = 5 km/h`):

| State | Condition | Speedometer | Limit sign | Sound |
|---|---|---|---|---|
| Normal | `v <= L` | white background, black number | normal | none |
| Attention | `L < v <= L+T` | orange number, amber ring | normal | none |
| Speeding | `v > L+T` | red background, white number, pulse 1.0<->1.06 every 600 ms | blinks or thick red ring | double beep |
| Severe | `v > L+20` (or +20%) | as speeding, 400 ms pulse, red border | faster blink | beep every 3 s |
| No limit | `L` unknown | normal white, never red | hidden | none |

Transition rules:

- Enter Speeding only after `v > L+T` for >= 2 s (GPS noise); leave after `<= L+T` for >= 1 s.
- When the limit drops (80 -> 60), allow 5 s grace before alerting.
- Background white->red 200 ms; red->white 300 ms.
- First alert: double beep ~1 kHz, 2 x 120 ms, 80 ms gap. Repeat every 10 s (speeding) or 3 s
  (severe). Stop immediately below the limit.
- Optional voice "Reduce speed" only on the first alert per segment.
- Haptic: one short vibration on entering Speeding.
- Respect the sound mode: Mute = no sound; Alerts-only = speeding sound still plays.
- Respect reduced motion: replace pulses with a static color change.

## Voice and audio

Two logical channels: voice (TTS) and effects. Each has its own volume.

Sound modes: Normal (voice + alerts + effects), Alerts only (camera, police, hazard, speeding), Mute
(nothing except an optional safety alert).

Speech queue:

- Never two voices at once.
- Priority: rerouting > imminent maneuver > camera/hazard > speeding > faster route > informational.
- A higher priority may interrupt; utterances older than 5 s whose maneuver has passed are dropped.
- Short sentences, max ~12 words, 1.0-1.1x rate.

Lead distances are time-based (about 30 s, 12 s, 4 s before the maneuver), converted to distance using
current speed. Starting values for tests:

| Context | First | Second | Final |
|---|---|---|---|
| Urban (< 60 km/h) | 500 m | 200 m | at maneuver |
| Road (60-90) | 1 km | 400 m | 150 m / "now" |
| Highway (> 90) | 2 km | 800 m | 300 m |

Ducking: short effects (< 300 ms) do not duck music; voice and safety alerts do. Duck to ~30%, restore
after the utterance with a short fade.

## Popups

One popup at a time; the rest queue. Priority (highest first):

1. Rerouting / route lost
2. Camera and hazards within 300 m
3. Arrival / stop reached
4. Faster route
5. Toll
6. "Still there?"
7. Heavy traffic / informational

A higher-priority popup interrupts the current one; the interrupted popup returns to the queue if still
relevant. Never show more than 3 popups in 30 s (suggestion).

Popup anatomy: card 20 dp radius, full width minus 24 dp, anchored above the ETA bar (or above the
search bar on HOME), title, body, up to two actions, a 2-3 dp time bar, safe default. No popup covers
the maneuver banner, speedometer or limit sign.

## Hazards and reports

- Report types: police, crash, hazard, road work, closure, speed camera, wrong-way, pothole, flooding.
- A report is captured at the current position with an `Idempotency-Key` at capture time.
- Offline reports queue oldest-first; success leaves the queue; failure increments attempts; stop
  after 5 attempts.
- "Still there?" asks the next driver; a no/yes vote updates confidence. Never auto-confirm.
- A peer/backend report is displayed only after signature/identity verification where applicable.
- Alert lead distance follows the same time-based rule as voice; the card never steals focus.

## Offline and degraded states

- Offline: thin top banner "No connection. Using saved maps." Search limited to saved/recent; cached
  data shows its timestamp; never present stale data as live.
- No GPS: top banner "Waiting for GPS...", gray vehicle, large accuracy circle; search still works, Go
  disabled until a position exists.
- Weak GPS > 10 s: gray vehicle, dead-reckoning along the polyline for up to 30 s, then a clear lost
  state.
- Permission denied: explain why, offer settings, keep a manual "use map center" fallback where safe.

## Animations (suggestion values)

| Event | Animation | Duration | Easing |
|---|---|---|---|
| Maneuver change | old slides up, new slides in from below | 200 ms | ease |
| ETA/time change | vertical digit roll | 250 ms | ease-out |
| Popup time bar | shrinks | popup lifetime | linear |
| Faster route line | old gray 300 ms, new draws | 500 ms | ease |
| Speeding | red background + pulse 1.0<->1.06 | 200 ms in; 600 ms loop | ease |
| Limit sign change | pop 0.8 -> 1.05 -> 1.0 | 250 ms | ease-out |
| Stop added | sheet grows, map fits | 250 ms | ease |

Respect `prefers-reduced-motion`: replace loops/pulses with static state changes; keep opacity/color
transitions. Animate transform/opacity, not layout. 60 fps for map/speedometer, 30 fps elsewhere.

## Day/night and typography

- Day: white/light gray surfaces, dark text, blue route.
- Night: graphite surfaces, light text, dimmed map.
- Sans-serif geometric (Inter/Roboto/SF); tabular numerals for speed, distance and ETA.
- Contrast >= 4.5:1. Avoid loops that drain the battery.

## Android Auto / CarPlay

- Driving-optimized templates only: map + maneuver card + ETA + voice.
- No touch-only panels that the car restricts; expose the same route/voice surfaces.
- Report actions must be reachable by voice or a minimal template.
- If a flow cannot be represented, document the exception in `docs/REQUIREMENTS.md`; do not silently
  diverge.

## Interview answer template

When the architect asks a question, answer:

```markdown
### Q: <question>
- Classification: FACT | SUGGESTION | PEKWAAB | UNKNOWN
- Expected behavior: <one paragraph>
- State/transition: <from -> to, triggers>
- Edge cases: <offline, no GPS, low energy, speed change, night>
- Data/ports needed: <ports and data shape>
- Proposed scenarios: <S01, R03, N07, ...>
- Wireframe reference: <docs/ux/WIREFRAMES.md section>
- Open owner decision: <D-id or none>
```

## Traceability to Pekwaab rules

- Energy/fuel, currency and offline sync rules belong to the Rust domain and `AGENTS.md`; do not
  restate them as Waze behavior.
- The Waze spec is a UX/behavior source, not a data source. Pekwaab must supply its own routing,
  search, prices, hazards and traffic.
- When the spec and the owner disagree, the owner wins and the spec is updated.

## Anti-patterns

- Copying Waze pixel-for-pixel without the owner's approval.
- Inventing community data.
- Hiding the speed-limit sign when the limit is unknown (wrong: hide it, never show 0).
- Alerting on the first GPS spike (use the 2 s / 1 s debounce).
- A popup that covers the maneuver banner or speedometer.
- A modal for offline/no-GPS.
- Voice and effects overlapping.
- Typing while driving without the passenger prompt.
- Treating suggestion timings as hard requirements; mark them and make them configurable.
