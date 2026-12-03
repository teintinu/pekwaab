# Acceptance scenario plan

Naming:

- **S<number>** — simple: one car, same country, no stops.
- **M<number>** — medium: one added complexity (stop, toll, border, charging constraint).
- **L<number>** — large: multiple cars/stops/countries/energy sources.

Only **S1 is enabled now**. Each scenario is introduced only after the previous one passes in the compose
suite. The runner currently executes `SCENARIOS` in `orchestrator/server.mjs`; add the next entry there
only when its turn is approved.

## S1 (active)

Praia das Fontes → Morro Branco, Beberibe-CE. One electric car, full battery, no stops. Same country.

Artifacts: `S1/car-mg4.webm`, `S1/car-mg4.log`, `S1/car-mg4.txt`; GPS comparison in `S1/report.json`.
The `car-kwid` stack uses profile `kwid` and is not started for S1.

## Planned, not running

- **S2** — same corridor, one charging stop.
- **S3** — combustion car, full tank, no stops.
- **S4** — flex car, fuel price/consumption check.
- **M1** — one planned stop.
- **M2** — toll plaza on route.
- **M3** — cross-border route with currency change.
- **M4** — low battery requiring a charger with a specific connector.
- **L1** — Umuarama-PR → Parati-RJ → Niterói-RJ, electric + flex, full, two cars.
- **L2** — multiple stops, hazards, tolls and mixed currencies.

Do not enable the next scenario until S1 produces videos, logs and a clean GPS report.
