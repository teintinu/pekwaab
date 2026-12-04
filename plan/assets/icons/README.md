# Icon library

**Attachment to [`SPECs.md`](../../SPECs.md).** 33 semantic SVG icons, 24×24, `currentColor`, ready for
the PWA and as a shape reference for Android and iOS.

Open the gallery at [`preview.html`](preview.html).

## Format

```html
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
     stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <!-- path -->
</svg>
```

- Color inherited from `color`; works in day and night without editing.
- `fill: none` and round stroke; no gradient, shadow or detail below 2 px.
- Sizes: 16 (rare), 20, 24 (base), 28, 32, 40, 72 (report grid).
- In `img`, the SVG renders with `currentColor` = black; for theming, use inline or CSS `mask`.

## Catalog

### Vehicles

| File | Semantics | Use | Lucide | Material | SF Symbols |
|---|---|---|---|---|---|
| `vehicle-car.svg` | car | marker, selector, profile | `car` | `directions_car` | `car.fill` |
| `vehicle-truck.svg` | truck | marker, toll category | `truck` | `local_shipping` | `truck.box.fill` |
| `vehicle-bus.svg` | bus | marker | `bus` | `directions_bus` | `bus.fill` |
| `vehicle-motorcycle.svg` | motorcycle | marker | `bike` | `two_wheeler` | `motorcycle.fill` |

### POI (map)

| File | Semantics | Use | Lucide | Material | SF Symbols |
|---|---|---|---|---|---|
| `poi-fuel.svg` | fuel station | layer, next stop | `fuel` | `local_gas_station` | `fuelpump.fill` |
| `poi-charging.svg` | charger | layer, charging plan | `zap` | `ev_station` | `bolt.car.fill` |
| `poi-parking.svg` | parking | layer, arrival | `square-parking` | `local_parking` | `parkingsign` |
| `poi-food.svg` | food | stop, category | `utensils` | `restaurant` | `fork.knife` |
| `poi-lodging.svg` | lodging | next stop | `bed` | `hotel` | `bed.double.fill` |
| `poi-restroom.svg` | restroom | next stop | `accessibility` | `wc` | `figure.stand` |
| `poi-traffic-light.svg` | traffic signal | layer, signal | `traffic-cone` | `traffic` | `trafficlight` |

### Hazards

| File | Semantics | Use | Lucide | Material | SF Symbols |
|---|---|---|---|---|---|
| `hazard-police.svg` | police | report grid, alert | `shield` | `local_police` | `shield.fill` |
| `hazard-camera.svg` | speed camera | grid, speed camera alert | `camera` | `photo_camera` | `camera.fill` |
| `hazard-accident.svg` | accident | grid, alert | `triangle-alert` | `car_crash` | `car.2.fill` |
| `hazard-pothole.svg` | pothole | grid, alert | `circle-dashed` | `warning` | `exclamationmark.triangle.fill` |
| `hazard-closure.svg` | road closure | grid, alert | `ban` | `block` | `nosign` |
| `hazard-generic.svg` | generic hazard | category fallback | `triangle-alert` | `warning` | `exclamationmark.triangle.fill` |

> The API taxonomy uses `hazard` as the generic type; UI glyphs can be more specific, but the
> **type** sent is the domain one.

### Interface

| File | Semantics | Use | Lucide | Material | SF Symbols |
|---|---|---|---|---|---|
| `ui-recenter.svg` | recenter | map, after pan | `locate-fixed` | `my_location` | `location.fill` |
| `ui-report.svg` | report | orange button | `message-square-warning` | `add_alert` | `exclamationmark.bubble.fill` |
| `ui-layers.svg` | layers | POI sheet | `layers` | `layers` | `square.3.layers.3d` |
| `ui-sound-on.svg` | normal sound | sound toggle | `volume-2` | `volume_up` | `speaker.wave.3.fill` |
| `ui-sound-alerts.svg` | alerts only | sound toggle | `bell-ring` | `notifications_active` | `bell.badge.fill` |
| `ui-sound-mute.svg` | mute | sound toggle | `volume-x` | `volume_off` | `speaker.slash.fill` |
| `ui-search.svg` | search | "Where to?" field | `search` | `search` | `magnifyingglass` |
| `ui-mic.svg` | microphone | voice search | `mic` | `mic` | `mic.fill` |
| `ui-settings.svg` | settings | tab/sheet | `settings` | `settings` | `gearshape.fill` |

### Navigation

| File | Semantics | Use | Lucide | Material | SF Symbols |
|---|---|---|---|---|---|
| `nav-turn-left.svg` | turn left | maneuver banner | `corner-up-left` | `turn_left` | `arrow.turn.up.left` |
| `nav-turn-right.svg` | turn right | banner | `corner-up-right` | `turn_right` | `arrow.turn.up.right` |
| `nav-straight.svg` | continue straight | banner | `arrow-up` | `straight` | `arrow.up` |
| `nav-roundabout.svg` | roundabout | banner | `rotate-cw` | `roundabout_right` | `arrow.trianglehead.2.clockwise.rotate.90` |
| `nav-arrive.svg` | arrival | final banner, card | `flag` | `flag` | `flag.fill` |
| `nav-u-turn.svg` | U-turn | banner | `undo-2` | `u_turn_left` | `arrow.uturn.left` |
| `status-speeding.svg` | speeding | speedometer | `gauge` | `speed` | `gauge.with.dots.needle.67percent` |

## Usage rules

1. **One icon, one semantics.** Do not reuse `hazard-generic` for POI or `ui-report` for hazard.
2. **An icon is not a label.** An icon-only control needs an accessible name and, in navigation,
   a tooltip/aria.
3. **Color is not the only channel.** Combine glyph, shape and outline; `hazard-police` and
   `hazard-generic` differ in shape, not just in color.
4. **Do not change the `viewBox`.** Scale through the container.
5. **Do not copy paths** from Waze/Organic Maps; if a new icon is needed, draw it on the same 24 grid,
   stroke 2, and register it here.
6. **A native platform** may use the equivalent native symbol; what must not vary is the semantics and
   the state (on/off, alert/normal).

## Adding an icon

1. Draw on a 24×24 grid, stroke 2, `currentColor`, no fill.
2. Use the name `<grupo>-<semantica>.svg` in kebab-case.
3. Add the row to this catalog with the mapping on the three platforms.
4. Add it to `preview.html`.
5. Check contrast: the glyph must reach 3:1 against the pin fill and the pin 3:1 against the map
   (tokens in [`../../DESIGN_TOKENS.md`](../../DESIGN_TOKENS.md) §5).
