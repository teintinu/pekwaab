# Pekwaab API v0.0.1

Base URL: `http://127.0.0.1:8080`

All bodies are JSON. Errors use `{"error":"message"}` with HTTP 4xx/5xx.

| Method | Path | Purpose |
|---|---|---|
| GET | `/health` | `{"status":"ok","version":"0.0.1"}` |
| GET | `/v1/vehicle` | current vehicle profile, 404 when unset |
| PUT | `/v1/vehicle` | create/replace the profile |
| POST | `/v1/trips/estimate` | energy for a sequence of points |
| GET | `/v1/hazards?bbox=minLon,minLat,maxLon,maxLat` | hazards in the box |
| POST | `/v1/hazards` | report a hazard; optional `Idempotency-Key` header |
| POST | `/v1/hazards/{id}/votes` | `{"vote":"confirm"|"deny"}` |
| GET | `/v1/charging/stations?bbox=...` | charging stations in the box |
| GET | `/v1/traffic?bbox=...` | traffic incidents in the box |
| GET | `/v1/alerts?lat=&lon=&heading=&speed_mps=` | hazards ahead of the driver |
| POST | `/v1/route` | route through waypoints |
| POST | `/v1/obd2/telemetry` | apply an OBD-II sample to the vehicle profile |
| GET | `/v1/flags?user_id=...` | evaluate feature flags for one device |
| GET | `/v1/kv` | quota usage for the owner |
| GET | `/v1/kv/{namespace}` | list keys and sizes |
| GET | `/v1/kv/{namespace}/{key}` | read one value |
| PUT | `/v1/kv/{namespace}/{key}` | write `{"value": "..."}` |
| DELETE | `/v1/kv/{namespace}/{key}` | delete one value |
| GET | `/v1/search?q=...&bbox=...&limit=...` | place search |
| GET | `/v1/obd2/status` | Bluetooth OBD-II link status |

## Vehicle profile

```json
{
  "kind": "electric",
  "battery_kwh_usable": 60.0,
  "reference_consumption_wh_per_km": 160.0,
  "fuel_l_per_100km": null,
  "tank_liters": null,
  "mass_kg": 1900.0,
  "drag_area": 0.62,
  "battery_soc_percent": 72.0
}
```

`kind`: `electric` | `combustion` | `hybrid`.

## Trip estimate

Request:

```json
{ "points": [ { "lat": -23.55, "lon": -46.63, "altitude_m": 760, "timestamp_ms": 1730000000000 }, ... ] }
```

Response:

```json
{
  "distance_m": 12345.6,
  "duration_s": 900,
  "average_speed_kmh": 49.4,
  "energy_wh": 2100.0,
  "fuel_liters": null,
  "breakdown": { "rolling_wh": 800, "aero_wh": 700, "grade_wh": 300, "aux_wh": 300 },
  "altitude_gain_m": 120.0
}
```

## Hazard

```json
{
  "id": "uuid",
  "kind": "pothole",
  "lat": -23.55,
  "lon": -46.63,
  "reported_at_ms": 1730000000000,
  "expires_at_ms": 1732592000000,
  "confidence": 0.6,
  "confirmations": 0,
  "denials": 0
}
```

Kinds: `accident`, `hazard`, `pothole`, `road_closure`, `construction`,
`stopped_vehicle`, `flooding`, `debris`, `animal`. There is no `police` kind.

### Offline reports

Clients must generate an `Idempotency-Key` (UUID) when the report is captured, before attempting the
network. Replaying the same key returns the original hazard and **does not** add a confirmation, so a
failed upload can be retried safely. The domain rules live in
`crates/domain/src/use_cases/sync_offline.rs`:

- upload oldest-first by `created_at_ms`;
- successful uploads leave the local queue;
- failures increment `attempts` and stay queued;
- after 5 failed attempts the report is no longer retried automatically (manual retry/discard).


## Traffic incident

```json
{
  "id": "t-sp-1",
  "kind": "jam",
  "lat": -23.5614,
  "lon": -46.6559,
  "severity": 2,
  "delay_s": 360,
  "reported_at_ms": 1730000000000,
  "expires_at_ms": 1730000900000,
  "source": "static-demo"
}
```

Kinds: `jam`, `accident`, `construction`, `road_closure`, `hazard`, `weather`. Severity is 1–3;
expired incidents are never returned. `source` is part of the payload so clients can respect each
provider's licence and attribution.


## Route

Request:

```json
{
  "waypoints": [
    {"lat": -23.55, "lon": -46.63, "timestamp_ms": 0},
    {"lat": -23.40, "lon": -46.50, "timestamp_ms": 0}
  ]
}
```

Response:

```json
{
  "geometry": [{"lat": -23.55, "lon": -46.63, "altitude_m": null, "timestamp_ms": 0}, ...],
  "distance_m": 23500.0,
  "duration_s": 1500.0,
  "steps": [
    {"instruction": "Turn right onto Rua A", "maneuver": "turn",
     "modifier": "right", "road_name": "Rua A", "distance_m": 500.0, "duration_s": 60.0}
  ]
}
```

`steps` is optional (empty when the provider has no instructions). Clients should localize the
instruction from `maneuver` + `modifier` + `road_name` instead of showing the English sentence.

The gateway proxies this to the routing service. Without `OSRM_URL` the service uses the
straight-line demo provider (70 km/h); production sets `OSRM_URL` to an OSRM server. Clients must not
assume road-network quality when the demo provider is active.


## Place search

`GET /v1/search?q=posto&bbox=-47.0,-24.0,-46.0,-23.0&limit=10`

```json
[{"id": "p1", "name": "Posto Ipiranga", "kind": "fuel",
  "lat": -23.5614, "lon": -46.6559, "address": null}]
```

`q` must be 2–120 characters, `limit` 1–20, `bbox` optional (lon-first, as elsewhere). Kinds: `fuel`,
`charging`, `food`, `parking`, `lodging`, `shop`, `attraction`, `other`. `NOMINATIM_URL` selects the
Nominatim adapter; otherwise the static demo list is used.


## OBD-II telemetry

`POST /v1/obd2/telemetry`

```json
{"soc_percent": 61.0, "speed_kmh": 72.0, "rpm": 2100, "voltage": 13.8}
```

The trips service applies the fields the profile can represent (currently state of charge for electric
and hybrid vehicles) and returns the updated profile. 404 when no profile exists, 400 for an invalid
SoC. The gateway proxies this path to the trips service.


## Feature flags (A/B)

`GET /v1/flags?user_id=<anonymous-device-id>` returns one state per flag:

```json
[{"key": "offline_map_download", "enabled": true, "assignment": "rollout"}]
```

Assignment is deterministic (`fnv1a64(user_id + ":" + key) % 100`), so a device stays on the same side
of an experiment. Order: disabled → allowlisted → rollout percentage. `user_id` must be 8–128 characters
and should be the app's persisted anonymous device id, never a personal identifier.

Administration is internal (not proxied by the public gateway):

```bash
curl -H "x-admin-token: $FLAGS_ADMIN_TOKEN" \
  -X PUT "$FLAGS_URL/v1/admin/flags/beta_ui" -H 'content-type: application/json' \
  -d '{"description":"Beta UI","enabled":true,"rollout_percent":0,"allowlist":["<device-id>"]}'
```

`FLAGS_ADMIN_TOKEN` enables the admin endpoints on the flags service; without it they return 404.


## Personal key-value store

All `/v1/kv` routes require the anonymous owner header `x-owner-id` (8–128 chars, the app's persisted
device id). Limits: 64 KiB per value, 1,000 keys and 1 MiB per owner; `namespace` and `key` are
1–64 chars of `[a-z0-9_.-]`.

```bash
curl -H 'x-owner-id: device-0001' -H 'content-type: application/json' \
  -X PUT http://localhost:8080/v1/kv/settings/theme -d '{"value":"dark"}'
curl -H 'x-owner-id: device-0001' http://localhost:8080/v1/kv
# {"keys":1,"total_bytes":4,"max_keys":1000,"max_total_bytes":1048576,"max_value_bytes":65536}
```

`PUT` returns the stored entry, `GET` returns 404 when absent, `DELETE` returns `{"deleted":bool}` and
`GET /v1/kv` returns quota usage. v0.0.1 has no authentication: the header is a device identifier, not
a credential; a token-derived owner will replace it before multi-user use.


## Hazard alerts

`GET /v1/alerts?lat=-23.5&lon=-46.6&heading=90&speed_mps=13&lookahead_m=800`

Returns at most five hazards ahead of the driver, nearest first:

```json
[{"hazard_id":"…","kind":"pothole","distance_m":220.0,"bearing_deg":90.2,"eta_s":16.9}]
```

The domain rule is shared with the web client: only visible hazards inside the look-ahead
(1–5000 m, default 800), within a 60° cone when `heading` is present, with ETA from `speed_mps`.
`heading` and `speed_mps` are optional; without a heading every hazard in range is returned.


## Next stops

`POST /v1/route/upcoming` with `{"waypoints":[…],"vehicle_kind":"electric","travelled_m":0}` returns
`{route, places}` where `places` has at most four entries ordered by distance: the vehicle's
fuel/charging category (electric → charging, otherwise fuel), lodging, food, restroom, plus any
`planned_stops` entry, which is always kept. Each place carries `id, name, category, lat, lon,
distance_m, eta_s`.

`POST /v1/route/insert-stop` with `{"waypoints":[…],"stop":{"lat":…,"lon":…}}` inserts the stop after
the origin, re-plans and returns the route; the original destination and remaining waypoints are kept.
Amenities come from Overpass when `OVERPASS_URL` is set, otherwise from the demo list.
