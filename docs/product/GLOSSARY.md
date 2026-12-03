# Glossary

Status: draft for owner review.

One vocabulary for the owner, agents and code. A term used in a document, use case, port or fixture
means what this file says. When a term conflicts, this file wins until the owner records a rename in
`docs/design/DECISIONS.md`.

## Product and work terms

| Term | Definition |
|---|---|
| Driver | The person driving the vehicle. Use "driver", not "user", in product and domain text. |
| Owner | The human who approves work and decisions. The owner stages files and writes the exact word `approved`. |
| Vehicle profile | The data a plan starts from: name, model, icon, energy sources, consumption per source, current energy level and charging connectors. |
| Active vehicle | The vehicle profile selected for planning and driving. Exactly one is active per session. |
| Persona | A named driver archetype with goals, vehicle and constraints. Personas derive acceptance scenarios; a persona is not an account. |
| Acceptance scenario | A concrete, reproducible journey plus conditions and expected evidence, with a stable ID. Simple, medium and large scenarios use `S<n>`, `M<n>` and `L<n>`; the only enabled one is S1. |
| Milestone | A testable delivery slice named `Marco n` (Marco 1 to Marco 9). Do not write milestone IDs as `M1`, which is a medium scenario. |
| Work item | A tracked unit of delivery with an ID such as `F001`, a status, a branch or worktree, an approval and a handoff file. The board is `docs/work/BOARD.md`. |
| S1 | The only enabled acceptance scenario: Praia das Fontes to Morro Branco, Beberibe-CE, electric `car-mg4`, full battery, no stops, same country. |
| Acceptance evidence | The artifacts that prove a run: video, log, text capture and `report.json` with the GPS and speed comparison. |

## Journey and map terms

| Term | Definition |
|---|---|
| Origin | The first waypoint of a trip. It is the current location unless the driver chooses another. |
| Destination | The final waypoint of a trip. |
| Waypoint | An ordered point on a trip: the origin, a stop or the destination. Waypoint is the supertype; stop is one kind. |
| Stop | An intermediate waypoint where the driver intends to pause for charging, fuel, food or rest. The destination is not a stop. |
| Leg | The route segment between two consecutive waypoints. A trip with N stops has N+1 legs. |
| Route | The path the driver follows, with geometry, maneuvers, distance and duration. A route is composed of legs. |
| Trip | The planned or active journey: active vehicle, ordered waypoints, selected route and forecast, plus progress once driving starts. Use "trip" for the journey and "route" for the path. |
| Maneuver | One navigational instruction such as a turn, merge, roundabout exit or arrival, with distance and street. |
| ETA | Estimated arrival: clock time plus remaining duration and distance. It is an estimate, not a promise. |
| Route option | A routing preference such as avoid highways, tolls or ferries. It is offered only when the routing adapter honors it. |
| Recenter | The camera action that returns to the vehicle and resumes follow after the driver pans the map. |
| Day/night | The map and UI theme mode: automatic by local sunset, or a manual day or night choice. A token swap, not a different layout. |
| POI | Point of interest: a static place from map data, such as a charging station, fuel station, restaurant or parking lot. A POI is not a hazard. |
| POI layer | A category of POIs drawn on the map, with a visibility toggle in Settings. |
| Hazard | A dynamic road event reported by drivers and shown near its position: police, crash, pothole, closure, radar and similar. A hazard is not a POI. |
| Hazard report | The driver-submitted record that creates or updates a hazard: type, position, heading, capture time and idempotency key. |
| Alert | The interface response to a hazard near the driver or route. The hazard is the data, the report is the driver's action, the alert is the presentation. |
| Offline pack | The cached data for a coverage area: map data plus hazards and traffic when available, with a manifest, size, download time and capture timestamp. |
| Coverage corridor | The rule that defines an offline pack area: the route bounding box padded by a 3 km corridor. |
| Cached data | Data shown from local storage while the live source is unavailable. It carries a timestamp and is never presented as live. |
| GPS accuracy | The uncertainty radius reported by the location source, in meters, drawn as the accuracy circle around the vehicle marker. |
| Speed limit | The legal limit for the current road, in km/h. When unknown, the plate is hidden and the speedometer never turns red. |
| Speeding tolerance | The margin above the speed limit before the speeding state starts. Configurable; the default is 5 km/h. State transitions are defined by fixtures, not by the UI. |
| Unknown | A first-class state meaning data is absent or unreliable. Unknown is not zero, empty or offline. |

## Energy and money terms

| Term | Definition |
|---|---|
| Energy source | One of electric, gasoline, ethanol, diesel or CNG. A vehicle declares the sources it supports; each has its own consumption. A flex vehicle shares one tank between gasoline and ethanol. |
| Energy unit | The canonical unit per source: kWh for electricity, liters for gasoline, ethanol and diesel, kilograms for CNG. |
| Energy quantity | The amount of energy for one source, expressed in that source's canonical unit. Quantities from different sources are never converted into each other or summed. |
| Consumption | Average energy used per 100 km for one source. Stored canonically per 100 km and converted only for display. |
| Energy level | The current amount in the battery or tank, per source, as a percentage of capacity or the equivalent quantity. A flex vehicle shares one tank between gasoline and ethanol. |
| Charging connector | A plug standard supported by the vehicle. A vehicle can have several; the plan filters charging stations by compatible connectors and power. |
| Price per unit | The money charged per kWh, liter or kilogram at a station, in the station's currency. |
| Regional average price | The fallback price for a source, region and currency when the station price is missing. If it is also missing, the cost is unknown. |
| Forecast | The pre-trip estimate: distance, duration, energy per source and approximate cost. Live telemetry is not required to produce it. |
| Cost | The approximate money for the energy of a trip or leg. Unknown when a required price or conversion rate is missing. Never zero by default. |
| Reference currency | The display currency chosen by the driver, identified by an ISO 4217 code. Every cost is shown in it. |
| Manual rate | The driver-set conversion rate used for the reference currency, for example 1 BRL = X reference units. v0.0.1 has no automatic refresh. |
| Money | An integer amount in minor units (cents) plus an ISO 4217 currency code. Floating point and mixed-currency sums are not allowed. |
| Elevation | Height above sea level in meters. Elevation gain and loss are mandatory inputs to every energy estimate. |
| Range | The estimated distance the vehicle can still travel on its current energy, under the consumption model. It is an estimate, not a guarantee. |

## Data and sync terms

| Term | Definition |
|---|---|
| Telemetry | Time-stamped vehicle sensor frames such as speed, energy level, consumption and odometer, from OBD-II or device sensors. Telemetry informs tracking; it is not the forecast. |
| Idempotency key | The client-generated `Idempotency-Key` assigned to a hazard report at capture time. It survives restarts and is sent on every upload attempt, so a replay never creates a duplicate or adds a confirmation. |
| Pending queue | Offline reports waiting to upload. They upload oldest-first; successes leave the queue; failures increment attempts. |
| Upload attempt | One attempt to deliver a pending report. After `MAX_UPLOAD_ATTEMPTS` (5) automatic retries stop. |
| Peer swarm | Optional direct device-to-device exchange of hazard and traffic data. Not part of v0.0.1; backend sync and the offline queue come first. |

## Architecture terms

| Term | Definition |
|---|---|
| Runtime | One target with its own domain: backend in Rust, PWA in TypeScript, Android in Kotlin, iOS in Swift. |
| Domain | The business models, rules, use cases and ports of one runtime. A domain has no I/O, framework, database, platform module or UI import. |
| Use case | One business-named operation, written as VerbNoun (`PlanTrip`, `SelectDestination`, `SetVehicle`, `EvaluateSpeedLimit`). It owns a rule, lists inputs, outputs and typed errors, and depends only on ports. |
| Port | An interface the domain needs from the outside, with doc comments for inputs, outputs, units, errors and invariants. |
| Adapter | A concrete implementation of a port for one technology. It translates data and never decides a business rule. |
| Fake | A deterministic in-memory adapter used by fast tests. It emits a structured log of calls, inputs and outputs so QA can compare it with the real adapter. |
| Contract test | One shared test suite that every adapter for a port must pass, including the fake and the real adapter. |
| UI adapter | The interface layer around a screen. Its properties are inputs or displayed values; its methods are UI actions. |
| UI action | A tap, swipe, key press or voice command. A UI action is an adapter concept and maps to a business-named use case; it never appears in the domain. |
| Behavior contract | The shared specification in `spec/`: requirement IDs and rules, JSON fixtures with expected outputs, and Gherkin scenarios. |
| Behavior scenario | A Gherkin scenario in `spec/scenarios` that describes one rule or flow. It proves behavior with fixtures; it is not the end-to-end acceptance scenario S1. |
| Fixture | A JSON input plus expected output that proves one rule. A rule present in more than one runtime has a fixture, and every runtime runs it in CI. |
| Drift | A runtime disagreeing with a shared fixture or with another runtime. Drift is a failing test, not a review opinion. |
| Decision (`D<n>`) | An owner decision recorded in `docs/design/DECISIONS.md` with date, answer and owner words. |
| ADR | An architecture decision record in `docs/adr/`, used for choices that are hard to reverse. |

## Units and canonical formats

| Quantity | Canonical form | Display and allowed units | Notes |
|---|---|---|---|
| Distance | meters, integer | km or miles, per Settings | Route legs and acceptance comparisons use meters. |
| Duration | seconds, integer | minutes, hours, clock time | ETA shows clock time plus remaining duration. |
| Speed | km/h | km/h or mph | GPS may deliver m/s; convert at the location adapter. |
| Energy quantity | kWh, L or kg per source | Same unit as the source | Never convert electricity to liters or liters to kilograms. |
| Consumption | Per 100 km per source | L/100 km, L/km, km/L; kWh/100 km; kg/100 km | Stored canonically; the client converts only for display. |
| Price per unit | Money minor units per kWh, L or kg | Station currency per unit | The station price wins over the regional average. |
| Money | Integer minor units plus ISO 4217 code | Reference currency | No floating point; mixed currencies are never summed. |
| Coordinates | WGS84 decimal degrees | Not shown in the normal UI | Places, addresses and saved names are shown instead; coordinates only in debug surfaces. |
| Altitude | meters | meters | Gain and loss feed every energy estimate. |
| Timestamp | Epoch milliseconds, UTC | Local time for display | Offline capture time is preserved. |
| Heading | Degrees clockwise from north, 0-359 | Arrow on the map | Paired with the captured position in a hazard report. |
| GPS accuracy | meters | Accuracy circle | Unknown when the source does not report it. |
| Power | kW | kW | Used to filter compatible charging stations. |

## Naming rules

- Write use cases as VerbNoun. Domain names are business names: `SelectDestination`, not `clickMap`.
- Keep UI verbs (`tap`, `click`, `swipe`, `scroll`) in UI adapters and out of the domain.
- Use "driver", not "user"; use "vehicle" when the rule applies to cars, motorcycles and trucks, and
  "car" only when the subject is a car.
- Use "trip" for the journey and "route" for the path. Do not use them interchangeably.
- Use "stop" only for an intermediate waypoint. "Waypoint" covers origin, stops and destination.
- Use "energy" as the supertype and "fuel" only for gasoline, ethanol, diesel and CNG.
- Write "unknown" when data is missing. Never write zero, empty or offline for missing data.
- Always state the currency with a money value.
- Use scenario IDs `S1`-`S4`, `M1`-`M4`, `L1`-`L2`; milestone names `Marco 1`-`Marco 9`; work item IDs
  like `F001`.
- Write identifiers, comments and documents in English. User-facing copy lives only in localization
  catalogs.

## Terms to avoid

| Avoid | Use instead | Why |
|---|---|---|
| user | driver | The product has one kind of actor; "user" hides the driving context. |
| click, tap in the domain | the business action, such as `SelectDestination` | The domain models business operations, not input devices. |
| fuel for electricity | energy | Electricity is not fuel; "energy" covers every source. |
| battery percentage for a multi-source vehicle | energy level per source | A vehicle can have more than one source; a single percentage is ambiguous. |
| map pack | offline pack | The pack includes map data, hazards and traffic, not only the map. |
| cost 0 | unknown cost | Missing price or conversion must stay visible as unknown. |
| M1 (for a milestone) | Marco 1 | `M1` is a medium acceptance scenario. |
