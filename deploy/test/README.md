# Two-car acceptance environment

Starts two independent Pekwaab car stacks (trips/charging/gateway/web/controller) on one host, sharing
PostGIS, routing and hazards. This mirrors "both drivers on alpha, separate screens".

```sh
docker compose -f deploy/test/compose.yaml up --build
```

- Car 1 PWA/controller: http://localhost:18081 · http://localhost:17001
- Admin/S3 backup: http://localhost:18092/api/backup
- Car 2 PWA/controller: http://localhost:18082 · http://localhost:17002
- Gateway: 19081/19082
- Orchestrator runs the Umuarama → Parati + Resende → Niterói scenario and exits with the JSON report.

With MinIO running, `GET /api/backup` on the admin service returns a JSON object with bucket/key/presigned URL; the same code uses MEGA S4 env vars.

The `importer` service downloads/updates fuel and charging POIs from Overpass into the persistent `postgis-data` volume. It refreshes every 24 h and exposes `/import` on port 8091.


## Latest run (local compose)

```json
{
  "route_km": 1122,
  "chargingStops": 4,
  "city_search": true,
  "stops": 2,
  "acceleration": true,
  "controls_seen": 2,
  "stopped_seconds": 20,
  "simulated_hours": 12,
  "hazard_sent_and_received": true,
  "compatible_connector_and_power": true,
  "charging_feasible": true,
  "fuel_stops_kwid": 2,
  "ok": true
}
```

The orchestrator exercises: two independent car stacks, registration, Umuarama → Parati + Resende →
Niterói, two planned stops, acceleration from 0 to 100 km/h over some seconds, 12 simulated hours with speed bumps/signals/radars, automatic
charging and fuel stops from the imported PostGIS data, and a hazard sent by car 1 and read by car 2.

The MG4 profile declares CCS2 and 120 kW; every selected stop is checked for CCS2 and power ≤ 120 kW. The Kwid plans fuel stops from the imported PostGIS fuel stations (2 stops in this run).

## Test videos

The `video` service records one browser video per vehicle while the orchestrator runs:

- `deploy/test/artifacts/car1-mg4.webm`
- `deploy/test/artifacts/car2-kwid.webm`

The folder is ignored by Git, so the videos stay local for easy viewing. The orchestrator calls the
recorder at the start and closes it at the end; the filenames are also reported in the acceptance JSON
under `videos`.
