# Two-car acceptance environment

Starts two independent Pekwaab car stacks (trips/charging/gateway/web/controller) on one host, sharing
PostGIS, routing and hazards. This mirrors "both drivers on alpha, separate screens".

```sh
docker compose -f deploy/test/compose.yaml up --build
```

- Car 1 PWA/controller: http://localhost:18081 · http://localhost:17001
- Car 2 PWA/controller: http://localhost:18082 · http://localhost:17002
- Gateway: 19081/19082
- Orchestrator runs the Umuarama → Parati + Resende → Niterói scenario and exits with the JSON report.

The `importer` service downloads/updates fuel and charging POIs from Overpass into the persistent `postgis-data` volume. It refreshes every 24 h and exposes `/import` on port 8091.
