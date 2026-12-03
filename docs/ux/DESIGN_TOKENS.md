# Pekwaab design tokens

Status: **draft for owner review** (Marco 1 baseline).
Owner: UX/UI lead. Consumers: `packages/ui-web`, `native/android`, `native/ios`.

This document is the single source of truth for color, typography, spacing, radii, elevation and
motion. It is **implementation-neutral**: it names tokens and states their contract, not a framework.
Every client maps the same semantic token names to its own platform primitive (CSS custom property,
Compose `ColorScheme`, SwiftUI `EnvironmentValues`); see [§12](#12-implementation-neutrality).

Related documents:

- `docs/ux/FLOWS.md` — states and transitions that consume these tokens.
- `docs/ux/WIREFRAMES.md` — screens where the tokens are applied.
- `docs/BRAND.md` — brand marks and the base brand palette this file extends.
- `docs/claude/PROMPT_APP_GPS_ESTILO_WAZE.md` §04.12 and §05.7 — the Waze-style reference values.

Source hierarchy when two documents disagree:

1. Owner decisions (`docs/design/DECISIONS.md`).
2. This document (it implements the brand, which the owner owns).
3. The Waze-style specification (UX reference, not the brand).

Where this document deliberately diverges from the Waze reference, the divergence is marked
**Divergence** with the reason. It is never silent.

---

## 1. Design principles

These are decisions, not aspirations. Each one rules out an option.

1. **The map is the content.** Chrome is matte, quiet and small; it never competes with geography,
   the vehicle marker or a hazard pin. If a control does not change what the driver sees or does in
   the next ten seconds, it does not float over the map.
2. **Sand and forest, not blue-and-white.** Pekwaab is a brand with a forest mark, a terracotta dot
   and a winding road. Day mode is a warm sand world; night mode is wet-asphalt green-black. We do
   not ship the default "white cards on a blue map" navigation look.
   **Divergence:** the Waze reference proposes a petro-blue maneuver banner (`#0E4D6B`). Pekwaab
   uses deep forest (`#113329`) instead, because the banner is the loudest surface in the product and
   it must read as Pekwaab. Same contrast class, different identity.
3. **Grayscale first.** Every screen must be readable with all hue removed. Color is reserved for
   meaning: brand action, hazard, speeding, traffic. A screen that depends on hue to be understood
   is a bug.
4. **One loud thing at a time.** At most one filled accent action per state. The report button is
   the only persistent "live" action on the map; everything else is a quiet surface.
5. **Numbers are typographic objects.** Speed, distance, ETA, time and counts use tabular numerals,
   are never animated with a rolling transition that delays reading, and never shrink below the
   sizes in [§4.2](#42-type-scale).
6. **Day and night are one layout with two palettes.** Never a second layout, never a second
   component tree. If a night mode needs a different structure, the structure is wrong.
7. **Contrast is a budget, not a suggestion.** 4.5:1 for text, 3:1 for meaningful non-text. We
   compute it, we record it, and we do not "eyeball" it.

---

## 2. Token tiers and naming

Three tiers. Components may only reference **semantic** tokens.

| Tier | Example | Who may use it |
|---|---|---|
| Primitive | `sand.50`, `forest.700`, `terracotta.600` | Palettes and the semantic tier only |
| Semantic | `color.text.primary`, `color.action.primary.bg`, `space.4`, `motion.duration.base` | Components, screens, platform themes |
| Component | `speedometer.bg`, `speedometer.fg`, `report-button.bg` | Only the named component |

Naming grammar: `<category>.<role>[.<property>][.<state>]`, lowercase, dot-separated.

- categories: `color`, `map`, `type`, `space`, `radius`, `border`, `elevation`, `motion`, `size`,
  `z`.
- roles are semantic, never visual: `text.primary` (not `text.gray800`), `action.report` (not
  `action.orange`), `state.danger.fg` (not `state.red`).
- states: `default`, `pressed`, `selected`, `disabled`, `focus`, `error`.
- a semantic token may alias another (`color.text.on-inverse -> sand.50`); components must not
  reach through the alias chain.

Numeric suffixes (`.1` … `.5`, `space.0` … `space.16`) are stable indices, never pixel values.

Alias shorthand: in prose, wireframes and review notes the `color.` prefix may be dropped
(`state.danger.fg`, `bg.surface`). In code the full name is mandatory, so a strip-search for
"danger" cannot silently match a component token.

---

## 3. Color

All values below are sRGB hex. Contrast columns are the WCAG 2.1 ratio computed against the named
background, using the standard relative-luminance formula. Ratios are quoted to two decimals so a
reviewer can re-derive them; the method is in [§3.9](#39-how-the-ratios-were-computed).

### 3.1 Light theme (day)

| Token | Hex | Role | Contrast |
|---|---|---|---|
| `color.bg.app` | `#F4F2EC` | Page/sheet backdrop behind cards (sand) | — |
| `color.bg.surface` | `#FFFFFF` | Bars, sheets, cards, popups | — |
| `color.bg.subtle` | `#E3ECE8` | Selected row, chip, inset field | text 13.28 |
| `color.bg.inverse` | `#113329` | Toast, tooltip, snackbar | inverse text 12.27 |
| `color.bg.scrim` | `#0F1715` @ 40% | Dim behind sheets and the profile drawer | — |
| `color.text.primary` | `#182420` | Body and titles | 16.01 on surface |
| `color.text.secondary` | `#3F4A47` | Supporting text, list sub-labels | 9.20 on surface |
| `color.text.muted` | `#5A6662` | Metadata, units, timestamps | 5.98 surface · 5.34 sand |
| `color.text.on-inverse` | `#F4F2EC` | Text on `bg.inverse` | 12.27 |
| `color.text.disabled` | `#8A9490` | Disabled label (exempt from 1.4.3, kept ≥ 3:1) | 3.13 |
| `color.text.accent` | `#1B4D3E` | Links, selected labels | 9.64 on surface |
| `color.border.hairline` | `#DCD8CE` | Card and divider line (decorative) | 1.42 |
| `color.border.strong` | `#7C8783` | Input boundary, switch track off, focusable edge | 3.72 |
| `color.border.focus` | `#1B4D3E` | 2 px focus ring + 2 px offset | 9.64 |
| `color.action.primary.bg` | `#1B4D3E` | Primary filled button, active vehicle chip | 9.64 (white text) |
| `color.action.primary.fg` | `#FFFFFF` | Label/icon on primary | 9.64 |
| `color.action.primary.pressed` | `#113329` | Pressed primary | 13.73 |
| `color.action.secondary.bg` | `#FFFFFF` | Outlined/quiet button | — |
| `color.action.secondary.fg` | `#1B4D3E` | Label on secondary | 9.64 |
| `color.action.report.bg` | `#A9502C` | Report button fill (accessible terracotta) | 5.43 (white) |
| `color.action.report.pressed` | `#9E4A28` | Pressed report | 6.06 |
| `color.state.success.fg` | `#2E7D5B` | Saved, online, granted | 5.00 on surface |
| `color.state.success.bg` | `#E6F2EC` | Success surface | text 13.93 |
| `color.state.warning.fg` | `#B45309` | Attention, cached data, weak GPS | 5.02 on surface |
| `color.state.warning.bg` | `#FBF0E1` | Warning surface | text 14.22 |
| `color.state.danger.fg` | `#B02A2A` | Errors, speeding text, destructive | 6.54 on surface |
| `color.state.danger.bg` | `#FBE9E9` | Error surface | text 13.67 |
| `color.state.info.fg` | `#1D4ED8` | Informational, offline timestamp link | 6.70 on surface |
| `color.state.info.bg` | `#E8EFFD` | Info surface | text 13.87 |

Brand accent as decoration only: `color.accent.terracotta` = `#C86D44`. It is **not** a text color
(3.67 against white fails 4.5:1) and **not** a fill for labelled controls. It may appear as a shape,
a dot, a hairline or an empty-state illustration. This is why `action.report` uses the darkened
`#A9502C`: the report button carries a white glyph **and** a label, so it must pass as text.

### 3.2 Dark theme (night)

Night is not "day inverted". Surfaces get lighter as they float; text gets warmer to reduce
halation; saturated fills are retired in favor of a mid-tone fill with dark text.

| Token | Hex | Role | Contrast |
|---|---|---|---|
| `color.bg.app` | `#0F1715` | Backdrop (wet asphalt) | — |
| `color.bg.surface` | `#182421` | Bars, sheets, cards | — |
| `color.bg.subtle` | `#1F332D` | Selected row, chip, inset field | text 11.95 |
| `color.bg.inverse` | `#F4F2EC` | Toast, tooltip (inverted at night) | inverse text 16.26 |
| `color.bg.scrim` | `#000000` @ 55% | Sheet dim | — |
| `color.text.primary` | `#F4F2EC` | Body and titles | 14.29 on surface |
| `color.text.secondary` | `#C6D0CC` | Supporting text | 10.12 on surface |
| `color.text.muted` | `#9AA8A3` | Metadata, units, timestamps | 6.48 surface · 7.22 map land |
| `color.text.on-inverse` | `#0F1715` | Text on `bg.inverse` | 16.26 |
| `color.text.disabled` | `#5E6F69` | Disabled label (kept ≥ 3:1) | 3.01 |
| `color.text.accent` | `#7FCFB4` | Links, selected labels | 8.75 on surface |
| `color.border.hairline` | `#263833` | Divider | 1.29 |
| `color.border.strong` | `#6B7D77` | Input boundary, focusable edge | 3.67 |
| `color.border.focus` | `#7FCFB4` | 2 px focus ring + 2 px offset | 8.75 |
| `color.action.primary.bg` | `#3D997D` | Primary filled button | 5.24 (**dark** label) |
| `color.action.primary.fg` | `#0F1715` | Label on night primary | 5.24 |
| `color.action.primary.pressed` | `#4DB394` | Pressed | 7.10 |
| `color.action.secondary.bg` | `#182421` | Quiet button | — |
| `color.action.secondary.fg` | `#7FCFB4` | Label on quiet button | 8.75 |
| `color.action.report.bg` | `#E07D52` | Report fill at night | 6.26 (**dark** label) |
| `color.action.report.pressed` | `#E58C63` | Pressed | 7.16 |
| `color.state.success.fg` | `#45A87D` | Saved, online | 5.45 on surface |
| `color.state.warning.fg` | `#EDA042` | Attention, cached data | 7.39 on surface |
| `color.state.danger.fg` | `#F26D6D` | Errors, destructive | 5.47 on surface |
| `color.state.info.fg` | `#63B3ED` | Informational | 7.82 on map land |

**Night rule that is easy to get wrong:** a white label on `#3D997D` is 3.47:1 and fails. Night
primary and report buttons use `color.action.*.fg` = dark. Day primary uses white. The token pair
exists precisely so nobody has to remember this.

### 3.3 Map cartography

The map style is a separate concern from chrome, but it is a token set: the same hex must exist in
every client's style JSON.

| Token | Day | Night | Notes |
|---|---|---|---|
| `map.land` | `#EFEDE6` | `#121917` | Base fill, slightly deeper than `bg.app` so cards separate |
| `map.water` | `#AFCBD4` | `#16303A` | Flat, no gradient (battery) |
| `map.park` | `#D8E6CE` | `#1A2A22` | Desaturated green, never brand green |
| `map.building` | `#E4E0D6` | `#1B2622` | Only at zoom ≥ 16 |
| `map.road.major` | `#FFFFFF` | `#3A4743` | 4–8 px by zoom |
| `map.road.minor` | `#F7F5F0` | `#2A3532` | 2–4 px |
| `map.road.casing` | `#D9D4C7` | `#0C1210` | Separates road from land |
| `map.label` | `#4C5754` | `#B9C6C1` | 7.50 / 10.12 on road fill |
| `map.label.halo` | `#FFFFFF` @ 80% | `#0F1715` @ 70% | Legibility over any fill |

**Honest accessibility note.** Cartography uses tonal steps below 3:1 (`water` vs `land` is 1.46,
`road` vs `land` is 1.17). That is normal and acceptable: the map is a continuous illustration, not
a control, and coastlines/road casings carry the structure. The rule that does bind is that every
**interactive or semantic** overlay drawn on the map — vehicle marker, accuracy circle, POI pin,
traffic line, route line, speed-limit sign — meets 3:1 against the surface it sits on. Those are
listed in §3.4–§3.7.

### 3.4 POI and hazard palette

POIs are `map.poi.*`. Each category has a fill and a glyph; the glyph is white in day mode and the
dark surface color in night mode. Fill colors must reach 3:1 against `map.land` and the glyph must
reach 3:1 against its fill.

| Category | Day fill | Night fill | Glyph | Day fill vs land |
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

Night fills are chosen for ≥ 3:1 against `map.land` `#121917` (measured 7.3–10.4 for the set) and
use a dark glyph (`#0F1715`) where the fill is light.

**Color is never the only code for a category.** Every pin also carries a distinct glyph and, where
two categories are similar (hazard vs police), a distinct outline weight. A color-blind driver must
still separate them. This is a WCAG 1.4.1 requirement, not a nicety.

### 3.5 Route and traffic (reserved — later milestones)

Defined now so the map style is stable when Marco 3–5 arrive. Not rendered in Marco 1.

| Token | Day | Night | Contrast |
|---|---|---|---|
| `map.route` | `#2F6FEB` | `#5AA2FF` | 3.90 vs day land · 6.84 vs night land |
| `map.route.casing` | `#FFFFFF` @ 90% | `#0F1715` @ 80% | edge separation, not meaning |
| `map.route.alternative` | `#A9B8CC` | `#5B6B82` | 2.1 — always paired with a time bubble |
| `map.route.travelled` | `#9AA8A3` @ 60% | `#5E6F69` @ 60% | fades after the vehicle |
| `map.traffic.slow` | `#B45309` | `#F6AD55` | 4.29 · 9.37 |
| `map.traffic.heavy` | `#A83232` | `#FF8787` | 5.66 · 7.70 |
| `map.traffic.stopped` | `#7F1D1D` | `#C53030` | 8.55 · 3.26 |

Traffic uses **width and dash as a second channel** (dash for stopped), so a red-green color-blind
driver reads congestion without hue.

### 3.6 Vehicle marker and accuracy

| Token | Day | Night | Contract |
|---|---|---|---|
| `map.vehicle.body` | `#1B4D3E` | `#7FCFB4` | 8.23 / 9.76 vs land; the highest-contrast object on the map |
| `map.vehicle.glyph` | `#FFFFFF` | `#0F1715` | 9.64 / 9.96 on the body |
| `map.vehicle.heading` | `#FFFFFF` | `#0F1715` | Direction wedge, 12 dp, always visible |
| `map.vehicle.stale` | `#8A9490` | `#5E6F69` | No fix / stale: desaturated, never animated |
| `map.accuracy.fill` | `#1D4ED8` @ 12% | `#63B3ED` @ 12% | Radius in meters, not decoration |
| `map.accuracy.edge` | `#1D4ED8` @ 35% | `#63B3ED` @ 35% | 1 px |

The vehicle marker is the one place we allow a "signature" flourish: a soft forest disc with a
heading wedge, drawn at 44 dp with a 3 dp white ring so it survives any map fill. It is the product's
memorable element; nothing else on the map is allowed to compete with it.

### 3.7 Speed limit and speeding

Component tokens, because these two objects are read at 100 km/h.

| Token | Day | Night | Contract |
|---|---|---|---|
| `speedometer.bg` | `#FFFFFF` | `#182421` | 64 dp disc, 1 px `border.hairline` |
| `speedometer.fg` | `#182420` | `#F4F2EC` | Number, 28–32 sp, tabular |
| `speedometer.unit` | `#5A6662` | `#9AA8A3` | "km/h", 11 sp |
| `speedometer.ring` | `#DCD8CE` | `#263833` | 2 px default ring |
| `speedometer.attention.fg` | `#B45309` | `#EDA042` | Number, `L < v ≤ L+T` |
| `speedometer.attention.ring` | `#B45309` | `#EDA042` | 3 px ring (3.0:1+ against surface) |
| `speedometer.speeding.bg` | `#C23B3B` | `#C23B3B` | Fill for `v > L+T` |
| `speedometer.speeding.fg` | `#FFFFFF` | `#FFFFFF` | 5.27 on the fill, both themes |
| `speedometer.severe.ring` | `#F87171` | `#F87171` | 4 px animated ring, 5.78 on night surface |
| `speedlimit.sign.bg` | `#FFFFFF` | `#F4F2EC` | 56 dp disc, Brazil/EU style |
| `speedlimit.sign.ring` | `#C23B3B` | `#B02A2A` | 6 px red annulus, 4.50 vs day land |
| `speedlimit.sign.fg` | `#182420` | `#182420` | Number, 20 sp bold |
| `speedlimit.sign.temporary` | `#F2C200` @ 4 px | `#F2C200` @ 4 px | Extra annulus for school/works/rain |
| `speedlimit.sign.blink` | — | — | Opacity 1 ↔ 0.5, **only** in speeding |

The full state table (conditions, debounce, sound, haptics, reduced motion) is in
[§10](#10-speed-limit-and-speeding-states).

### 3.8 Color-independence rules

1. No state is encoded by hue alone. Speeding also changes the numeral color **and** adds a ring
   **and** (in severe) a wider border; cached data also carries a timestamp icon; offline also
   carries the word "offline" in the banner.
2. Do not use the brand accent for two different meanings. Terracotta means "report a road event".
   It never means "error" and never means "selected".
3. Red is reserved for danger, speeding and destructive confirmation. It is not used for cancel.
4. Success green is for confirmed/complete states only, never for "normal driving".

### 3.9 How the ratios were computed

Standard WCAG 2.1 relative luminance: linearize each sRGB channel
(`c/12.92` if `c ≤ 0.04045`, else `((c+0.055)/1.055)^2.4`), apply `0.2126R + 0.7152G + 0.0722B`,
then `(L_hi + 0.05) / (L_lo + 0.05)`. Every ratio in this document was produced by that script over
the literal hex pairs above, not estimated. A token change is expected to be accompanied by the new
computed ratio in the same change.

---

## 4. Typography

### 4.1 Families

**Decision: one UI family per platform (the system sans), plus Montserrat for brand moments.**

| Token | Value | Use |
|---|---|---|
| `type.family.ui` | `-apple-system, "SF Pro Text", "Roboto", system-ui, sans-serif` | Everything functional: labels, list rows, numbers, buttons |
| `type.family.brand` | `"Montserrat", sans-serif`, weights 700/800 | Wordmark, first-run and empty-state headlines, About screen |
| `type.family.mono` | `ui-monospace, "SF Mono", "Roboto Mono", monospace` | Coordinates in the debug/advanced sheet only |

Why not Montserrat everywhere: Montserrat's default figures are proportional and its lowercase is
wide, which costs legibility at a glance and breaks the alignment of the speedometer, distance and
ETA. The system sans gives native tabular numerals, correct optical sizing, no webfont blocked paint,
and platform-idiomatic rendering. Pekwaab's identity is carried by the mark, the sand/forest palette
and the vehicle marker — not by a font that would degrade the one thing a driver reads at 100 km/h.

**Divergence:** the Waze reference names Inter/Roboto/SF as examples. We take SF/Roboto (already the
system font) and drop Inter as a fourth dependency; swapping to Inter later means changing exactly
one token.

### 4.2 Type scale

Base 16 px (1 rem). Sizes are logical points; each platform applies its own density.

| Token | Size | Line height | Weight | Tracking | Use |
|---|---|---|---|---|---|
| `type.display` | 40 | 44 (1.10) | 700 | −0.02 em | Empty-state and first-run headline only |
| `type.title` | 28 | 34 (1.21) | 700 | −0.01 em | Sheet title, "Settings" |
| `type.heading` | 22 | 28 (1.27) | 600 | −0.01 em | Section header, vehicle name in detail |
| `type.numeric.lg` | 32 | 36 (1.13) | 700 | 0 | Speedometer number, maneuver distance (later) |
| `type.numeric.md` | 24 | 28 (1.17) | 700 | 0 | ETA time (later), active value |
| `type.body` | 17 | 24 (1.41) | 400 | 0 | List row title, paragraph |
| `type.body.strong` | 17 | 24 (1.41) | 600 | 0 | Emphasis inside a row |
| `type.label` | 15 | 20 (1.33) | 500 | 0 | Button label, switch label, chip |
| `type.caption` | 13 | 18 (1.38) | 400 | 0 | Secondary line, address, helper text |
| `type.micro` | 11 | 14 (1.27) | 500 | 0.01 em | Unit suffix, badge count |

Rules:

- No label below 13 sp except the unit suffix of a number (11 sp) and a badge count. Nothing a driver
  must read is below 15 sp.
- `type.body` line height 1.41, not 1.75: this is a glance-readable interface, not an article. Reading
  paragraphs (About, privacy) use 17/26.
- Sentence case everywhere. **No all-caps labels.** Uppercase destroys word shape, which is exactly
  what a driver uses when glancing. Small section headers use `type.micro` + `text.muted`, not caps.
- Never use more than one letter-spacing value per screen. Negative tracking is only for
  `display`/`title`/`heading`.
- Font weight is not used to fake hierarchy on numbers: size and surface do that.

### 4.3 Numerals

- Every number that can change while the user watches uses `font-variant-numeric: tabular-nums`
  (`FeatureSetting` for Compose, `.monospacedDigit()` for SwiftUI): speed, limit, distance, ETA, clock,
  countdown, price, kWh.
- No slashed zero. No old-style figures. No decimal commas invented in code — the localization
  catalog supplies the separator.
- A value that changes must not reflow its container. Reserve width with `min-width` in the number's
  own em units.

### 4.4 Text scaling, truncation, localization

| Rule | Value |
|---|---|
| Minimum supported text scale | 100% to 200% without loss of function |
| At 200% | Numbers grow, containers grow, layout reflows; a row may become two lines; no text clips |
| Truncation | Only addresses and place names, single line, tail ellipsis. **Never** truncate a speed, limit, distance, ETA or error message |
| Localization expansion | Allocate +30% width for labels in German/Portuguese; button labels wrap to two lines rather than shrink |
| RTL | Layout mirrors; numbers and map do not |

---

## 5. Spacing, sizing and layout

### 5.1 Space scale

4-point scale. No other values. `space.0` = 0 is legitimate for deliberate flush alignment.

| Token | px | Typical use |
|---|---|---|
| `space.0` | 0 | flush |
| `space.1` | 4 | icon-to-label, badge inset |
| `space.2` | 8 | inside a chip, tight pairs |
| `space.3` | 12 | list row vertical padding (compact) |
| `space.4` | 16 | screen side gutter, card padding |
| `space.5` | 20 | sheet horizontal padding |
| `space.6` | 24 | between groups inside a card |
| `space.8` | 32 | between sections |
| `space.10` | 40 | sheet top padding above a title |
| `space.12` | 48 | empty-state block spacing |
| `space.16` | 64 | full-bleed empty-state top offset |

Grouping rule: the gap **between** groups is at least 2× the gap **within** a group. A settings list
of rows uses `space.3` inside and `space.6` between sections.

### 5.2 Touch targets

| Token | Value | Applies to |
|---|---|---|
| `size.touch.min` | 44 × 44 | absolute floor, every interactive element (WCAG 2.5.5) |
| `size.touch.map` | 48 × 48 | anything floating over the map |
| `size.touch.primary` | 56 × 56 | report button, search bar height, primary buttons |
| `size.touch.spacing` | 8 | minimum gap between two targets so a thumb cannot bridge them |
| `size.icon.sm` | 16 | inline in text |
| `size.icon.md` | 20 | list row leading icon |
| `size.icon.lg` | 24 | map control, sheet header |
| `size.icon.xl` | 28 | POI pin glyph; 32 during navigation (later milestone) |

A visual icon may be 24 dp inside a 48 dp hit area. The hit area is the contract, not the glyph.
Map controls keep 12 dp of inset from the safe area so a palm does not trigger them.

### 5.3 Safe areas and insets

| Token | Platform value | Contract |
|---|---|---|
| `inset.status.top` | safe-area top (iOS 47–59, Android status 24–32) | Top controls sit below it, never in it |
| `inset.gesture.bottom` | safe-area bottom (iOS 34, Android 24–48) | Bottom controls sit above it |
| `inset.map.controls` | `space.3` (12) | Map-fixed controls offset from safe edges |
| `inset.sheet.grabber` | `space.3` + 4 | Sheet handle gap below the top edge |
| `inset.screen` | `space.4` (16) | Horizontal content gutter; sheets use `space.5` (20) |

The map itself is **full-bleed edge to edge, under both insets**. Only controls respect the insets.
Never letterbox the map to "protect" the status bar.

### 5.4 Sheets

| Token | Value | Contract |
|---|---|---|
| `sheet.radius` | 24 top corners only | Bottom sheet |
| `sheet.snap.peek` | 30% viewport | Vehicle picker, permission recovery |
| `sheet.snap.half` | 55% | POI layer sheet, permission explain |
| `sheet.snap.full` | 92% | Settings general, vehicles list, vehicle editor, POI visibility |
| `sheet.grabber` | 40 × 4, radius full | Always visible; the only affordance for drag-to-dismiss |
| `sheet.scrim` | `color.bg.scrim` | Tap scrim = dismiss, except when a form is dirty (then confirm) |

Sheet height never exceeds 92% so the vehicle marker and the map remain partially visible: the user
must never lose the sense of place while changing a setting.

### 5.5 Layout grid

- Single column. No multi-column layouts above the fold.
- Max content width 480 dp on tablets/desktop; beyond that, the sheet is centered over the map with
  the map visible on both sides.
- Alignment: left. Values and numbers right-align only inside a two-column settings row (label left,
  value right).
- One primary action per state, bottom-right or bottom-full-width; secondary actions are quiet.

---

## 6. Radii and borders

| Token | Value | Use |
|---|---|---|
| `radius.xs` | 4 | badge, tiny tag |
| `radius.sm` | 8 | chip, input inner, icon button |
| `radius.md` | 12 | list row hover/target, thumbnail |
| `radius.lg` | 16 | card, floating control |
| `radius.xl` | 20 | popup card, banner |
| `radius.sheet` | 24 | bottom sheet top corners |
| `radius.pill` | 999 | search bar (height/2), switch, chip |
| `radius.circle` | 50% | speedometer, limit sign, map control |

Border widths are a separate scale from border colors:

| Width token | Value | Pairs with | Use |
|---|---|---|---|
| `border.width.hairline` | 1 px | `color.border.hairline` | Card and divider |
| `border.width.focus` | 2 px | `color.border.focus` | Focus ring, input on focus |
| `border.width.strong` | 2 px | `color.border.strong` | Selected row, input boundary at rest |
| `border.width.severe` | 4 px | `speedometer.severe.ring` | Severe speeding only |

No other widths exist.

Rule: a card over the map **always** has a shadow (§7) plus a 1 px hairline. A 1 px hairline alone
is only 1.27:1 against sand (1.42:1 against white) and disappears on a busy map.

---

## 7. Elevation and shadow

Shadows are transparent dark, never opaque gray. Day shadows are warmer and slightly stronger;
night shadows are weaker because surface lightness carries elevation at night.

| Token | Day value | Night value | Use |
|---|---|---|---|
| `elevation.1` | `0 1px 2px rgba(24,36,32,0.08)` | `0 1px 2px rgba(0,0,0,0.40)` | Chips, inline controls, switch thumb |
| `elevation.2` | `0 2px 6px rgba(24,36,32,0.10), 0 1px 2px rgba(24,36,32,0.06)` | `0 2px 8px rgba(0,0,0,0.45)` | Floating map control, speedometer |
| `elevation.3` | `0 8px 20px rgba(24,36,32,0.14), 0 2px 4px rgba(24,36,32,0.08)` | `0 8px 24px rgba(0,0,0,0.55)` | Search bar, popup card, banner |
| `elevation.4` | `0 16px 40px rgba(24,36,32,0.20)` | `0 16px 48px rgba(0,0,0,0.65)` | Bottom sheet, modal |
| `elevation.inset` | `inset 0 1px 0 rgba(255,255,255,0.6)` | `inset 0 1px 0 rgba(255,255,255,0.04)` | Reads as a raised edge on a surface |

Rules:

- Elevation encodes layering, not importance. Two elements at the same layer share one elevation.
- At night, prefer a lighter surface (`bg.subtle`) over a bigger shadow; shadows on a dark map turn
  into mud.
- A shadow never appears on a scrolling list item.

---

## 8. Iconography

| Rule | Value |
|---|---|
| Families | Lucide (web), Material Symbols (Android), SF Symbols (iOS) — all free, per `AGENTS.md` |
| Style | Outline, 1.5 px stroke at 24 dp. One family per screen; never mix filled and outline in the same row |
| Sizes | `size.icon.sm` 16, `md` 20, `lg` 24, `xl` 28 |
| Color | `color.text.primary` or `muted`; a colored icon means state (hazard, success), never decoration |
| Labeling | Every icon-only control has an accessible name. Icons that are not universal (layers, report) carry a text label on first use or a persistent one |
| Alignment | Optical, centered on the cap height of the adjacent text, not on the line box |
| Glyph, not emoji | No emoji as UI icons. The mark uses vector assets from `assets/` |

---

## 9. Motion

### 9.1 Duration and easing tokens

| Token | Value | Use |
|---|---|---|
| `motion.duration.instant` | 100 ms | Press feedback, ripple |
| `motion.duration.quick` | 150 ms | Number transition, toggle thumb |
| `motion.duration.base` | 200 ms | Popup enter, banner swap, color state change |
| `motion.duration.moderate` | 250 ms | Sheet snap, toast, layer chip select |
| `motion.duration.slow` | 300 ms | Sheet enter/exit, popup exit |
| `motion.duration.slower` | 500 ms | Recenter camera flight, route draw |
| `motion.duration.mapfly` | 700 ms | Camera framing a selected place (reserved, later milestone) |
| `motion.duration.theme` | 1000 ms | Day ↔ night cross-fade |
| `motion.duration.loop.pulse` | 600 ms | Speeding pulse, 1.00 ↔ 1.06 |
| `motion.duration.loop.severe` | 400 ms | Severe speeding pulse |
| `motion.duration.loop.breathe` | 2000 ms | Accuracy circle at rest, 1.00 ↔ 1.15 |

| Token | Value | Character |
|---|---|---|
| `motion.ease.standard` | `cubic-bezier(0.2, 0, 0, 1)` | Default; decelerating, calm |
| `motion.ease.enter` | `cubic-bezier(0.05, 0.7, 0.1, 1)` | Elements arriving (sheet, popup) |
| `motion.ease.exit` | `cubic-bezier(0.3, 0, 0.8, 0.15)` | Elements leaving; faster than enter |
| `motion.ease.inout` | `cubic-bezier(0.65, 0, 0.35, 1)` | Camera flights, theme cross-fade |
| `motion.ease.spring` | `cubic-bezier(0.34, 1.4, 0.64, 1)` | Sheet snap, vehicle marker settle; overshoot ≤ 4% |
| `motion.ease.linear` | `linear` | Progress rings and time bars only |

Rule: exit is always shorter or equal to enter. Nothing bounces more than once.

### 9.2 Interaction map

| Interaction | Duration | Easing | Property |
|---|---|---|---|
| Button press | `instant` | standard | scale 0.97, opacity |
| Switch toggle | `quick` | standard | thumb translate |
| Chip select | `moderate` | standard | background + check opacity |
| Sheet open | `slow` | enter | translateY |
| Sheet snap | `moderate` | spring | translateY |
| Sheet dismiss | `base` | exit | translateY |
| Popup enter | `base` | enter | translateY 24 dp + opacity |
| Popup exit | `quick` | exit | translateY 24 dp + opacity |
| Banner change | `base` | standard | old up, new in from below |
| Camera recenter | `slower` | inout | center + zoom |
| Day/night switch | `theme` | linear | cross-fade map style + UI palette |
| Speed number change | `quick` | standard | opacity only (no roll) |
| Speeding enter | `base` | standard | background white → `#C23B3B` |
| Speeding exit | `slow` | standard | background red → normal |
| Toast in / out | `moderate` / `base` | enter / exit | translateY + opacity |

Only `transform` and `opacity` are animated. Never animate layout, width/height, top/left, or a
shadow blur. A number that changes is not animated with a roll.

### 9.3 Reduced motion

`prefers-reduced-motion: reduce` (web), `Settings.Global.ANIMATOR_DURATION_SCALE = 0` (Android),
`UIAccessibility.isReduceMotionEnabled` (iOS) switches the product into **reduced motion mode**:

| Normal | Reduced |
|---|---|
| Speeding pulse loop | Static red fill, ring unchanged (state still unmistakable) |
| Severe pulse loop | Static red fill + 4 px ring |
| Accuracy circle "breathe" | Static circle |
| Camera flight | Instant jump (≤ 100 ms opacity cross-fade) |
| Sheet slide | Cross-fade 150 ms, no translate |
| Day/night cross-fade 1 s | 150 ms opacity cross-fade |
| Traffic pulse | Static color |
| Number roll / digit animation | Disabled everywhere (already disabled by default) |
| Loops in general | Disabled; no infinite animation may run |

Essential feedback survives: a color change, a ring, a text change. Reduced motion is never an
excuse to remove the **state**; it only removes the motion.

### 9.4 Performance and battery budget

| Rule | Value |
|---|---|
| Frame rate | 60 fps for map and speedometer, 30 fps for the rest |
| Animated properties | `transform`, `opacity` only |
| Infinite loops | Allowed only while the screen is visible and only for: accuracy circle (when no fix), speeding pulse (when speeding). Both stop on background |
| Map style cross-fade | One 1 s transition, never a per-frame palette recalculation |
| Wake lock | Held only while a position is being followed or navigating; released on background |
| No animation on scroll-mounted content | Map controls appear instantly, not with a staggered entrance |

---

## 10. Speed limit and speeding states

Data contract: `L` = speed limit in km/h (or mph after unit conversion), `v` = smoothed GPS speed,
`T` = tolerance from Settings (0, 5, 10 km/h or 10%; default **5 km/h**).

If `L` is unknown, the sign is **hidden** and the speedometer stays in Normal forever. Never render
`0`, `--` or an estimate.

### 10.1 State table

| State | Condition | Speedometer | Limit sign | Sound | Haptic |
|---|---|---|---|---|---|
| Normal | `v ≤ L` | `speedometer.bg/fg` | Normal, `speedlimit.sign.*` | none | none |
| Attention | `L < v ≤ L+T` | Number `attention.fg`, ring `attention.ring` 3 px | Normal | none | none |
| Speeding | `v > L+T` for ≥ 2 s | Fill `#C23B3B`, white number, pulse 1.00↔1.06 @ 600 ms | Alternates opacity 1↔0.5, or a thick red ring (one of the two, not both) | Double beep ~1 kHz, 2×120 ms, 80 ms gap | One 80 ms vibration on entry |
| Severe | `v > L+20` (or +20%) | As Speeding, pulse @ 400 ms, 4 px `severe.ring` | Faster blink | Beep every 3 s | None extra |
| No limit | `L` unknown | Normal styling, never red | Hidden | none | none |

Exit rules (these are the ones that get faked wrong):

- Enter Speeding only after `v > L+T` **continuously for 2 s**; GPS noise must not trigger it.
- Leave Speeding only after `v ≤ L+T` **for 1 s**; do not flicker at the threshold.
- When `L` drops (80 → 60), grant a **5 s grace** before any alert, and do not play sound during it.
  The visual may still show Attention after the grace starts.
- After a speed-limit change, the sign animates with a 250 ms pop (0.80 → 1.05 → 1.00); the number
  cross-fades in 150 ms.

### 10.2 Reduced motion and sound modes

| Mode | Behavior |
|---|---|
| Reduced motion | No pulse, no blink. Static red fill + static 4 px ring. The state remains unmistakable. |
| Sound: Normal | Speeding beep plays |
| Sound: Alerts only | Speeding beep **still plays** (it is a safety alert) |
| Sound: Mute | No beep, no voice. Visual state unchanged |
| Voice | Optional "Reduce speed" on the first alert per road segment only |
| Haptics off | No vibration; visuals unchanged |

### 10.3 The cluster

```text
          ┌──────────┐
          │  ( 60 )  │  limit sign 56, above the speedometer
          │  SPEED   │  hidden when L is unknown
          └──────────┘
     ┌────────────┐
     │    62      │  speedometer 64, number 28-32 tabular
     │   km/h     │  unit 11, secondary
     └────────────┘
```

Minimum separation between the cluster and the ETA bar / bottom safe area: `space.3` (12). Nothing
is ever drawn on top of the cluster — not a toast, not a popup, not a sheet.

---

## 11. Accessibility contract

| Requirement | Rule in this system |
|---|---|
| Text contrast (WCAG 1.4.3) | ≥ 4.5:1 for text below 24 px / 18.66 px bold; ≥ 3:1 for large text |
| Non-text contrast (1.4.11) | ≥ 3:1 for controls, focus rings, and semantic map overlays |
| Color alone (1.4.1) | Never: every color state has a second channel (icon, ring, text, width, dash) |
| Text scaling (1.4.4) | 200% with no loss of content or function |
| Reflow (1.4.10) | Single column at 320 dp width; sheets full width |
| Target size (2.5.5) | 44 × 44 minimum, 48 over the map, 8 dp separation |
| Focus visible (2.4.7) | `border.focus` 2 px + 2 px offset, both themes |
| Keyboard (2.1.1) | Web/desktop: every control reachable, visible focus, Escape closes a sheet, no keyboard trap |
| Motion (2.3.3) | Reduced-motion mode per §9.3, no auto-playing loop |
| Timing | No session timeout; a popup with a countdown has a visible time bar and a safe default |
| Error identification (3.3.1) | Error text names the field and the fix, in `state.danger.fg`, next to the field |
| Consistent help | Permission and offline recovery always appear in the same place: the banner, then a sheet |
| Screen reader | Map has a text summary ("Map, vehicle 320 m from Rua X, heading north"); every overlay is labeled; decorative cartography is not announced |
| Touch exploration | A POI pin tap target includes a 44 dp invisible halo, not just the 28 dp glyph |

**Non-negotiable product rule.** A control that cannot work (no GPS fix, permission denied, offline
search) is not silently disabled. It stays enabled, explains why the action cannot complete, and
offers the fix (open settings, retry, use map center). This is `docs/REQUIREMENTS.md` R20 and it
overrides the visual convenience of a greyed-out button.

---

## 12. Implementation neutrality

The token names are the contract. Each platform maps them once, in one file.

```css
/* packages/ui-web: tokens.css */
:root {
  --pw-color-bg-surface: #FFFFFF;
  --pw-color-text-primary: #182420;
  --pw-space-4: 16px;
  --pw-radius-xl: 20px;
  --pw-motion-duration-base: 200ms;
  --pw-motion-ease-standard: cubic-bezier(0.2, 0, 0, 1);
}
[data-theme="night"] {
  --pw-color-bg-surface: #182421;
  --pw-color-text-primary: #F4F2EC;
}
```

```kotlin
// native/android: theme/tokens
object PwTokens {
    val surface = Color(0xFF182421)
    val textPrimary = Color(0xFFF4F2EC)
    val space4 = 16.dp
    val radiusXl = 20.dp
    val motionBase = 200
}
```

```swift
// native/ios: DesignTokens
enum Pw {
    static let surface = Color(hex: 0x182421)
    static let textPrimary = Color(hex: 0xF4F2EC)
    static let space4: CGFloat = 16
    static let radiusXl: CGFloat = 20
    static let motionBase: Double = 0.2
}
```

Constraints on the mapping:

1. No component hardcodes a hex, a px value outside the scales, or a duration outside the tokens.
2. A value that exists in this document must not be re-derived locally.
3. Platform chrome (status bar, navigation bar, system sheets) is themed from `color.bg.app` and
   `color.text.primary`; do not leave a white system bar over a night map.
4. If a platform cannot express a token (e.g. blur for the sheet), the fallback is the nearest solid
   surface token, documented in the client's token file — not a new color.
5. Adding a token requires a contrast line in this document.

---

## 13. Brand surface audit

Applied to the Marco 1 surfaces, so this document is testable rather than aspirational:

| Surface | Grayscale readable | One loud element | Contrast ok | Notes |
|---|---|---|---|---|
| HOME map day | yes | vehicle marker / report button | yes | report is the only saturated fill |
| HOME map night | yes | vehicle marker (mint) | yes | report uses dark label |
| Waiting for GPS | yes | banner | yes | grey marker, never animated |
| Permission denied | yes | recovery sheet primary | yes | explain, never disabled-only |
| POI layer sheet | yes | selected chips | yes | selection uses fill + check, not hue |
| Settings list | yes | active vehicle row | yes | value right-aligned, label left |
| Vehicle form | yes | Save button | yes | error at the field, `state.danger.fg` |
| Speed cluster | yes | red fill when speeding | yes | second channel: ring/scale |

---

## 14. Open questions for the owner

Defaults apply until answered; none blocks Marco 1.

| ID | Question | Default if unanswered |
|---|---|---|
| T1 | Should the day map keep the warm sand land, or a neutral gray for a more "professional" look? | Keep sand: it is the brand's daylight identity |
| T2 | Night accented red for severe speeding: keep a bright ring or dim it? | Keep `#F87171` ring: safety over aesthetics |
| T3 | Do we ever ship Montserrat for numerals if the brand team insists? | No: tabular system numerals only |
| T4 | Should the report button show a text label at all times, or icon-only after first use? | Persistent label: it is the only persistent action on the map |

---

## 15. Changelog

| Date | Change |
|---|---|
| 2026-12-03 | First version. Marco 1 tokens plus reserved route/traffic sets; contrasts computed and recorded |
