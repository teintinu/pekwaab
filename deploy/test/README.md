# Two-car acceptance environment

Starts two independent Pekwaab car stacks (trips/charging/gateway/web/controller) on one host, sharing
PostGIS, routing and hazards. This mirrors "both drivers on alpha, separate screens".

```sh
docker compose -f deploy/test/compose.yaml up --build
```

- Car 1 PWA/controller: http://localhost:8081 · http://localhost:7001
- Car 2 PWA/controller: http://localhost:8082 · http://localhost:7002
- Gateway: 9081/9082
- Orchestrator runs the Umuarama → Parati + Resende → Niterói scenario and exits with the JSON report.

The PostGIS seed contains the fuel/charging POIs along the corridor with power/connector tags when present.
