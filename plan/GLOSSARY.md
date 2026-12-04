# Glossary

**Annex of [`SPECs.md`](SPECs.md).** A single vocabulary for owner, agents and code. A term used in a
document, use case, port or fixture means what this file says. In a conflict, `SPECs.md` wins; renaming
requires a recorded decision.

Identifiers and code names stay in English; definitions and communication with the owner in Portuguese.

---

## 1. Product and work

| Term | Definition |
|---|---|
| **Driver** | The person who drives the vehicle. Use "driver", not "user", in product and domain text. |
| **Owner** | The person who approves work and decisions. Stages the files and writes the exact word `approved`. |
| **Vehicle profile** | The data every plan starts from: name, model, icon, energy sources, consumption per source, current level and connectors. |
| **Active vehicle** | The profile selected for planning and driving. Exactly one per session. |
| **Persona** | Driver archetype with goals, vehicle and constraints. Derives acceptance scenarios; it is **not an account**. |
| **Milestone** | Testable delivery slice, named `Milestone n` (Milestone 1 to Milestone 9). |
| **Work item** | Tracked delivery unit with ID `F<nnn>`, status, branch/worktree, approval and handoff. |
| **Acceptance scenario** | Concrete, reproducible journey with conditions and evidence, with a stable ID. `S<n>` simple, `M<n>` medium, `L<n>` large. |
| **Acceptance evidence** | Artifacts that prove a run: video, log, text capture and `report.json` with GPS and speed comparison. |
| **S1** | The only enabled scenario: Praia das Fontes → Morro Branco, Beberibe-CE, electric `car-mg4`, full battery, no stops, same country. |
| **Milestone** | Vertical delivery. **Never** write `M1` for milestone: `M1` is medium scenario 1. |

## 2. Journey and map

| Term | Definition |
|---|---|
| **Origin** | First waypoint of the trip; the current position, unless explicitly chosen otherwise. |
| **Destination** | Final waypoint. |
| **Waypoint** | Ordered point of the trip: origin, stop or destination. It is the supertype. |
| **Stop** | Intermediate waypoint where the driver intends to pause (charging, fuel, food, rest). The destination is **not** a stop. |
| **Leg** | Segment between two consecutive waypoints. A trip with N stops has N+1 legs. |
| **Route** | Path with geometry, maneuvers, distance and duration. Composed of legs. |
| **Trip** | The planned or active journey: vehicle, waypoints, selected route, forecast and progress. Use "trip" for the journey and "route" for the path. |
| **Maneuver** | A navigation instruction (turn, merge onto, leave a roundabout, arrive), with distance and road. |
| **ETA** | Estimated arrival: current time + remaining duration + distance. It is an estimate, not a promise. |
| **Route option** | Routing preference (avoid highway, toll, ferry). Offered only when the adapter honors it. |
| **Recenter** | Camera action that returns to the vehicle and resumes follow after the driver drags the map. |
| **Day/night** | Map and UI theme: automatic by local sunset, or manual day/night choice. Swaps tokens, not layout. |
| **POI** | Static point of interest on the map (station, charger, restaurant, parking). It is **not** a hazard. |
| **POI layer** | POI category drawn on the map, with a toggle in Settings. |
| **Hazard** | Dynamic road event reported by drivers (police, accident, pothole, road closure, speed camera). It is **not** a POI. |
| **Hazard report** | Record sent by the driver: type, position, heading, capture time and idempotency key. |
| **Alert** | Interface response to a nearby hazard. The hazard is the data; the report is the action; the alert is the presentation. |
| **Offline pack** | Cached data for an area: map + hazards + traffic when available, with manifest, size, download time and capture timestamp. |
| **Coverage corridor** | Rule that defines the pack area: route bbox + 3 km corridor (configurable 1–50). |
| **Cached data** | Data served from local storage while the live source is unavailable. Carries a timestamp and is never presented as live. |
| **GPS accuracy** | Uncertainty radius reported by the location source, in meters, drawn as a circle around the marker. |
| **Speed limit** | Legal road limit in km/h. Unknown → sign hidden and the speedometer never turns red. |
| **Speeding tolerance** | Margin above the limit before the speeding state. Configurable; default 5 km/h. Transitions are a fixture, not UI. |
| **Unknown** | First-class state that means data absent or unreliable. It is **not** zero, empty or offline. |

## 3. Energy and money

| Term | Definition |
|---|---|
| **Energy source** | electric, gasoline, ethanol, diesel or cng. The vehicle declares the sources; each one has its own consumption. Flex shares one tank between gasoline and ethanol. |
| **Energy unit** | Canonical unit per source: kWh for electricity, liters for liquids, kg for CNG. |
| **Energy quantity** | Amount of energy of a source, in its canonical unit. Quantities from different sources are **never** converted or added together. |
| **Consumption** | Average energy per 100 km of a source. Stored canonically; converted only for display. |
| **Energy level** | Current amount in the battery/tank, per source, as a percentage of capacity or equivalent amount. |
| **Charging connector** | Supported plug standard. The vehicle can have several; the plan filters compatible stations by connector and power. |
| **Price per unit** | Money charged per kWh, liter or kg at a station, in the station's currency. |
| **Regional average price** | Fallback price for a source, region and currency when the station price is missing. If that is also missing, the cost is unknown. |
| **Forecast** | Pre-trip estimate: distance, duration, energy per source and approximate cost. It does not require live telemetry. |
| **Cost** | Approximate money for the energy of a trip/leg. Unknown when price or rate is missing. **Never** zero by default. |
| **Reference currency** | Display currency chosen by the driver, by ISO 4217 code. Every cost appears in it. |
| **Manual rate** | Conversion rate defined by the driver (e.g.: 1 BRL = X reference units). v0.0.1 has no automatic refresh. |
| **Money** | Integer in the minor unit (cents) + ISO 4217 code. Float and addition across currencies are forbidden. |
| **Elevation** | Height in meters. Gain and loss are mandatory inputs to every energy estimate. |
| **Range** | Estimated distance the vehicle still covers with the current energy, under the consumption model. An estimate, not a guarantee. |

## 4. Data and synchronization

| Term | Definition |
|---|---|
| **Telemetry** | Sensor frames with timestamp (speed, level, consumption, odometer), from OBD-II or device sensors. It informs tracking; it is not the forecast. |
| **Idempotency key** | `Idempotency-Key` generated by the client **at capture** of the report. Survives restart and accompanies every attempt; replay never duplicates nor adds confirmation. |
| **Pending queue** | Offline reports waiting for upload. They go up oldest first; success leaves the queue; failure increments attempts. |
| **Upload attempt** | One attempt to deliver a report. After `MAX_UPLOAD_ATTEMPTS` (5), automatic retry stops. |
| **Peer swarm** | Direct exchange between nodes over WebRTC. The server is seed/rendezvous and does not see content. Core of v0.0.1. |
| **P2P envelope** | Canonical signed JSON message (Ed25519) with topic, type, `id`, `ts_ms`, session key and `sig`; no account. |
| **Peer ref** | Ephemeral alias (`pr_…`) derived from HMAC per node/epoch/cell. Identifies the session; the peer also sees the IP of the direct connection. |
| **Invalid peer ref** | `peer_ref` with wrong or nonexistent format/epoch/cell; it is not forwarded and counts toward the backoff. |
| **peer_ref backoff** | Exponential wait (1, 2, 4, 8, 16 s; 300 s cap) after an invalid attempt. |
| **IP ban** | 24 h block for 5 violations in 10 min; key `HMAC(IP_HASH_SECRET, ip)`, revocable in admin. |
| **Community snapshot** | State of a `cell`/topic with `cursor`/`updated_at_ms`; clients exchange with each other and the BE is just another peer. |
| **Node** | Authenticated, online instance of the app. `node_id` is private to the owner/server; TTL and heartbeat. |
| **Network seed** | Always-on node operated by the server that introduces peers and forwards signaling; it does not keep ephemeral peer content. Community pods may persist community data. |
| **Static seed** | Public, immutable artifacts (tiles, catalog, assets) in read-only S3; native reads directly, PWA via proxy. |
| **Seed swarm** | Peers that announce and transfer seed objects over WebRTC, reducing S3 egress. |
| **Seed chunk** | 16 KiB block of a seed object, verified by hash and reordered by the receiver. |
| **Seed hit** | Seed object obtained from a peer instead of S3; measures the relief on the MEGA fee. |
| **Community pod** | Independent always-on WebRTC service (`hazard`/`traffic`/`traffic_signal`); validates/persists in its own store. |
| **PostGIS** | Postgres extension used for geographic queries over community data. |
| **Traffic signal** | State of a traffic signal (`red`/`yellow`/`green`/`unknown`) with source, confidence and validity. |
| **Dataset** | Logical seed allowlist (`tiles`, `catalog`, `assets`) mapped to an S3 bucket. |
| **S3 read-only key** | Credential that only reads buckets; server boot proves that writing/removing fails. |
| **Interest region** | Cell/topic the driver follows; stored locally, never sent to the server. |
| **Rendezvous** | Query by cell/topic that returns peers of the cell (`peer_ref` + key + capabilities; the IP appears in ICE). |
| **SDP** | Offer/answer of the WebRTC session; generated by the clients and exchanged by the self-hosted `signal`. |
| **STUN** | Server that discovers the public address (`srflx`) without relay. |
| **ICE** | Collection/selection of `host`/`srflx`/`relay` pairs; SDP is self-hosted, ICE uses Cloudflare. |
| **IPv6-first** | Prioritize IPv6 candidates/pairs; IPv4 and TURN are fallback. |
| **Cloudflare TURN** | Relay managed by Cloudflare for NAT/firewall; ephemeral credential issued by the BE. |
| **Signaling** | WebSocket that forwards SDP/ICE; no queue, no history and no feature payload. |
| **Epoch** | Rotation window of the `peer_ref` (10 min) and of the node. |
| **Schema fingerprint** | Constant hash of the schema definition. Divergence in alpha recreates the store; it is not a migration. |

## 5. Architecture

| Term | Definition |
|---|---|
| **Runtime** | Target with its own domain: Rust (server), TypeScript (PWA), Kotlin (Android), Swift (iOS). |
| **Account** | OIDC identity (Google/Apple/Microsoft) that only the server knows; opaque `account_id`. |
| **Server** | Set of minimal services: identity, directory, signaling, TURN broker, seed and community pods. |
| **BE** | Set of always-on backend services; includes the community pods and has no feature HTTP API. |
| **Community pool** | Set of independent WebRTC pods, each with its own store; they join as peers, with no leader. |
| **Database-per-service** | Each pod has its own Postgres/Redis; none reads another's store and there is no replication between pods. |
| **Signal catalog** | Point/URL/timing of the traffic signal in the Postgres of the `traffic_signal` pod. |
| **Signal state** | Current color of the traffic signal, only in the Redis of the `traffic_signal` pod, TTL 10 min. |
| **Global coverage** | The pod covers every `cell`/`topic`; `radius_m`/`priority` are query dimensions, not partitions. |
| **Ingestion** | Pod job that downloads/validates/normalizes an external source and writes to the DB or S3 + index. |
| **Object index** | Postgres of the `seed` service that indexes `dataset/key/sha256/bbox/cell/license` of the S3 objects. |
| **Domain** | Models, rules, use cases and ports of a runtime. No I/O, framework, database, platform or UI. |
| **Use case** | A business operation, written VerbNoun (`PlanTrip`, `SelectDestination`, `SetVehicle`, `EvaluateSpeedLimit`). Lists inputs, outputs and typed errors; depends only on ports. |
| **Port** | Interface the domain needs from the outside world, with a doc comment of inputs, outputs, units, errors and invariants. |
| **Adapter** | Concrete implementation of a port for a technology. It translates; it **never decides** a rule. |
| **Fake** | Deterministic in-memory adapter for fast testing. Emits a structured log of calls so QA can compare it with the real one. |
| **Contract test** | Shared suite that every adapter of a port must pass — fake and real. |
| **UI adapter** | Interface layer of a screen. Properties = inputs or displayed values; methods = UI actions. |
| **UI action** | Tap, swipe, key or voice command. An adapter concept; maps to a use case and never appears in the domain. |
| **Behavior contract** | Shared specification in `spec/`: requirements, rules, JSON fixtures and Gherkin scenarios. |
| **Fixture** | Input JSON + expected output that proves a rule. A rule in more than one runtime has a fixture, and every runtime runs it in CI. |
| **Drift** | A runtime diverging from a shared fixture or from another runtime. It is a failing test, not a review opinion. |
| **Decision (`D<n>`)** | Owner decision with date, answer and the owner's own words. |
| **ADR** | Architecture Decision Record in `docs/adr/`, for choices that are hard to revert. |
| **Prototype** | Disposable PWA from the requirements phase (D9) with Playwright tests. Validates the idea; it is not a runtime nor the source of truth. |

## 6. Canonical units and formats

| Quantity | Canonical form | Display units | Note |
|---|---|---|---|
| Distance | meters (`f64`) | km, miles, auto | legs and acceptance comparison use meters |
| Duration | seconds (`f64`) | minutes, hours, time of day | ETA shows time + remainder |
| Speed | m/s (`f64`) | km/h, mph | GPS may deliver m/s; convert in the adapter |
| Energy | kWh, L or kg per source | same unit as the source | never convert electricity into liters |
| Consumption | per 100 km per source | L/100 km, L/km, km/L, kWh/100 km | stored canonical; display converts |
| Unit price | integer in micros per kWh/L/kg | station currency per unit | station beats regional average |
| Money | integer in minor unit + ISO 4217 | reference currency | no float; no addition across currencies |
| Coordinates | decimal degrees WGS84 | do not appear in the normal UI | only place/address/name; explicit debug |
| Altitude | meters | meters | gain/loss feed energy |
| Timestamp | ms since UTC epoch | local time | offline capture preserved |
| Heading | degrees clockwise from north, 0–359 | arrow on the map | paired with the position in the report |
| GPS accuracy | meters | accuracy circle | unknown when the source does not report it |
| Power | kW | kW | filters compatible charger |

## 7. Naming rules

- Use cases in VerbNoun. Domain names are business names: `SelectDestination`, not `clickMap`.
- UI verbs (`tap`, `click`, `swipe`, `scroll`) live in UI adapters and **never** in the domain.
- Use "driver", not "user". "Vehicle" covers car, motorcycle and truck; "car" only when the subject is a car.
- "Trip" for the journey, "route" for the path. Do not use them as synonyms.
- "Stop" only for an intermediate waypoint; "waypoint" covers origin, stops and destination.
- "Energy" is the supertype; "fuel" only for gasoline, ethanol, diesel and CNG.
- Write "unknown" when data is missing. Never zero, empty or offline.
- Always state the currency together with the value.
- Scenarios: `S1`–`S4`, `M1`–`M4`, `L1`–`L2`. Milestones: `Milestone 1`–`Milestone 9`. Rules: `M<n>-<AREA>-<NNN>`.
- Identifiers, comments and technical documents in English; user text only in the catalog.

## 8. Terms to avoid

| Avoid | Use | Why |
|---|---|---|
| user | driver | The product has one actor type; "user" hides the driving context. |
| click, tap in the domain | the business action (`SelectDestination`) | The domain models operations, not input devices. |
| fuel for electricity | energy | Electricity is not fuel; "energy" covers all sources. |
| battery percentage for a multi-source vehicle | level per source | A single percentage is ambiguous. |
| map pack | offline pack | The pack includes map, hazards and traffic. |
| cost 0 | unknown cost | A missing price/rate must appear as unknown. |
| M1 for milestone | Milestone 1 | `M1` is medium scenario 1. |
| "estimate" for price | `unknown` | An invented estimate violates the honesty promise. |
