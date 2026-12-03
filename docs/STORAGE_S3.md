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
