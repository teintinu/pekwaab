# Map screen

How the M1 map screen behaves today. The screen is the first vertical slice:
a fullscreen map with a simulated vehicle, guidance card, speed and trip stats.

## Structure

| Layer | Location | Role |
|---|---|---|
| UI domain | `packages/ui-domain/src/map` | `MapScreenModel` (state machine and timers), `MapScreenView` (render description), route and trip math. No dependencies. |
| State | `apps/web/src/state/map.ts` | Jotai atoms outside React components: model instance, current view model, vehicle screen position, intents, tick. |
| Renderer | `apps/web/src/App.tsx` | Reads the view model and dispatches intents. Owns no rule. |
| Map adapter | `apps/web/src/map/MapPort.ts` | MapLibre behind `MapPort`: inline style, route line, camera, projection. |

The app runs behind the feature flag `VITE_FLAG_MAP=1`; without it the app renders a "map disabled" screen.

## View model

`MapScreenModel.update()` returns a `MapScreenView`:

- `map`: `bearingDeg`, `pitchDeg` (50), `lookAheadMeters` (150), `style` (`day` | `night`).
- `vehicle`: `anchor` (`bottom-center`), `lng`, `lat`, `headingDeg`, `shape` (`disc`).
- `instruction`: `turn`, `distance`, `street` (fixture route).
- `speed`: value and `km/h`.
- `stats`: `arrival`, `remaining` (km), `minutes`, `cost` (fuel in EUR).
- `actions`: `mode` (drive | walk), `pause`, `follow`, `night`, `sound`, each with its pressed state.
- `sound`: `visible`, `progress` (0..1 for the auto-close ring), `options` (`mute`, `alerts`, `all`), `selected`.
- `flags`: `paused`, `follow`, `night`, `mode`.

## Behaviour

- The vehicle follows a fixture route; drive is 52 km/h, walk is 5 km/h.
- The camera looks 150 m ahead of the vehicle, heading-up with 50° pitch, which keeps the vehicle just above the bottom panels with the road ahead pointing to the top. The heading scales the longitude delta by `cos(lat)` so a Mercator-projected street is drawn vertical.
- Pause freezes the vehicle; follow, recenter and night are independent flags.
- The sound control is an `AutoDismissButton` (`packages/ui-web`): its border is a progress ring driven by `sound.progress`.
- The sound menu toggles with the same button, closes when an option is selected, when the button is pressed again, or after 1.5 s; selecting an option records it.
- Trip cost is fuel only: 7.5 L/100 km at 1.75 €/L over the remaining distance.
- Expiry timers use a `Clock` port; the web injects the system clock and tests inject a fake.

## Limits

- Fixtures only: no tiles, no network, no server.
- Arrival time is the local clock plus the estimated remaining minutes.
- Maintenance cost per kilometre is not part of the estimate yet.
- Android and iOS render the same contract through their own shared state holders.

## Tests

- `packages/ui-domain`: model tests with a fake clock (movement, pause, flags, walk mode, sound timer and selection, stats).
- `apps/web/e2e`: Playwright contract (render and readout, walk, pause, follow/night, bottom-center camera, sound menu choose and auto-close).
