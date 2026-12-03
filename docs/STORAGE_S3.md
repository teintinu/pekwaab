# S3-compatible storage

The goal is to keep the k3s cluster for compute and small live databases, and move bytes that grow
without bound to S3/CDN.

## Buckets

| Bucket | Content | Access | Retention |
|---|---|---|---|
| `pekwaab-maps` | PMTiles, route packs, map versions | Public/CDN, Range + CORS | old versions 30 days |
| `pekwaab-imports` | raw OSM/Overpass files and import snapshots | private | 14–30 days |
| `pekwaab-backups` | backups of our SQLite/PostGIS (never third-party data) | private, encrypted | versioning + 30-day lock |
| `pekwaab-releases` | APK/AAB, site/web bundles, release artifacts | private + presigned | keep releases |
| `pekwaab-media` | hazard photos/audio (future) | private + presigned | 90 days |

## Keep on the cluster

- Live SQLite and PostGIS volumes: object storage cannot replace them safely.
- Service coordination, KV hot data and small caches.

## Admin backup upload

When these env vars are set, the admin backup endpoint uploads the ZIP and returns a presigned URL
instead of streaming the body:

```
S3_ENDPOINT=https://s3.example
S3_REGION=us-east-1
S3_ACCESS_KEY=...
S3_SECRET_KEY=...
S3_BUCKET_BACKUPS=pekwaab-backups
```

When they are absent it falls back to the previous inline ZIP download.

## Next integrations

- Importer writes raw PBF/JSON to `pekwaab-imports` before/after PostGIS update.
- Build pipeline uploads PMTiles to `pekwaab-maps` and releases to `pekwaab-releases`.
- Web/site can be served from S3/CDN, removing the nginx pods from k3s.


## MEGA S4

MEGA S4 is S3-compatible (SigV4). Use the endpoint and region shown in the MEGA S4 settings; current
documented examples include:

- `https://s3.eu-central-1.s4.mega.io` (Amsterdam, region `eu-central-1`)
- `https://s3.eu-central-2.s4.mega.io` (Luxembourg, region `eu-central-2`)
- older help pages may show `https://s3.eu-amsterdam.megas4.com`; always copy the exact endpoint from
  the MEGA S4 control panel.

The client here uses path-style addressing, which MEGA S4 accepts.

### CORS limitation

MEGA S4 does **not** provide bucket CORS configuration. That means:

- private backend uploads (backups/imports/releases) work fine;
- the PWA must **not** fetch PMTiles directly from MEGA; put a CDN that supports CORS/Range in front
  (MEGA has Cloudflare/Fastly/Bunny guides) or proxy through the backend.

### k3s secret

```sh
kubectl -n pekwaab create secret generic pekwaab-s3 \
  --from-literal=endpoint='https://s3.eu-central-1.s4.mega.io' \
  --from-literal=region='eu-central-1' \
  --from-literal=access_key='<access key>' \
  --from-literal=secret_key='<secret key>' \
  --from-literal=bucket_backups='pekwaab-backups'
```

The admin deployment reads these keys optionally. Recreate the admin pod after changing the secret.

### Buckets to create in MEGA S4

Create `pekwaab-backups`, `pekwaab-imports`, `pekwaab-releases` as private buckets, and
`pekwaab-maps` if you will front it with a CDN. Keep all four private at the bucket level; public
map delivery should be through the CDN/origin-pull, not a public MEGA bucket.


## Syncing build assets

`deploy/sync-s3.sh` mirrors the PWA, an APK or a PMTiles directory:

```sh
S3_ENDPOINT=https://s3.eu-central-1.s4.mega.io S3_REGION=eu-central-1 \
S3_ACCESS_KEY=... S3_SECRET_KEY=... ./deploy/sync-s3.sh web
S3_ENDPOINT=... ./deploy/sync-s3.sh apk android/app-release.apk
S3_ENDPOINT=... ./deploy/sync-s3.sh maps ./pmtiles
```

It uses `mc` when available, otherwise the AWS CLI. Buckets stay private; public map delivery still needs
a CDN with CORS/Range because MEGA S4 has no bucket CORS.
