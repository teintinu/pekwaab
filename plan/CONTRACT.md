# Behavior contract

**Annex to [`SPECs.md`](SPECs.md).** Defines the shared contract in `spec/`: scopes, the complete rule
registry, fixture format, tolerances, runners, scenarios, CI and parity.

This file is normative. A rule exists only when it is registered here **and** has a fixture. A runtime
that implements a rule of its scope **must** run it; a missing binding is a failure, not a skip.

---

## 1. Structure

```text
spec/
├─ behavior/
│  ├─ requirements.md        one line per REQ-*, link to the rule and the fixtures
│  ├─ rules.json             registry: scope, authority, binding per runtime
│  ├─ fixture.schema.json    JSON Schema of every fixture
│  └─ tolerance.md           rounding and float comparison
├─ fixtures/
│  ├─ shared/<rule>/<case>.json    PWA, Android, iOS (product rule)
│  ├─ community/<rule>/<case>.json BE node + PWA, Android, iOS
│  ├─ client/<rule>/<case>.json    PWA, Android, iOS (never the server)
│  └─ server/<rule>/<case>.json    Rust only (auth, node, rendezvous, signaling)
├─ scenarios/*.feature       Gherkin, one file per visible flow
└─ tools/
   ├─ lint.ts                schema + registry + binding + tolerance
   └─ verify.ts              orchestrator for `bun run spec:verify`
```

`spec/tools/` is the only executable code in `spec/`. No product dependency, no network.

Directory names are the kebab-case of the rule name (`EvaluateHazardAlerts` →
`evaluate-hazard-alerts`). The registry is the source of truth for the name; `spec:lint` fails when the
two diverge.

---

## 2. Scope and authority

| Scope | Who implements it | Who does **not** implement it |
|---|---|---|
| `shared` | the three clients | the server does not reimplement it |
| `community` | community pods + three clients | pure auth/signaling |
| `client` | PWA, Android, iOS | the server |
| `server` | Rust only (auth/node/rendezvous/signaling/seed) | clients (they consume the API) |

| Authority | Meaning | Who runs it |
|---|---|---|
| `shared-rule` | implemented by the runtimes of the scope (clients and/or community pods) | ts, kotlin, swift, rust |
| `server-rule` | server only: identity, node, rendezvous and signaling | Rust; clients do **not** implement it |
| `display-rule` | pure presentation mapping (unit, display rounding) | clients |

**Dividing line:** a feature rule (catalog, route, hazard, traffic) belongs to the client or to the P2P
envelope; an identity, node, discovery and signaling rule belongs to the server; a community rule runs on
the BE node and on the clients. The server does not reimplement product rules.

---

## 3. Rule registry

### 3.0 Requirements, areas and traceability

`REQ-<AREA>-<NNN>` is the **granular** requirement of a rule; `R<n>` is the product requirement (SPECs
§13.A). Several `REQ-*` may point to the same `R<n>`. The mapping lives in `spec/behavior/requirements.md`:

| REQ | Rule | Sentence | Ports |
|---|---|---|---|
| `REQ-HZ-004` | `M8-ALERT-001` | Only alerts a hazard within 800 m and inside the 60° cone, at most 5, from the nearest to the farthest. | `HazardRepository`, `Clock` |

Area codes used in the fixtures:

| Area | Topic | Area | Topic |
|---|---|---|---|
| `THM` | day/night theme | `STP` | stops |
| `UNI` | units and display | `DWL` | dwell |
| `POI` | points of interest | `OPT` | order optimization |
| `VEH` | vehicle | `RCH` | stop reached |
| `CAM` | camera/recenter | `PRG` | progress |
| `LOC` | location/freshness | `RRT` | recalculation |
| `SET` | settings | `MAN` | maneuver |
| `SRH` | search | `ARV` | arrival |
| `SAV` | saved places | `SPD` | speed/speed limit |
| `REC` | recents | `VOX` | voice/sound |
| `RTE` | route | `HAZ` | hazard |
| `ALT` | alternatives | `ALR` | alert |
| `NRG` | energy | `QUE` | offline queue |
| `PRC` | price | `POP` | popup |
| `FCS` | forecast | `STL` | "still there?" |
| `CUR` | exchange rate | `RAD` | speed camera |
| `CST` | cost | `FST` | faster route |
| `TRF` | traffic | `REP` | report |
| `ETA` | estimated arrival | `ARR` | arrival/end |
| `COV` | offline coverage | `SHR` | share |
| `PLN` | planned trip | `KVM` | KV |
| `FLG` | feature flags | `TEL` | telemetry |
| `OBD` | OBD-II | `P2P` | peer swarm |
| `TOL` | tolls | | |

### 3.1 Milestone 1 — map and position

| ID | Rule | Scope | Authority | Runtimes | Fixture | Origin |
|---|---|---|---|---|---|---|
| `M1-THEME-001` | Choose day/night by local time, sunset and hysteresis; respect override | `client` | display-rule | ts, kotlin, swift | `client/m1-theme-001/` | D2, D12 |
| `M1-UNITS-001` | Convert canonical distance to display without changing the stored value | `client` | display-rule | ts, kotlin, swift | `client/m1-units-001/` | D2, R39 |
| `M1-UNITS-002` | Convert canonical consumption to display (L/100 km, L/km, km/L, mi/100 mi) | `client` | display-rule | ts, kotlin, swift | `client/m1-units-002/` | R39 |
| `M1-POI-001` | Return only POIs of an enabled layer within bbox and zoom | `client` | shared-rule | ts, kotlin, swift | `client/m1-poi-001/` | D2, D8 |
| `M1-POI-002` | Deterministic declutter by zoom, layer priority and stable id | `client` | shared-rule | ts, kotlin, swift | `client/m1-poi-002/` | D2 |
| `M1-POI-003` | POI query requires bbox/zoom/limit; empty returns coverage, not a fabricated point | `shared` | shared-rule | ts, kotlin, swift | `shared/m1-poi-003/` | D8, D16 |
| `M1-VEHICLE-001` | Validate profile: ≥ 1 source, consumption ≥ 0, level 0–100, capacity and connectors | `shared` | shared-rule | ts, kotlin, swift | `shared/m1-vehicle-001/` | D2, R43 |
| `M1-VEHICLE-002` | Shared tank (flex-fuel): group capacity and split by use | `shared` | shared-rule | ts, kotlin, swift | `shared/m1-vehicle-002/` | R33, R43 |
| `M1-CAMERA-001` | Recenter resumes follow; no-op when already following | `client` | shared-rule | ts, kotlin, swift | `client/m1-camera-001/` | D2 |
| `M1-LOC-001` | Classify position as fresh/stale/absent with explicit thresholds | `client` | shared-rule | ts, kotlin, swift | `client/m1-loc-001/` | R20 |
| `M1-SETTINGS-001` | Normalize settings: corridor 1–50, valid enums, language fallback | `client` | shared-rule | ts, kotlin, swift | `client/m1-settings-001/` | R39, R40, R42 |

### 3.2 Milestone 2 — search

| ID | Rule | Scope | Authority | Runtimes | Fixture | Origin |
|---|---|---|---|---|---|---|
| `M2-SEARCH-001` | `q` 2–120, `limit` 1–20, optional bbox; ranking relevance × proximity × history; empty does not fabricate a place | `shared` | shared-rule | ts, kotlin, swift | `shared/m2-search-001/` | R41, D16 |
| `M2-SEARCH-002` | Normalize query (trim, case, accent) and accept coordinate/Plus Code | `shared` | shared-rule | ts, kotlin, swift | `shared/m2-search-002/` | R41, D16 |
| `M2-RECENT-001` | Recents by `used_at_ms` desc, dedupe by place, prune at 20 | `client` | shared-rule | ts, kotlin, swift | `client/m2-recent-001/` | R41 |
| `M2-SAVED-001` | Validate saved place: label 1–40, kind home/work/custom, valid point, soft delete | `client` | shared-rule | ts, kotlin, swift | `client/m2-saved-001/` | R21 |

### 3.3 Milestone 3 — preview

| ID | Rule | Scope | Authority | Runtimes | Fixture | Origin |
|---|---|---|---|---|---|---|
| `M3-ROUTE-001` | Valid/normalized waypoints; route with distance/duration ≥ 0, bounds and provider | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-route-001/` | R29 |
| `M3-ALT-001` | Label and sort alternatives (fastest, shortest, no toll, delta) | `client` | display-rule | ts, kotlin, swift | `client/m3-alt-001/` | R29 |
| `M3-ENERGY-001` | Energy per leg/source with altitude gain and loss (road-load + grade) | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-energy-001/` | R6, R32 |
| `M3-PRICE-001` | Price: station on the route → regional average → `unknown`; known currency; never zero | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-price-001/` | R34, D16 |
| `M3-FORECAST-001` | Build rows per source, the `unknown` set and the total cost; distance/time independent of price | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-forecast-001/` | R32, D16 |
| `M3-CURRENCY-001` | Convert to the reference currency; absent/stale = unknown | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-currency-001/` | R36, R37 |
| `M3-COST-001` | Cost = quantity × price in micros, single half-away-from-zero rounding | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-cost-001/` | R32 |
| `M3-TRAFFIC-001` | Traffic/free-flow ratio → light/moderate/heavy and semantic color | `client` | display-rule | ts, kotlin, swift | `client/m3-traffic-001/` | R16 |
| `M3-ETA-001` | ETA = now + remaining duration (with traffic) + dwell of future stops | `client` | shared-rule | ts, kotlin, swift | `client/m3-eta-001/` | R29 |
| `M3-COVERAGE-001` | Offline area = route bbox + 3 km corridor (configurable 1–50) | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-coverage-001/` | R13, R25 |
| `M3-PLANNED-001` | Validate "leave at"/"arrive at" and compute the departure window | `client` | shared-rule | ts, kotlin, swift | `client/m3-planned-001/` | R29 |

### 3.4 Milestone 4 — stops

| ID | Rule | Scope | Authority | Runtimes | Fixture | Origin |
|---|---|---|---|---|---|---|
| `M4-STOPS-001` | Fixed origin/destination; stable order; maximum 5; move/remove does not corrupt indices | `shared` | shared-rule | ts, kotlin, swift | `shared/m4-stops-001/` | R15, R29 |
| `M4-STOPS-002` | Adding inserts after the current stop and preserves the main route | `client` | shared-rule | ts, kotlin, swift | `client/m4-stops-002/` | R15 |
| `M4-DWELL-001` | Dwell adds to the ETA and to the total; leg ETA does not anticipate a future stop | `client` | shared-rule | ts, kotlin, swift | `client/m4-dwell-001/` | R29 |
| `M4-OPTIMIZE-001` | Deterministic 2-opt up to 5 points, tie-break by id | `client` | shared-rule | ts, kotlin, swift | `client/m4-optimize-001/` | R29 |
| `M4-REACH-001` | Detect a reached stop and apply a 15 s auto-continue | `client` | shared-rule | ts, kotlin, swift | `client/m4-reach-001/` | R29 |

### 3.5 Milestone 5 — navigation

| ID | Rule | Scope | Authority | Runtimes | Fixture | Origin |
|---|---|---|---|---|---|---|
| `M5-PROGRESS-001` | Progress, remaining distance, off-route threshold and map-matching | `shared` | shared-rule | ts, kotlin, swift | `shared/m5-progress-001/` | R29 |
| `M5-REROUTE-001` | Target (next stop vs. main), cadence 3 min/3 h, manual bypass | `shared` | shared-rule | ts, kotlin, swift | `shared/m5-reroute-001/` | R29, ADR 0006 |
| `M5-MANEUVER-001` | Choose the next maneuver and instruction (no UI text) | `shared` | shared-rule | ts, kotlin, swift | `shared/m5-maneuver-001/` | R29 |
| `M5-ARRIVE-001` | Arrival at < 50 m or stopped within 100 m | `shared` | shared-rule | ts, kotlin, swift | `shared/m5-arrive-001/` | R29 |
| `M5-CAMERA-001` | Zoom by speed band and maneuver approach | `client` | display-rule | ts, kotlin, swift | `client/m5-camera-001/` | R29 |
| `M5-ETA-002` | Remaining ETA with traffic and dwell, updated every 60 s and on event | `client` | shared-rule | ts, kotlin, swift | `client/m5-eta-002/` | R29 |

### 3.6 Milestone 6 — speed and speed limit

| ID | Rule | Scope | Authority | Runtimes | Fixture | Origin |
|---|---|---|---|---|---|---|
| `M6-SPEED-001` | Smoothing, rounding and a 3 km/h floor | `shared` | shared-rule | ts, kotlin, swift | `shared/m6-speed-001/` | R29 |
| `M6-SPEED-002` | Speeding state machine: 2 s/1 s, tolerance, severe +20 | `shared` | shared-rule | ts, kotlin, swift | `shared/m6-speed-002/` | R29 |
| `M6-SPEED-003` | Unknown speed limit never turns red and never plays a sound | `client` | shared-rule | ts, kotlin, swift | `client/m6-speed-003/` | R29 |
| `M6-SPEED-004` | 5 s grace period after a speed-limit reduction | `shared` | shared-rule | ts, kotlin, swift | `shared/m6-speed-004/` | R29 |

### 3.7 Milestone 7 — voice and sounds

| ID | Rule | Scope | Authority | Runtimes | Fixture | Origin |
|---|---|---|---|---|---|---|
| `M7-VOICE-001` | Select instruction by time/distance and priority | `shared` | shared-rule | ts, kotlin, swift | `shared/m7-voice-001/` | R16 |
| `M7-VOICE-002` | Filter voice/sound by mode (normal, alerts only, mute) | `shared` | shared-rule | ts, kotlin, swift | `shared/m7-voice-002/` | R16 |
| `M7-VOICE-003` | Ducking and restore policy (70%, 400 ms) | `client` | shared-rule | ts, kotlin, swift | `client/m7-voice-003/` | R16 |
| `M7-VOICE-004` | Discard stale speech (> 5 s and the maneuver has passed) | `shared` | shared-rule | ts, kotlin, swift | `shared/m7-voice-004/` | R16 |

### 3.8 Milestone 8 — hazards and popups

| ID | Rule | Scope | Authority | Runtimes | Fixture | Origin |
|---|---|---|---|---|---|---|
| `M8-HAZARD-001` | TTL per hazard kind | `community` | shared-rule | rust, ts, kotlin, swift | `community/m8-hazard-001/` | R16 |
| `M8-HAZARD-002` | Duplicate: same kind, ≤ 50 m, active, ≤ 10 min → confirmation | `community` | shared-rule | rust, ts, kotlin, swift | `community/m8-hazard-002/` | R16 |
| `M8-HAZARD-003` | Hazard confidence and removal | `community` | shared-rule | rust, ts, kotlin, swift | `community/m8-hazard-003/` | R16 |
| `M8-ALERT-001` | Alert: 800 m look-ahead, 60° cone, max. 5, nearest first | `shared` | shared-rule | ts, kotlin, swift | `shared/m8-alert-001/` | R16 |
| `M8-QUEUE-001` | Queue: capture order, tie-break by id, attempts, cap 5, manual retry | `shared` | shared-rule | ts, kotlin, swift | `shared/m8-queue-001/` | R16, R19 |
| `M8-IDEMPOTENCY-001` | Replay returns the original hazard and adds no confirmation | `community` | shared-rule | rust, ts, kotlin, swift | `community/m8-idempotency-001/` | R16 |
| `M8-VOTE-001` | Confirm/deny vote updates counters and confidence | `community` | shared-rule | rust, ts, kotlin, swift | `community/m8-vote-001/` | R16 |
| `M8-POPUP-001` | Priority, queue, expiry, default action and a cap of 3/30 s | `client` | shared-rule | ts, kotlin, swift | `client/m8-popup-001/` | R16 |
| `M8-STILL-001` | "Still there?" when passing at < 300 m, 6 s window | `client` | shared-rule | ts, kotlin, swift | `client/m8-still-001/` | R16 |
| `M8-RADAR-001` | Speed camera announcement at 500/300/150 m and coupling with speeding | `client` | shared-rule | ts, kotlin, swift | `client/m8-radar-001/` | R16 |
| `M8-FASTER-001` | Faster route offer ≥ 2 min or ≥ 5%; letting it expire keeps the route | `client` | shared-rule | ts, kotlin, swift | `client/m8-faster-001/` | R16 |
| `M8-REPORT-001` | Validate report: kind, point, heading, time, note ≤ 140 | `shared` | shared-rule | ts, kotlin, swift | `shared/m8-report-001/` | R16 |

### 3.9 Milestone 9 — arrival, share, planned trips

| ID | Rule | Scope | Authority | Runtimes | Fixture | Origin |
|---|---|---|---|---|---|---|
| `M9-ARRIVAL-001` | Transition to `Arrived` and clean end (timers, wake lock) | `client` | shared-rule | ts, kotlin, swift | `client/m9-arrival-001/` | R29 |
| `M9-SHARE-001` | Content and validity of the ETA link | `client` | shared-rule | ts, kotlin, swift | `client/m9-share-001/` | R29 |
| `M9-PLANNED-002` | Notification lead time = current duration + margin (default 10 min) | `client` | shared-rule | ts, kotlin, swift | `client/m9-planned-002/` | R29 |
| `M9-SUMMARY-001` | Summary metrics and rounding | `client` | shared-rule | ts, kotlin, swift | `client/m9-summary-001/` | R29 |

### 3.10 Cross-cutting

| ID | Rule | Scope | Authority | Runtimes | Fixture | Origin |
|---|---|---|---|---|---|---|
| `X-KV-001` | Local KV quotas; reject without truncating | `client` | shared-rule | ts, kotlin, swift | `client/x-kv-001/` | R17 |
| `X-FLAGS-001` | Local/build-time flag; no assignment on the server | `client` | shared-rule | ts, kotlin, swift | `client/x-flags-001/` | R12 |
| `X-TELEMETRY-001` | Apply the sample to the profile; invalid rejected without mutating the last value | `shared` | shared-rule | ts, kotlin, swift | `shared/x-telemetry-001/` | R5, R43 |
| `X-OBD-001` | Parse ELM327/PID (mode, code, formula, scale, offset) | `client` | shared-rule | kotlin, swift | `client/x-obd-001/` | R5 |
| `X-P2P-001` | SDP self-hosted; ICE Cloudflare; IPv6-first, IPv4/TURN fallback | `client` | shared-rule | ts, kotlin, swift | `client/x-p2p-001/` | R22, D15 |
| `X-TOLL-001` | Vehicle toll category and currency per country (local table) | `client` | shared-rule | ts, kotlin, swift | `client/x-toll-001/` | R26, Q8 (deferred) |
| `X-REGION-001` | Regions of interest: local cells; no list goes to the server | `client` | shared-rule | ts, kotlin, swift | `client/x-region-001/` | D18 |

### 3.11 Server and P2P

| ID | Rule | Scope | Authority | Runtimes | Fixture | Origin |
|---|---|---|---|---|---|---|
| `SRV-AUTH-001` | OIDC: validate `iss`/`aud`/`exp`/`nonce`/`state` and PKCE; no email/name | `server` | server-rule | rust | `server/srv-auth-001/` | D13 |
| `SRV-AUTH-002` | Opaque session, 7-day TTL, rotating refresh and revocation | `server` | server-rule | rust | `server/srv-auth-002/` | D13 |
| `SRV-NODE-001` | Node: 120 s TTL, 30 s heartbeat, maximum 5 per account, coarse `cell` | `server` | server-rule | rust | `server/srv-node-001/` | D14 |
| `SRV-NODE-002` | `seed` node authenticated by service token, no account, with `hazard`/`traffic`/`signal` | `server` | server-rule | rust | `server/srv-node-002/` | D20 |
| `SRV-NODE-003` | `seed` node uses `coverage: all` and is returned for any `cell`/`topic` | `server` | server-rule | rust | `server/srv-node-003/` | D25 |
| `SRV-PEER-001` | `peer_ref = HMAC(node_id, epoch, cell)`, 10 min rotation; `node_id` never goes to peers | `server` | server-rule | rust | `server/srv-peer-001/` | D15 |
| `SRV-KEY-001` | Public key rotates per epoch/cell; `PATCH` at most 1×/epoch; old key rejected | `server` | server-rule | rust | `server/srv-key-001/` | D15 |
| `SRV-RDV-001` | Rendezvous returns only `peer_ref`, key, capabilities and TTL; no account/IP/coordinate | `server` | server-rule | rust | `server/srv-rdv-001/` | D15 |
| `SRV-SIGNAL-001` | Self-hosted signaling forwards SDP/ICE without storing; does not filter `host`/`srflx` | `server` | server-rule | rust | `server/srv-signal-001/` | D15 |
| `P2P-ICE-001` | ICE with `host`/`srflx`/`relay` Cloudflare; direct before relay; failure becomes `peer_unreachable` | `shared` | shared-rule | ts, kotlin, swift | `shared/p2p-ice-001/` | D15 |
| `P2P-ICE-002` | IPv6-first: prioritizes IPv6 candidates/pairs; IPv4 and TURN are fallback | `client` | shared-rule | ts, kotlin, swift | `client/p2p-ice-002/` | D23 |
| `SRV-SIGNAL-002` | SDP offer/answer only on the self-hosted `signal`; Cloudflare does not see SDP | `server` | server-rule | rust | `server/srv-signal-002/` | D22 |
| `SRV-TURN-001` | Cloudflare STUN/TURN broker: 600 s TTL, cache and `503 turn_unavailable`; no own relay | `server` | server-rule | rust | `server/srv-turn-001/` | D15 |
| `P2P-SIGNAL-001` | Traffic-signal catalog (PG) + state (Redis); verifies signature/shape/TTL | `community` | shared-rule | rust, ts, kotlin, swift | `community/p2p-signal-001/` | D20 |
| `SRV-COMM-001` | Pod validates Ed25519/rule, deduplicates `(author_key,id)` and writes to its **own** store | `server` | server-rule | rust | `server/srv-comm-001/` | D20 |
| `SRV-COMM-002` | TTL/vacuum per kind; removes expired entries and keeps only the short traffic-signal window | `server` | server-rule | rust | `server/srv-comm-002/` | D20 |
| `SRV-COMM-003` | `snapshot`/`delta` per `cell`/`topic` with an `updated_at_ms` cursor | `server` | server-rule | rust | `server/srv-comm-003/` | D20 |
| `SRV-COMM-004` | Database-per-service: no cross-reads, no shared database, no replication | `server` | server-rule | rust | `server/srv-comm-004/` | D24 |
| `SRV-COMM-005` | Traffic signal: catalog in Postgres, state only in Redis with a 10 min TTL | `server` | server-rule | rust | `server/srv-comm-005/` | D24 |
| `SRV-INGEST-001` | Download the source with a timeout/limit, validate schema/license and normalize | `server` | server-rule | rust | `server/srv-ingest-001/` | D26 |
| `SRV-INGEST-002` | Write to the pod DB or to S3 + `ObjectIndex`; writing separate from reading | `server` | server-rule | rust | `server/srv-ingest-002/` | D26 |
| `SRV-INGEST-003` | After commit, publish `delta`/`snapshot` over WebRTC; a failure preserves the previous version | `server` | server-rule | rust | `server/srv-ingest-003/` | D26 |
| `SRV-SEED-003` | Proxy/index serves only an indexed object that has a `sha256`; version/license in the index | `server` | server-rule | rust | `server/srv-seed-003/` | D26 |
| `P2P-COMM-001` | `snapshot_request`/`snapshot`/`delta` with cursor; validates, persists and serves | `community` | shared-rule | rust, ts, kotlin, swift | `community/p2p-comm-001/` | D20 |
| `P2P-COMM-002` | Any peer with fresh data (including the BE) responds; no leader/priority | `community` | shared-rule | rust, ts, kotlin, swift | `community/p2p-comm-002/` | D20 |
| `SRV-ABUSE-001` | Invalid `peer_ref` is not forwarded; `429` with 1,2,4,8,16 s backoff | `server` | server-rule | rust | `server/srv-abuse-001/` | D21 |
| `SRV-ABUSE-002` | 5 violations/10 min → `403 ip_banned` for 24 h, HMAC key of the IP | `server` | server-rule | rust | `server/srv-abuse-002/` | D21 |
| `SRV-ABUSE-003` | A valid peer that is offline is `peer_unavailable` and does not count toward a ban; the response does not reveal existence | `server` | server-rule | rust | `server/srv-abuse-003/` | D21 |
| `SRV-S3-001` | S3 boot: `GetObject` allowed; `PutObject`/`DeleteObject` denied; otherwise it aborts | `server` | server-rule | rust | `server/srv-s3-001/` | D17 |
| `SRV-S3-002` | Seed proxy only `GET`/`HEAD`, dataset allowlist, range; no writing | `server` | server-rule | rust | `server/srv-s3-002/` | D17 |
| `SRV-SEED-001` | Rendezvous `topic=seed` only introduces peers; no object index/cache | `server` | server-rule | rust | `server/srv-seed-001/` | D19 |
| `P2P-SEED-001` | `announce`/`want`/`chunk`/`done`; 16 KiB chunk; `sha256` + manifest | `shared` | shared-rule | ts, kotlin, swift | `shared/p2p-seed-001/` | D19 |
| `P2P-SEED-002` | P2P before S3; fallback after 2 failures/2 s; serve only verified data; opt-in off Wi-Fi | `client` | shared-rule | ts, kotlin, swift | `client/p2p-seed-002/` | D19 |
| `P2P-SEED-003` | A partial object, a divergent hash or an invalid manifest is discarded | `shared` | shared-rule | ts, kotlin, swift | `shared/p2p-seed-003/` | D19 |
| `P2P-ENV-001` | Canonical Ed25519 envelope; dedupe `(key,id)`; ≤ 32 KiB; `ts_ms` ±5 min | `shared` | shared-rule | ts, kotlin, swift | `shared/p2p-env-001/` | D14 |
| `P2P-ANON-001` | No account, `node_id` or IP in the envelope; ephemeral key and `peer_ref` | `shared` | shared-rule | ts, kotlin, swift | `shared/p2p-anon-001/` | D15 |
| `P2P-REJECT-001` | Invalid signature, unknown key or `ts_ms` outside the window → discard | `shared` | shared-rule | ts, kotlin, swift | `shared/p2p-reject-001/` | D14 |

> Rules marked as deferred do not enter the v0.0.1 gate; when they do, they follow the same cycle.

---

## 4. Fixture format

### 4.1 Example

```json
{
  "fixture_id": "FX-HAZ-004-cone-60deg-in-range",
  "requirement": "REQ-HZ-004",
  "rule": "M8-ALERT-001",
  "scope": "shared",
  "authority": "shared-rule",
  "input": {
    "driver": { "point": { "lat": -4.16, "lon": -38.10 }, "heading_deg": 90, "speed_mps": 13.0 },
    "hazards": [
      { "id": "h1", "kind": "pothole", "point": { "lat": -4.16, "lon": -38.098 }, "confidence_bp": 6000 },
      { "id": "h2", "kind": "pothole", "point": { "lat": -4.16, "lon": -38.080 }, "confidence_bp": 6000 }
    ],
    "now_ms": 1730000000000
  },
  "expected": {
    "alerts": [
      { "hazard_id": "h1", "distance_m": 222.4, "bearing_deg": 90.0, "eta_s": 17.1 }
    ]
  },
  "tolerance": { "distance_m": 0.5, "eta_s": 0.5, "bearing_deg": 0.2 },
  "unordered": ["alerts"],
  "notes": "h2 is behind the 60° cone and must not alert."
}
```

### 4.2 Rules

- `fixture_id` unique and stable: `FX-<AREA>-<NNN>-<slug>`. **Never** renumber an existing case.
- `rule` exists in the registry; the scope of the file and the scope of the registry must match.
- `input` is pure data only: no function, no clock, no I/O. Every implicit input (now, ids, permissions,
  network) is an explicit field.
- `expected` is the complete relevant output. For a large payload, use `expected_file` alongside.
- A failure uses `expected_error`:
  `{ "kind": "validation", "field": "carriers[0].capacity", "code": "validation_failed" }`.
  Message text is **never** compared.
- `tolerance` only for float and never above the maximum of §5.
- `unordered` lists JSON Pointers of arrays compared without order. Otherwise, order matters.
- `notes` is documentation; it is not behavior.

### 4.3 JSON Schema (normative summary)

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Pekwaab behavior fixture",
  "type": "object",
  "required": ["fixture_id", "rule", "scope", "authority", "input"],
  "additionalProperties": false,
  "properties": {
    "fixture_id": { "type": "string", "pattern": "^FX-[A-Z]{2,6}-[0-9]{3}-[a-z0-9-]+$" },
    "requirement": { "type": "string", "pattern": "^REQ-[A-Z]{2,6}-[0-9]{3}$" },
    "rule": { "type": "string", "pattern": "^[A-Z][A-Z0-9]*-[A-Z0-9]+-[0-9]{3}$" },
    "scope": { "enum": ["shared", "client", "server"] },
    "authority": { "enum": ["shared-rule", "server-rule", "display-rule"] },
    "input": { "type": "object" },
    "expected": { "type": "object" },
    "expected_file": { "type": "string" },
    "expected_error": {
      "type": "object",
      "required": ["kind"],
      "properties": {
        "kind": { "enum": ["validation", "not_found", "conflict", "unavailable", "internal"] },
        "field": { "type": "string" },
        "code": { "type": "string" }
      }
    },
    "tolerance": { "type": "object", "additionalProperties": { "type": "number", "minimum": 0 } },
    "unordered": { "type": "array", "items": { "type": "string" } },
    "notes": { "type": "string" }
  },
  "oneOf": [
    { "required": ["expected"], "not": { "required": ["expected_error"] } },
    { "required": ["expected_file"], "not": { "required": ["expected_error"] } },
    { "required": ["expected_error"], "not": { "required": ["expected"] } }
  ]
}
```

### 4.4 Registry (`rules.json`)

```json
{
  "M8-ALERT-001": {
    "requirement": "REQ-HZ-004",
    "scope": "shared",
    "authority": "shared-rule",
    "bindings": {
      "typescript": "packages/domain/src/use_case/evaluate_hazard_alerts.ts#evaluateHazardAlerts",
      "kotlin": "native/android/domain/src/main/kotlin/com/pekwaab/domain/use_case/EvaluateHazardAlerts.kt#EvaluateHazardAlerts",
      "swift": "native/ios/Domain/Sources/PekwaabDomain/UseCase/EvaluateHazardAlerts.swift#EvaluateHazardAlerts"
    }
  }
}
```

`spec:lint` checks that the file exists and that the declared symbol is present. A stub that throws is
`error`, not `pass`.

---

## 5. Comparison and tolerance

| Type | Comparison | Example |
|---|---|---|
| Integer, string, bool, enum, null | exact | `price_source: "unknown"`, `cost_minor: null` |
| Money (`*_minor`) | exact integer | `24756` |
| Unit price (`*_micros`) | exact integer | `1390000` |
| Float with `tolerance` | `abs(actual − expected) ≤ tolerance` | `distance_m: 222,4 ± 0,5` |
| Float without `tolerance` | exact | counters, indexes |
| Arrays | order-sensitive, unless `unordered` | alerts are nearest-first |
| Objects | keys in `expected` must match; an extra key in the actual fails, unless `allow_extra: true` | prevents a silent field |
| Clock timestamp | explicit input (`now_ms`), never the wall clock | reproducible |
| Localized text | never compared; only keys and codes | no English in the fixture |

**Maximum tolerances:**

| Quantity | Tolerance |
|---|---|
| Distance | 0,5 m |
| Duration | 0,5 s |
| Speed | 0,05 m/s |
| Bearing | 0,2° |
| Energy | 0,001 kWh |
| Fuel | 0,01 L/kg |
| Money and price | exact (integers) |

A runtime that needs a larger tolerance changes `spec/behavior/tolerance.md` through the approval gate.
Widening it inside a test is a defect.

---

## 6. Runners

| Runtime | Module | Runner entry point | Framework | Command |
|---|---|---|---|---|
| TypeScript | `packages/domain` | `test/spec/runner.ts` | `bun test` | `bun run spec:ts` |
| Kotlin | `native/android/domain` | `src/test/kotlin/com/pekwaab/domain/spec/SpecFixtureTest.kt` | JUnit 5 parameterized | `./gradlew :domain:test` |
| Swift | `native/ios/Domain` | `Tests/PekwaabDomainTests/SpecFixtureTests.swift` | XCTest (dynamic cases) | `swift test` |
| Rust (`server` only) | `backend/crates/domain` | `tests/spec_fixtures.rs` | `cargo test -p pekwaab-domain` | `cargo test` |

### 6.1 Runner contract

1. Resolve the spec directory from `PEKWAAB_SPEC_DIR`, default `<repo>/spec`.
2. Load every fixture whose scope includes the runtime (`shared` + the runtime's scope).
3. Dispatch by `rule`. **A rule without a binding is `missing`, and `missing` is a failure.**
4. Compare `expected` with the produced value using §5.
5. Write a JSON report to `artifacts/spec/<runtime>.json` (and JUnit XML when the framework supports it)
   and exit non-zero on any failure, `missing` or fixture that does not parse.
6. Never skip a fixture because a port is not available. A missing required port = `error`, not
   `skipped`.

### 6.2 Report format

```json
{
  "runtime": "kotlin",
  "runtime_version": "2.0.21",
  "spec_version": "2026-12-03",
  "fixtures": [
    {
      "fixture_id": "FX-HAZ-004-cone-60deg-in-range",
      "rule": "M8-ALERT-001",
      "status": "pass",
      "duration_ms": 3
    }
  ],
  "summary": { "total": 41, "passed": 40, "failed": 1, "missing": 0, "error": 0 }
}
```

`status` ∈ `pass` | `fail` | `missing` | `error`.

### 6.3 Orchestrator

`bun run spec:verify` runs `spec/tools/lint.ts`, then each runner, and merges into
`artifacts/spec/verify.json`:

```text
fixture                                  ts      kotlin   swift    rust
FX-HAZ-004-cone-60deg-in-range           pass    pass     pass     pass
FX-FCS-002-unknown-price-not-zero        —       —        —        pass
FX-UNI-003-miles-from-meters             pass    pass     pass     —
```

A `—` cell only when the scope excludes the runtime. Any other gap fails. A missing report is a failure,
not empty success. `spec:verify --reports-only` merges existing reports (local iteration and CI merge).

---

## 7. Gherkin scenarios

One file per visible flow. The scenario references the requirement and fixtures; it does not replace the
domain test.

| File | Flow | Requirement | Fixtures |
|---|---|---|---|
| `app_open.feature` | open on the map, permission, GPS missing | R20 | `M1-LOC-001`, `M1-THEME-001` |
| `vehicle_management.feature` | list, add, edit, remove, select | R42, R43 | `M1-VEHICLE-001/002` |
| `poi_layers.feature` | turn a layer on/off on the map and in Settings | D11 | `M1-POI-001/002` |
| `day_night.feature` | auto by sunset and override | D12 | `M1-THEME-001` |
| `search_destination.feature` | search, choose, Home/Work, recents | R21, R41 | `M2-*` |
| `route_preview.feature` | alternatives, forecast, cost, Go | R32, R37 | `M3-*` |
| `route_options.feature` | avoid tolls/highways, recalculation | R29 | `M3-ROUTE-001` |
| `stops.feature` | add, reorder, remove, dwell | R15, R29 | `M4-*` |
| `navigation.feature` | banner, ETA, off-route, recalculation | R29 | `M5-*` |
| `speed_limit.feature` | speeding states, no limit | R29 | `M6-*` |
| `voice.feature` | instructions, modes, ducking | R16 | `M7-*` |
| `hazard_report.feature` | report online/offline, dedupe, queue | R16 | `M8-*` |
| `hazard_alert.feature` | cone alert, "is it still there?" | R16 | `M8-ALERT-001`, `M8-STILL-001` |
| `arrival_share.feature` | arrival, summary, share ETA | R29 | `M9-*` |
| `offline_mode.feature` | cache, timestamp, queue, retry | R13 | `M3-COVERAGE-001`, `M8-QUEUE-001` |
| `settings.feature` | language, units, currency, corridor | R39–R42 | `M1-SETTINGS-001`, `M1-UNITS-001/002` |

---

## 8. CI and drift detection

```text
job spec-lint      bun run spec:lint                 schema, registry, bindings, tolerance
job spec-ts        bun run spec:ts                   ─┐
job spec-kotlin    ./gradlew :domain:test             │ each one writes artifacts/spec/<runtime>.json
job spec-swift     swift test                         │
job spec-rust      cargo test -p pekwaab-domain     ─┘
job spec-gate      bun run spec:verify --reports-only
                   fails on failed/missing/error; publishes the matrix
```

Gate rules:

1. **No silent skip.** A runtime that does not report a fixture in its scope fails.
2. **No missing binding.** `spec-lint` checks file and symbol; a stub that throws is `error`.
3. **No scope smuggling.** A `server` fixture with a client binding fails.
4. **No hidden fixture mutation.** Fixture and domain changes enter the same approval package, with a
   diff visible to the owner.
5. **Determinism.** The fixture contains `now_ms`, ids and permissions; a runner that reads the
   clock/network is fixed.
6. **The matrix is the evidence.** `verify.json` + a comment on the PR are attached to the QA report.

The pre-push hook runs `bun run spec:verify` for convenience; the real gate is CI.

---

## 9. How to add, change or remove a rule

1. **Requirement.** Add `REQ-<AREA>-<NNN>` to `requirements.md` with one sentence and the ports.
2. **Registry.** Add it to the registry with `scope` and `authority`. `server-rule` when it needs a
   catalog or community data; `shared-rule` when it must work offline; `display-rule` when it only
   maps a value to display.
3. **Fixtures.** At minimum the happy path, the boundary (missing/zero/limit) and, if the rule fails, an
   error.
4. **Gherkin.** Add a scenario if it is visible to the driver, referencing the requirement and fixtures.
5. **TypeScript first.** Implement in the domain with fake tests; run `bun run spec:ts` and
   `spec:lint`.
6. **Stop for approval** of the spec + domain package (diff + red/green).
7. **After approval**, implement in Kotlin, Swift and (for `shared`/`server`) Rust, adding bindings. No
   implementation adds a special case not covered by a fixture.
8. **Wire the UI** in each client: a command in `ui-domain` + a port method if necessary. The UI action
   is translated once.
9. **Prove parity** with the checklist in §10 and attach `verify.json`.

Removal follows the same path: delete the fixtures, the registry entry and all bindings in the same
package.

---

## 10. Parity checklist

Before declaring a cross-platform change ready. Each item is yes/no; a "no" needs a registered exception
or a TODO naming the missing client.

- [ ] Rule registered with the correct scope and authority.
- [ ] Every fixture validates against the schema.
- [ ] Every runtime in the scope reports `pass` on every fixture.
- [ ] No runtime reports `missing` or `error`.
- [ ] Cases include the boundary and, when applicable, an error.
- [ ] Money compared as an integer; no float equality on money.
- [ ] Floats within tolerance; no tolerance widened locally.
- [ ] Identical ordering and tie-break (queue, alerts, stops).
- [ ] `unknown` has the same shape (null cost, `price_source: "unknown"`), never zero.
- [ ] The same validation produces the same message **key** and the same field path.
- [ ] Units: canonical inside; conversion only in the display layer.
- [ ] Requirement ID in the comment/test that implements it.
- [ ] Screen, labels and empty/error/offline/permission states in all three clients.
- [ ] i18n keys in all locales; no literal copy.
- [ ] The UI action maps to the same business command in all three clients.
- [ ] Android Auto/CarPlay expose an equivalent surface or a registered exception.
- [ ] Identical offline: queue order, attempt cap, cache range.
- [ ] Telemetry and permissions degrade to the same states.
- [ ] Day/night, reduced motion and accessibility minimums in all of them.
- [ ] Acceptance scenario re-run when the driven flow changes.
- [ ] `bun run spec:verify` and the per-runtime gates green, with evidence.
- [ ] Owner approved spec + domain before adapters and UI.

---

## 11. Platform exceptions

Valid only when written here, approved in `docs/approvals/` and reflected in `SPECs.md`.

| ID | Platform | Constraint | Allowed difference | Still mandatory |
|---|---|---|---|---|
| `PX-1` | Android Auto | the template forbids overlay and free list | limited list; no layer toggle in the car | same alerts/order/voice |
| `PX-2` | CarPlay | no free typing while moving | destination via list/recents/saved/voice | same results and validation |
| `PX-3` | Web | no background location with the tab closed | navigation pauses; no fake keep-alive | "navigation paused" state |
| `PX-4` | Web | speech recognition varies by browser | `speechAvailable: false` shows text/list | same resolution after the text |
| `PX-5` | iOS | background limits | position may be sparse | stale marked, never live |
| `PX-6` | All | OBD-II hardware may be missing | the port reports `unsupported` | manual entry always available |

Any difference outside this table is drift.

---

## 12. Prototype and contract

The prototype (D9):

- lives in `prototypes/<work-id>/` and is **never** merged into `apps/web`;
- is not the fourth implementation and gets no binding;
- validates interaction, states and criteria before programming;
- generates Playwright that becomes the UI contract for PWA, Android and iOS.

If the prototype reveals a rule change, the rule goes back to the spec + fixture + approval cycle. The
prototype is never the source of truth.

---

## 13. Anti-patterns

| Wrong | Why it fails | Right |
|---|---|---|
| "We'll match the other platform by hand later" | invisible drift until the driver notices | fixture now; a TODO with an owner only if unavoidable |
| Implementing a `server-rule` in the client "for speed" | two authorities, two answers | call the API and cache with a timestamp |
| A rule without a fixture "because only one platform uses it" | it will be copied | fixture in `client` scope |
| Comparing a formatted string across platforms | a locale difference is not behavior | compare values and keys |
| Increasing the tolerance inside the test | hides a real rounding divergence | change `tolerance.md` via approval |
| A fixture that reads the clock/network | flake, then skip | `now_ms` and explicit inputs |
| Copying Kotlin into Swift | divergence on the first fix | independent implementation behind the same fixtures |
| Skipping a fixture because the port is not supported | green build, broken product | return the documented state and assert |
| Storing a rule in a component/hook/SQL/manifest | two sources of truth | rule in the domain |

---

## 14. Cross-platform definition of done

1. `REQ-*` written, rule registered, fixtures in the right scope.
2. Every runtime in the scope passes every fixture, reported in `artifacts/spec/verify.json`.
3. The UI action maps to a business command per client, and the mapping is identical.
4. Checklist in §10 walked; exceptions registered with approval.
5. `bun run spec:verify`, the lint/test/build gates and the affected acceptance scenario green.
6. Owner approved spec + domain before adapters and UI go in.
