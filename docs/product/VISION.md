# Vision

Status: draft for owner review. The decisions this document depends on are recorded in
`docs/design/DECISIONS.md` (D1-D12).

This document states why Pekwaab exists, what it promises the driver, what makes it different and what
it deliberately does not do. `docs/product/SCOPE.md` turns the promise into milestones for v0.0.1.
`docs/product/GLOSSARY.md` fixes the terms and units used here and in the code.

## Why Pekwaab exists

Navigation apps optimize for time. They answer "which road is fastest" and leave the driver to work out
the rest:

- whether the vehicle can make the trip on its current energy;
- where to charge or refuel, and what that costs;
- what happens when connectivity or GPS disappears mid-route;
- which hazards other drivers have already seen;
- whether the same experience exists on the phone and on the car screen.

For an electric vehicle, a flex-fuel car or a long trip through low-coverage roads, those questions are
the trip. Pekwaab exists to answer them in one place: a driving companion that plans around the
vehicle's energy, works offline, shares road hazards between drivers, and behaves the same on the PWA,
Android, iPhone, Android Auto and CarPlay.

## The promise

Before the driver leaves, Pekwaab states how far the trip is, how long it takes, how much energy each
source needs and approximately what it costs. During the drive it gives turn-by-turn guidance that
respects the vehicle and the data actually available, keeps working when connectivity or GPS quality
degrades, and warns about hazards reported by other drivers. After the drive it ends navigation cleanly
and returns to the map.

The promise holds only if the numbers are honest. A missing price, conversion rate or speed limit is
shown as unknown, never as zero or a guess.

## Differentiators

| Differentiator | What it means in the product |
|---|---|
| Energy-aware | Forecast and navigation work per energy source: kWh for electricity, liters for liquid fuel, kilograms for CNG. Consumption, elevation gain and loss, station price, regional fallback price, charging connectors and current energy level all feed the plan. Cost is shown in the driver's reference currency. |
| Offline-first | The map area for a planned route is cached under the coverage rule (route bounding box plus a 3 km corridor) together with hazards and traffic when available. Screens show cached data with its timestamp. Hazard reports captured offline keep their idempotency key and upload oldest-first. |
| Community hazards | Drivers report police, crashes, potholes, closures, radars and similar events; nearby drivers get proximity alerts and can confirm or deny. Pekwaab uses its own reports and open data, not Waze's private network. |
| Native car surfaces | Android Auto and CarPlay are first-class surfaces for navigation, not a phone screen mirrored into the car. The behavior contract is shared; the platform chrome is not. |

## Principles

1. **The vehicle is the unit of planning.** Every plan starts from a vehicle profile: energy sources,
   consumption per source, current level and connectors. A plan that ignores the vehicle is not a
   Pekwaab plan.
2. **Unknown is a state.** Missing prices, rates, GPS, limits or connectivity produce an explicit
   unknown or cached state. The product never fabricates a zero, a limit or a live reading.
3. **Offline is a mode.** Connectivity loss changes what is available, not whether the app works. The
   driver can see what is cached and how old it is.
4. **Driver attention comes first.** Controls are reachable with one hand, text is glanceable, and no
   popup covers the maneuver banner, speedometer or speed limit. Typing happens before the drive, or by
   voice.
5. **Rules live in a domain, once per runtime.** Business rules belong to the domain package; adapters
   translate. A rule shared by runtimes has a fixture in `spec/`, and every runtime runs it.
6. **Evidence over claims.** A milestone is done when its fixtures pass and its demo is recorded. A
   release is done when S1 passes and the owner validates the evidence.
7. **One product, three clients.** PWA, Android and iPhone share flows, labels, validations and
   empty/error states. Platform chrome may differ; behavior may not.
8. **Keep alpha simple.** Until 1.0.0 the databases are disposable: change the schema directly,
   recreate alpha data, write no migrations.
9. **English in the repository, localized copy in catalogs.** Identifiers, comments and documents are
   English; user-facing strings live only in each platform's localization catalog.
10. **Open and owned data.** Pekwaab builds on open map data and its own reports. It does not scrape or
    resell a competitor's private community data.

## What success looks like

Version 0.0.1 succeeds when a driver can open Pekwaab, see the vehicle on a fullscreen map, plan an
energy-aware route, drive it with turn-by-turn guidance, receive hazard alerts and arrive, then repeat
the same flow on web, Android and iPhone, with navigation available on Android Auto and CarPlay. S1
evidence proves the driven route and the GPS/speed comparison. The owner then validates 0.0.1 as 1.0.0.

## Non-goals

- **Not a Waze clone.** Pekwaab borrows the driving patterns, not the network, the ads or the social
  layer.
- **Not a social network or an ad platform.** No feed, no friends, no chat, no sponsored places, no
  audience to sell.
- **Not a reseller of proprietary traffic or community data.** Community data comes from Pekwaab
  drivers and open datasets; anything mocked is labeled as mock.
- **Not a vehicle diagnostics or fleet product.** OBD-II telemetry informs energy and trip tracking; it
  is not a workshop tool, a dispatch system or a fleet console.
- **Not an autonomous driving system.** The driver stays responsible for the vehicle.
- **Not a map data company.** Pekwaab consumes OSM and owned data; it does not survey roads.
- **No accounts, paid tiers or ads in v0.0.1.** Identity, monetization and social features are outside
  the first version; the full exclusion list is in `docs/product/SCOPE.md`.
- **No schema migrations before 1.0.0.** Alpha databases are recreated instead.

## How this document is used

`docs/product/SCOPE.md` turns the promise into milestones and exclusions for v0.0.1.
`docs/product/GLOSSARY.md` fixes the terms and units. When a proposal conflicts with this vision, the
owner decides; the decision is recorded in `docs/design/DECISIONS.md` and this file is updated in the
same change.
