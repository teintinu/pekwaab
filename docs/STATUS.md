# Pekwaab v0.0.1 status

Last verified: 2026-12-03.

## Alpha

- PWA: https://alpha.app.pekwaab.com
- API gateway: same origin `/v1/*`
- Importer: 7,222 POIs committed to PostGIS (`last_success_ms` set).
- Charging: PostGIS stations, CCS2/Type2, connector and max-power filtering for MG4.
- Fuel: PostGIS fuel stations, 2 stops for the Kwid on the acceptance route.

Toll plazas are imported from the mirror; the alpha API returns 1 plaza and accepts a price update
(total_cents 500 after setting car price).

Evidence from the public API:

```json
{
  "route_km": 1113,
  "charging_feasible": true,
  "charging_stops": 4,
  "fuel_stops": 2
}
```

## Docker Compose acceptance

`deploy/test/compose.yaml` runs two independent car stacks, controllers, orchestrator,
MinIO, admin and importer.

```json
{
  "stops": 2,
  "acceleration": true,
  "controlsSeen": 2,
  "stoppedSeconds": 20,
  "chargingStops": 4,
  "charging_feasible": true,
  "compatible_connector_and_power": true,
  "fuelStops": 2,
  "city_search": true,
  "hazard_sent_and_received": true,
  "ok": true
}
```

## S3

- Admin uploads backups to `S3_BUCKET_BACKUPS` and returns a presigned URL.
- Importer archives raw snapshots to `S3_BUCKET_IMPORTS`.
- `deploy/sync-s3.sh` mirrors web/APK/PMTiles.
- MEGA S4 is S3-compatible but has no bucket CORS; maps need a CDN.

## Quality gates

- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` -> 254 passed
- `tsc --noEmit`

## Known gaps

- PMTiles/route-pack generation and CDN.
- Editable/P2P toll prices.
- Native libp2p on Android/iOS; js-libp2p in the web client.
- Production image tag/rollout and store artifacts.
- MEGA S4 real credentials/endpoint validation.
