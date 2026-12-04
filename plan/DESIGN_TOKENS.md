# Design tokens

**Appendix to [`SPECs.md`](SPECs.md).** Normative visual values for PWA, Android and iOS. The **semantics**
of the tokens are shared; the **value** may vary per platform when the platform requires it.

General rules:

- A component references a token, **never** a raw hex.
- Day/night is a token swap, not a layout, spacing or hierarchy swap.
- Color is never the only code for category/state (WCAG 1.4.1).
- Text contrast ≥ 4.5:1; semantic element over the map ≥ 3:1.
- Every animation respects `prefers-reduced-motion` / an equivalent setting.

Brand and icon files: [`assets/`](assets/).

---

## 1. Brand

| Element | Value | Usage |
|---|---|---|
| Sand (`brand.sand`) | `#F4F2EC` | app background, light surface |
| Deep green (`brand.green`) | `#1B4D3E` | brand, primary action in the day, highlight text |
| Terracotta (`brand.terracotta`) | `#C86D44` | **decoration** (dot, stroke, brand icon), never text/labeled control background |

The logo is the "p" symbol with the terracotta dot. Forms:

| File | Usage |
|---|---|
| [`assets/brand/logo.svg`](assets/brand/logo.svg) | horizontal lockup: brand + "Pekwaab" wordmark (Montserrat 700) |
| [`assets/brand/icon.svg`](assets/brand/icon.svg) | transparent icon, header, favicon |
| [`assets/brand/icon-square.svg`](assets/brand/icon-square.svg) | square icon with sand background and 112/512 corners |
| [`assets/brand/icon-maskable.svg`](assets/brand/icon-maskable.svg) | PWA maskable, safety margin |
| [`assets/brand/icon-app.svg`](assets/brand/icon-app.svg) | app/store icon |

**Wordmark.** "Pekwaab" in Montserrat 700/800, upper/lower case as in the lockup, without stretching,
outlining or recoloring outside the tokens. The `<text>` in `logo.svg` depends on the font; if Montserrat is
not available, the fallback is Inter/Helvetica and the brand drawing does **not** change. For store material,
generate PNG/SVG with the font embedded in the build.

**Do not** recolor, distort, add a shadow/outline, rotate or change the terracotta dot. Minimum clear space:
25% of the symbol height on all sides.

---

## 2. Color — light theme (day)

| Token | Hex | Role | Contrast |
|---|---|---|---|
| `color.bg.app` | `#F4F2EC` | page/sheet background behind the cards (sand) | — |
| `color.bg.surface` | `#FFFFFF` | bars, sheets, cards, popups | — |
| `color.bg.subtle` | `#E3ECE8` | selected row, chip, inset field | text 13.28 |
| `color.bg.inverse` | `#113329` | toast, tooltip, snackbar | inverse text 12.27 |
| `color.bg.scrim` | `#0F1715` 40% | darken behind sheet/drawer | — |
| `color.text.primary` | `#182420` | body and headings | 16.01 on surface |
| `color.text.secondary` | `#3F4A47` | supporting text, sub-label | 9.20 |
| `color.text.muted` | `#5A6662` | metadata, unit, timestamp | 5.98 surface · 5.34 sand |
| `color.text.on-inverse` | `#F4F2EC` | text on `bg.inverse` | 12.27 |
| `color.text.disabled` | `#8A9490` | disabled label (≥ 3:1) | 3.13 |
| `color.text.accent` | `#1B4D3E` | link, selected label | 9.64 |
| `color.border.hairline` | `#DCD8CE` | decorative divider | 1.42 |
| `color.border.strong` | `#7C8783` | input border, off switch track | 3.72 |
| `color.border.focus` | `#1B4D3E` | focus ring 2 px + offset 2 px | 9.64 |
| `color.action.primary.bg` | `#1B4D3E` | filled primary button | 9.64 (white text) |
| `color.action.primary.fg` | `#FFFFFF` | label/icon on the primary | 9.64 |
| `color.action.primary.pressed` | `#113329` | pressed primary | 13.73 |
| `color.action.secondary.bg` | `#FFFFFF` | outline/quiet button | — |
| `color.action.secondary.fg` | `#1B4D3E` | label on the secondary | 9.64 |
| `color.action.report.bg` | `#A9502C` | report button (accessible terracotta) | 5.43 (white) |
| `color.action.report.pressed` | `#9E4A28` | pressed report | 6.06 |
| `color.state.success.fg` | `#2E7D5B` | saved, online, granted | 5.00 |
| `color.state.success.bg` | `#E6F2EC` | success surface | text 13.93 |
| `color.state.warning.fg` | `#B45309` | attention, cache, weak GPS | 5.02 |
| `color.state.warning.bg` | `#FBF0E1` | attention surface | text 14.22 |
| `color.state.danger.fg` | `#B02A2A` | error, speeding, destructive | 6.54 |
| `color.state.danger.bg` | `#FBE9E9` | error surface | text 13.67 |
| `color.state.info.fg` | `#1D4ED8` | informational, timestamp link | 6.70 |
| `color.state.info.bg` | `#E8EFFD` | informational surface | text 13.87 |

The brand terracotta `#C86D44` is **decoration**: 3.67 against white, it fails as text. That is why the
report button uses `#A9502C`, which passes with a white glyph and label.

---

## 3. Color — dark theme (night)

Night is **not** inverted day. Surfaces step up in tone when floating; text warms to reduce halation;
saturated fills give way to a mid tone with a dark label.

| Token | Hex | Role | Contrast |
|---|---|---|---|
| `color.bg.app` | `#0F1715` | background (wet asphalt) | — |
| `color.bg.surface` | `#182421` | bars, sheets, cards | — |
| `color.bg.subtle` | `#1F332D` | selected, chip, field | text 11.95 |
| `color.bg.inverse` | `#F4F2EC` | toast/tooltip (inverted at night) | inverse text 16.26 |
| `color.bg.scrim` | `#000000` 55% | darken sheet | — |
| `color.text.primary` | `#F4F2EC` | body and heading | 14.29 |
| `color.text.secondary` | `#C6D0CC` | support | 10.12 |
| `color.text.muted` | `#9AA8A3` | metadata | 6.48 surface · 7.22 map |
| `color.text.on-inverse` | `#0F1715` | text on the inverse | 16.26 |
| `color.text.disabled` | `#5E6F69` | disabled (≥ 3:1) | 3.01 |
| `color.text.accent` | `#7FCFB4` | link/selected | 8.75 |
| `color.border.hairline` | `#263833` | divider | 1.29 |
| `color.border.strong` | `#6B7D77` | input border | 3.67 |
| `color.border.focus` | `#7FCFB4` | focus ring | 8.75 |
| `color.action.primary.bg` | `#3D997D` | primary | 5.24 (**dark label**) |
| `color.action.primary.fg` | `#0F1715` | label on the night primary | 5.24 |
| `color.action.primary.pressed` | `#4DB394` | pressed | 7.10 |
| `color.action.secondary.bg` | `#182421` | quiet | — |
| `color.action.secondary.fg` | `#7FCFB4` | label | 8.75 |
| `color.action.report.bg` | `#E07D52` | night report | 6.26 (**dark label**) |
| `color.action.report.pressed` | `#E58C63` | pressed | 7.16 |
| `color.state.success.fg` | `#45A87D` | success | 5.45 |
| `color.state.warning.fg` | `#EDA042` | attention | 7.39 |
| `color.state.danger.fg` | `#F26D6D` | error/speeding | 5.47 |
| `color.state.info.fg` | `#63B3ED` | informational | 7.82 |

**Night rule that is easy to get wrong:** a white label on `#3D997D` gives 3.47:1 and fails. The night
primary and report use the dark `color.action.*.fg`. The token pair exists so that nobody has to remember
this.

---

## 4. Map cartography

Map style is a token set: the same hex exists in each client's style JSON.

| Token | Day | Night | Note |
|---|---|---|---|
| `map.land` | `#EFEDE6` | `#121917` | base, slightly darker than `bg.app` |
| `map.water` | `#AFCBD4` | `#16303A` | flat, no gradient (battery) |
| `map.park` | `#D8E6CE` | `#1A2A22` | desaturated green, never the brand green |
| `map.building` | `#E4E0D6` | `#1B2622` | zoom ≥ 16 only |
| `map.road.major` | `#FFFFFF` | `#3A4743` | 4–8 px per zoom |
| `map.road.minor` | `#F7F5F0` | `#2A3532` | 2–4 px |
| `map.road.casing` | `#D9D4C7` | `#0C1210` | separates the road from the terrain |
| `map.label` | `#4C5754` | `#B9C6C1` | 7.50 / 10.12 on road |
| `map.label.halo` | `#FFFFFF` 80% | `#0F1715` 70% | legibility over any fill |

Honest note: the cartography uses tonal steps below 3:1 (`water` vs `land` 1.46; `road` vs `land` 1.17).
This is acceptable because the map is a continuous illustration and the structure comes from
outline/casing. What **requires** 3:1 is every interactive/semantic overlay (marker, accuracy circle, pin,
traffic line, route line, sign).

---

## 5. POI and hazards

POIs are `map.poi.*`. Each category has a fill and a glyph; the glyph is white in the day and dark at
night. The fill reaches 3:1 against `map.land` and the glyph 3:1 against the fill.

| Category | Day fill | Night fill | Glyph | Day vs land |
|---|---|---|---|---|
| `map.poi.fuel` | `#1B4D3E` | `#4FD1C5` | white / dark | 8.23 |
| `map.poi.charging` | `#1D4ED8` | `#63B3ED` | white / dark | 5.72 |
| `map.poi.parking` | `#6D28D9` | `#B794F4` | white / dark | 6.07 |
| `map.poi.food` | `#A9502C` | `#F6AD55` | white / dark | 4.63 |
| `map.poi.hazard` | `#B02A2A` | `#FEB2B2` | white / dark | 5.58 |
| `map.poi.police` | `#1E3A8A` | `#93C5FD` | white / dark | 8.84 |
| `map.poi.camera` | `#7F1D1D` | `#FCA5A5` | white / dark | 8.55 |
| `map.poi.traffic_light` | `#8A6D00` | `#E5C158` | white / dark | 4.20 |
| `map.poi.neutral` | `#4C5754` | `#9AA8A3` | white / dark | 6.41 |

Night fills were chosen for ≥ 3:1 against `map.land` `#121917` and use a dark glyph when the fill is light.
**Never** use color as the only code: each pin has its own glyph and, when two categories are similar
(hazard vs police), a distinct-weight outline.

---

## 6. Route and traffic

Defined from Milestone 1 so the map style stays stable; rendered from Milestone 3.

| Token | Day | Night | Contrast |
|---|---|---|---|
| `map.route` | `#2F6FEB` | `#5AA2FF` | 3.90 vs land day · 6.84 night |
| `map.route.casing` | `#FFFFFF` 90% | `#0F1715` 80% | border separation, not meaning |
| `map.route.alternative` | `#A9B8CC` | `#5B6B82` | 2.1 — always with a time bubble |
| `map.route.traveled` | `#9AA8A3` 60% | `#5E6F69` 60% | fades behind the vehicle |
| `map.traffic.slow` | `#B45309` | `#F6AD55` | 4.29 · 9.37 |
| `map.traffic.heavy` | `#A83232` | `#FF8787` | 5.66 · 7.70 |
| `map.traffic.stopped` | `#7F1D1D` | `#C53030` | 8.55 · 3.26 |

Traffic uses **width and dash pattern** as a second channel (dashed for stopped), for color-blind users.

**Route classification** (ratio = duration with traffic ÷ free-flow duration): < 1.15 light (green/blue);
1.15–1.40 moderate (orange); > 1.40 heavy (red). Per segment: < 60% of the free-flow speed = orange;
< 35% = red; < 15% = dark red.

---

## 7. Marker, accuracy and speed

| Token | Day | Night | Note |
|---|---|---|---|
| `map.vehicle.fill` | `#1B4D3E` | `#7FCFB4` | active vehicle icon |
| `map.vehicle.stroke` | `#FFFFFF` | `#0F1715` | outline to separate it from the map |
| `map.accuracy.fill` | `#1D4ED8` 18% | `#63B3ED` 22% | accuracy circle |
| `map.accuracy.stroke` | `#1D4ED8` 55% | `#63B3ED` 60% | border |
| `speed.normal.bg` | `#FFFFFF` | `#182421` | speedometer |
| `speed.normal.fg` | `#182420` | `#F4F2EC` | number |
| `speed.warning.fg` | `#B45309` | `#EDA042` | attention (L < v ≤ L+T) |
| `speed.over.bg` | `#E02424` | `#F05252` | speeding |
| `speed.over.fg` | `#FFFFFF` | `#0F1715` | number when speeding |
| `speed.limit.plate` | `#FFFFFF` | `#F4F2EC` | sign (red ring) |
| `speed.limit.ring` | `#B02A2A` | `#F26D6D` | ring |
| `speed.limit.text` | `#182420` | `#0F1715` | number |

Speedometer states: **normal** (v ≤ L), **attention** (L < v ≤ L+T, orange/amber number), **speeding**
(v > L+T, red background, 600 ms pulse), **severe** (v > L+20, 400 ms pulse and pulsing border), **no
limit** (sign hidden, never red). Entry after 2 s; exit after 1 s; 5 s grace period when the limit drops.

---

## 8. Typography

| Token | Value | Usage |
|---|---|---|
| `font.family` | Inter (web), Roboto (Android), SF (iOS) | geometric sans |
| `font.tabular` | feature `tnum` | speed, distance, ETA, money |
| `font.size.display` | 32 sp | maneuver distance |
| `font.size.title` | 24 sp | ETA, sheet title |
| `font.size.body` | 16 sp | body |
| `font.size.label` | 14 sp | label/support |
| `font.size.meta` | 12 sp | metadata/unit |
| `font.weight.regular` | 400 | body |
| `font.weight.medium` | 500 | label |
| `font.weight.bold` | 700 | number/highlight |
| `font.line-height.tight` | 1.1 | display |
| `font.line-height.body` | 1.4 | body |

Scale: ratio ~1.2. Speed/ETA/distance numbers in a **tabular font** so they do not "dance". Maneuver text
≥ 28 sp in navigation. Support the system text scale up to 200% without breaking critical screens;
truncate with an ellipsis only in a secondary road name.

---

## 9. Spacing, size and layout

| Token | Value |
|---|---|
| `space.1` | 4 px |
| `space.2` | 8 px |
| `space.3` | 12 px |
| `space.4` | 16 px |
| `space.5` | 24 px |
| `space.6` | 32 px |
| `space.7` | 48 px |
| `radius.sm` | 8 px |
| `radius.md` | 12 px |
| `radius.lg` | 20 px |
| `radius.pill` | 999 px |
| `touch.min` | 44×44 px |
| `touch.driving` | 56 px |
| `sheet.handle` | 32×4 px |
| `icon.sm` | 20 px |
| `icon.md` | 24 px |
| `icon.lg` | 28 px |
| `icon.xl` | 40 px |
| `report.grid.icon` | 72 px |

- Minimum target 44×44; 56 dp recommended in navigation.
- Safe areas: `env(safe-area-inset-*)` on the web, native insets on the others.
- A sheet never reaches 100% of the height; the marker stays visible.
- One primary action per surface, inside the zone reachable with one hand.
- Maneuver bar ~96 dp; mini-banner 40 dp; ETA bar 72 dp; speedometer ~64 dp; sign 56 dp.

---

## 10. Elevation, border and focus

| Token | Day | Night |
|---|---|---|
| `elevation.1` | `0 1px 2px #00000014` | `0 1px 2px #00000040` |
| `elevation.2` | `0 4px 12px #0000001F` | `0 4px 12px #00000059` |
| `elevation.3` | `0 8px 24px #00000029` | `0 8px 24px #00000073` |
| `border.width` | 1 px | 1 px |
| `border.focus.width` | 2 px + offset 2 px | same |
| `scrim` | `bg.scrim` | `bg.scrim` |

Focus always visible, including on the map and on a control over an image. Do not remove the outline
without a replacement.

---

## 11. Motion

| Element | Animation | Duration | Easing |
|---|---|---|---|
| Search entry | rises from the bottom | 300 ms | ease-out |
| Side menu | slides + dims | 250 ms | ease-out |
| Camera when choosing a destination | flight to frame | 700 ms | ease-in-out |
| Route drawing | traces origin→destination | 600 ms | ease-in-out |
| Route change | color + z-order | 200 ms | ease |
| Time bubble | scales 0.8→1 | 180 ms | ease-out |
| Dropping pin | fall + bounce | 200 ms | cubic-bezier(.3,1.5,.5,1) |
| Bottom sheet | snaps to 3 heights | 250 ms | spring |
| Navigation start | sheet descends, banner enters, camera tilts | 600 ms | ease-in-out |
| Maneuver change | banner leaves/enters | 200 ms | ease |
| Distance < 100 m | pulse 1.0↔1.08 | 500 ms loop | ease-in-out |
| ETA/time | vertical digit roll | 250 ms | ease-out |
| Vehicle | position/heading interpolation | 1 s between readings | linear |
| Stationary accuracy | breathes 1.0↔1.15 | 2 s loop | ease-in-out |
| Popup | rises 24 dp + fade | 250/180 ms | ease-out/in |
| Time bar | shrinks | popup duration | linear |
| Speed camera | blinks 1.0→1.2→1.0 | 600 ms loop | ease-in-out |
| Speeding | red background + pulse | 200 ms entry; 600 ms loop | ease |
| Sign change | pop 0.8→1.05→1.0 | 250 ms | ease-out |
| "+10" | rises and fades | 800 ms | ease-out |
| Report | icon "flies" to the map | 400 ms | ease-in-out |
| Arrival | flag scales + waves | 800 ms | spring |
| Recalculating | old line greys → new one draws | 300 + 500 ms | ease |
| Day ↔ Night | style cross-fade | 1 s | linear |

Good practices: GPU (`transform`/`opacity`); 60 fps in the speedometer/map, 30 fps in the rest; loops only
with the screen active; reduced motion swaps the pulse for a static change and the transition for a cut.

---

## 12. Icons

Semantic library in [`assets/icons/`](assets/icons/), with stable names and a per-platform mapping (see
[`assets/icons/README.md`](assets/icons/README.md)).

| Semantics | Web | Android | iOS |
|---|---|---|---|
| `vehicle-car` | Lucide `car` | Material `directions_car` | SF `car.fill` |
| `vehicle-truck` | Lucide `truck` | Material `local_shipping` | SF `truck.box.fill` |
| `vehicle-bus` | Lucide `bus` | Material `directions_bus` | SF `bus.fill` |
| `vehicle-motorcycle` | Lucide `bike` | Material `two_wheeler` | SF `motorcycle.fill` |
| `poi-fuel` | Lucide `fuel` | Material `local_gas_station` | SF `fuelpump.fill` |
| `poi-charging` | Lucide `zap` | Material `ev_station` | SF `bolt.car.fill` |
| `poi-parking` | Lucide `square-parking` | Material `local_parking` | SF `parkingsign` |
| `poi-food` | Lucide `utensils` | Material `restaurant` | SF `fork.knife` |
| `poi-lodging` | Lucide `bed` | Material `hotel` | SF `bed.double.fill` |
| `poi-restroom` | Lucide `accessibility` | Material `wc` | SF `figure.stand` |
| `poi-traffic-light` | Lucide `traffic-cone` | Material `traffic` | SF `trafficlight` |
| `hazard-police` | Lucide `shield` | Material `local_police` | SF `shield.fill` |
| `hazard-camera` | Lucide `camera` | Material `photo_camera` | SF `camera.fill` |
| `hazard-accident` | Lucide `triangle-alert` | Material `car_crash` | SF `car.2.fill` |
| `hazard-pothole` | Lucide `circle-dashed` | Material `warning` | SF `exclamationmark.triangle.fill` |
| `hazard-closure` | Lucide `ban` | Material `block` | SF `nosign` |
| `hazard-generic` | Lucide `triangle-alert` | Material `warning` | SF `exclamationmark.triangle.fill` |
| `ui-recenter` | Lucide `locate-fixed` | Material `my_location` | SF `location.fill` |
| `ui-report` | Lucide `message-square-warning` | Material `add_alert` | SF `exclamationmark.bubble.fill` |
| `ui-layers` | Lucide `layers` | Material `layers` | SF `square.3.layers.3d` |
| `ui-sound-on` | Lucide `volume-2` | Material `volume_up` | SF `speaker.wave.3.fill` |
| `ui-sound-alerts` | Lucide `bell-ring` | Material `notifications_active` | SF `bell.badge.fill` |
| `ui-sound-mute` | Lucide `volume-x` | Material `volume_off` | SF `speaker.slash.fill` |
| `ui-search` | Lucide `search` | Material `search` | SF `magnifyingglass` |
| `ui-mic` | Lucide `mic` | Material `mic` | SF `mic.fill` |
| `ui-settings` | Lucide `settings` | Material `settings` | SF `gearshape.fill` |
| `nav-turn-left` | Lucide `corner-up-left` | Material `turn_left` | SF `arrow.turn.up.left` |
| `nav-turn-right` | Lucide `corner-up-right` | Material `turn_right` | SF `arrow.turn.up.right` |
| `nav-straight` | Lucide `arrow-up` | Material `straight` | SF `arrow.up` |
| `nav-roundabout` | Lucide `rotate-cw` | Material `roundabout_right` | SF `arrow.trianglehead.2.clockwise.rotate.90` |
| `nav-arrive` | Lucide `flag` | Material `flag` | SF `flag.fill` |
| `nav-u-turn` | Lucide `undo-2` | Material `u_turn_left` | SF `arrow.uturn.left` |
| `status-speeding` | Lucide `gauge` | Material `speed` | SF `gauge.with.dots.needle.67percent` |

Rules:

- A decorative icon has `aria-hidden="true"`; an icon with an action has its own accessible name.
- The glyph is never the only label of a destructive control.
- Do not copy SVG from Waze, Organic Maps or a paid asset; use the platform package or this plan's semantic
  SVG.
- Base size 24; `stroke-width` 2; `stroke-linecap: round`.

---

## 13. Neutral implementation

| Platform | How it consumes |
|---|---|
| Web | CSS custom properties (`--color-bg-surface`) generated from the token set; Tailwind mapped to the names |
| Android | `values/colors.xml` + `Theme.Material3`; typography with `sp`; Material Symbols icons |
| iOS | `Color` in the asset catalog + `UIFont.preferredFont`; SF Symbols |

The token name is the contract; the value may vary when the platform requires it. A UI contract test
verifies that every token used exists in the three sets, and a snapshot asserts structure/aria, **never**
pixel.

---

## 14. Visual review checklist

- [ ] No raw hex in a component; tokens only.
- [ ] Day and night use the same layout and the same hierarchy.
- [ ] Text contrast ≥ 4.5:1 and semantic ≥ 3:1 in both themes.
- [ ] Color is not the only channel of category/state.
- [ ] Targets ≥ 44×44 (56 in navigation) and enough spacing.
- [ ] Focus visible on every control, including over the map.
- [ ] Reduced motion respected; loops only with the screen active.
- [ ] Critical numbers in a tabular font.
- [ ] Text scales up to 200% without breaking critical screens.
- [ ] An icon has an accessible name when actionable and `aria-hidden` when decorative.
- [ ] Logo and app icons use the SVGs from `assets/` without recoloring.
