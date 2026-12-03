# TODO

Tracked follow-ups that are intentionally not part of the current alpha screen.

## Live tracker and telemetry details

The live tracker panel and the "Ocultar detalhes" telemetry card were removed from the PWA while the
navigation screen is simplified. Reintroduce them after the driving flow is validated, preferably in a
dedicated "Trip" tab that shows speed, altitude, accuracy, distance, time, energy and the GPS state.
Android/iOS must expose the same tab.

## Vehicle icons and colours

The PWA now lets the driver choose a colour and icon in the vehicle form; each garage vehicle keeps its own style. Android and iPhone must expose the same controls.

Future: allow the driver to upload a vehicle photo (or paste an image URL) and use an LLM/vision model
to generate a matching icon. Keep the original photo local by default and document privacy/retention.

## Unpaved-road avoidance

Route options must offer "Evitar estradas não pavimentadas". It is disabled with the tooltip
"Em desenvolvimento" until a surface dataset is imported into PostGIS and the routing adapter can
honour it. The same disabled state and tooltip must appear on Android and iPhone.

## Route planner UX

Web is done. Android/iOS still need the same controls: origin search, permission-aware current location,
explicit origin while simulating, stops add/reorder/remove, route options and "Planejar viagem".
Route options are UI-only on web; the routing adapter still needs to honour the avoid flags.

## Data and infrastructure

- Replace the pinned GitHub mirror with a versioned S3 object and cache-busting.
- Import real toll plazas (`toll_booth`/`toll_gate`) in the alpha mirror.
- PMTiles/route packs, progressive download and CDN in front of `pekwaab-maps`.
- P2P toll-price exchange with signatures.
- Native libp2p on Android/iOS and js-libp2p in the web client.
- Validate the production image tag/rollout and store artifacts.

## Trip forecast, per-source consumption and prices (R32–R35)

- Add `EnergyConsumption` per source to `VehicleProfile` (kWh/100 km, L/100 km, kg/100 km) and expose
  one input per selected source in all three clients.
- Extend `EnergyEstimate`/`/v1/trips/estimate` with kilometers, duration, per-source quantity and an
  approximate cost plus currency/known/unknown state.
- Store station prices: charging kWh, fuel liter, CNG kg. Extend PostGIS `amenities` with `price` and
  `price_unit`; keep the value nullable.
- Add `region_energy_prices(region_code, source, price, unit, currency, updated_ms)` and a resolver:
  station price first, then region average; unknown when both are missing.
- Station price column now exists; import/update real prices from OSM/OCM and make the forecast prefer the nearest station price before the regional average.
- Show the forecast (km, time, kWh/liters, cost) in the PWA, Android and iPhone before starting.
- No migrations before 1.0.0: update `CREATE TABLE IF NOT EXISTS`, recreate alpha DBs and importer data.



## Reference currency rate

Update the manual `1 BRL = X` rate automatically from a trusted exchange-rate provider, cache it with a
timestamp, show staleness, and keep the manual override for offline use. The trip cost must always be
rendered in the driver's reference currency on PWA, Android and iPhone.


## Measurement units

The settings store distance/consumption preferences, and the vehicle form shows the converted
consumption. Distance formatting still uses the locale default; wire the selected distance unit through
every distance/speed label in PWA, Android and iPhone.


## Search places during the trip

The standalone "Search places" panel was removed from the driving screen. Reintroduce place search as an
in-trip action (voice or a single tap), with results ordered by detour/time and without covering the
maneuver map. Android Auto/CarPlay must use their voice/search surfaces instead of the touch panel.


## Offline route option

The corridor width selector is now in Settings and "Mapa offline da rota" is a route option. Wire the
option to the PMTiles/route-pack download so it actually caches the corridor before driving.


## Per-source fuel state

Charging already uses the electric `energy_state_per_source`. Fuel planning still uses the legacy
single `tank_percent`. For flex vehicles, split the shared tank between gasoline and ethanol using the
per-source percentages, and show both levels in the HUD.
