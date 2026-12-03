# Two-car acceptance environment

Starts two independent Pekwaab car stacks (trips/charging/gateway/web/controller) on one host, sharing
PostGIS, routing and hazards. This mirrors "both drivers on alpha, separate screens".

```sh
docker build -t pekwaab-test:local .
docker compose -f deploy/test/compose.yaml up -d --build
docker compose -f deploy/test/compose.yaml wait orchestrator
docker compose -f deploy/test/compose.yaml down --remove-orphans
```

- Car 1 PWA/controller: http://localhost:18081 · http://localhost:17001
- Admin/S3 backup: http://localhost:18092/api/backup
- Car 2 PWA/controller: http://localhost:18082 · http://localhost:17002
- Gateway: 19081/19082
- Orchestrator runs the Umuarama → Parati → Niterói scenario and exits with the JSON report.

With MinIO running, `GET /api/backup` on the admin service returns a JSON object with bucket/key/presigned URL; the same code uses MEGA S4 env vars.

The `importer` service downloads/updates fuel and charging POIs from Overpass into the persistent `postgis-data` volume. It refreshes every 24 h and exposes `/import` on port 8091.


## Latest run (local compose)

```json
{
  "route_km": 1122,
  "chargingStops": 4,
  "city_search": true,
  "stops": 1,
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

The orchestrator exercises: two independent car stacks, registration, Umuarama → Parati →
Niterói, one planned stop, acceleration from 0 to 100 km/h over some seconds, 12 simulated hours with speed bumps/signals/radars, automatic
charging and fuel stops from the imported PostGIS data, and a hazard sent by car 1 and read by car 2.

The MG4 profile declares CCS2 and 120 kW; every selected stop is checked for CCS2 and power ≤ 120 kW. The Kwid plans fuel stops from the imported PostGIS fuel stations (2 stops in this run).

## Test videos

The `video` service records one browser video per vehicle while the orchestrator runs:

- `deploy/test/artifacts/car1-mg4.webm`
- `deploy/test/artifacts/car2-kwid.webm`

The folder is ignored by Git, so the videos stay local for easy viewing. The orchestrator calls the
recorder at the start and closes it at the end; the filenames are also reported in the acceptance JSON
under `videos`.


## Named scenarios

- **S1** — Praia das Fontes → Morro Branco (Beberibe-CE), electric, full, no stops.
- **C1** — Sayuri Hotel → Shopping Terra Nova (Foz do Iguaçu / Ciudad del Este), electric, full, no stops.
- **L1** — Umuarama-PR → Parati-RJ → Niterói-RJ, MG4 electric + Kwid flex, both full.

For every scenario/car the runner writes `artifacts/<scenario>-<car>.txt` and
`artifacts/<scenario>-<car>.webm`; `artifacts/report.json` compares the simulated GPS position with the
planned route point and reports average/max deviation, off-route samples and planned vs simulated duration/speed. The artifacts directory is
ignored by Git.


## Current gate

Only **S1** runs today with `car-mg4`; the `car-kwid` stack is behind the `kwid` compose profile and is
not started. S1 is the simple one-car/one-country/no-stop electric scenario from Praia das Fontes to
Morro Branco. Results live in `artifacts/S1/car-mg4.{webm,log,txt}` with `artifacts/S1/report.json`;
the previous run is moved to `artifacts/last-run/`. See `SCENARIOS.md` for the S/M/L ladder.
