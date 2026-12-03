# Pekwaab v0.0.1 status

Last verified: 2026-12-03. **Project paused by the user.**

## Alpha

- PWA: https://alpha.app.pekwaab.com
- API gateway: same origin `/v1/*`
- PostGIS: 17,636 amenities imported; 32 with `price_per_unit`/`price_currency`.
- Charging: PostGIS stations, connector and max-power filtering.
- Fuel: PostGIS stations; per-station fuel prices still sparse (regional fallback).
- Forecast: distance/time/energy/cost, station price before region, currency conversion on the PWA.

## Acceptance

Only **S1** is enabled: Praia das Fontes → Morro Branco, Beberibe-CE, electric `car-mg4`, full,
no stops. The compose run produced:

```text
deploy/test/artifacts/S1/car-mg4.webm
deploy/test/artifacts/S1/car-mg4.log
deploy/test/artifacts/S1/car-mg4.txt
deploy/test/artifacts/S1/report.json
deploy/test/artifacts/last-run/...
```

S1 report: route 2.6 km, progress 2.6 km, average GPS deviation 4.2 m, max 5 m, 0 off-route samples,
simulated average 90 km/h. **Known limitation:** the video currently shows only the opening/planning
page, not the route execution (P0 TODO). S2–S4/M1–M4/L1–L2 are planned but disabled.

## Quality gates

- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `tsc --noEmit`
- S1 compose scenario (run before any push/deploy).

## Known gaps

See `docs/TODO.md` P0/P1. The most important are the S1 video coverage, removing raw coordinates from
the normal UI, station-currency conversion, fuel prices, PMTiles/offline, route-option enforcement,
P2P and Android/iOS parity.
