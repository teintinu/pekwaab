# Self-hosted routing and search

The public OSRM and Nominatim instances are demos: they rate-limit, may change, and their usage
policies do not allow production traffic or bulk downloads. Run your own.

| Service | Port | Image | Typical size |
|---|---|---|---|
| OSRM (Brazil car profile, MLD) | 5000 | `ghcr.io/project-osrm/osrm-backend` | ~4 GB RAM, 20 GB disk |
| Nominatim (Brazil, no Wikipedia import) | 8080 | `mediagis/nominatim:4.4` | ~8 GB RAM, 60 GB disk |

Point Pekwaab at them:

```bash
OSRM_URL=http://<host>:5000
NOMINATIM_URL=http://<host>:8080
```

## OSRM

```bash
cd deploy/osrm
./prepare.sh              # downloads the Brazil extract if missing (~1.5 GB) and preprocesses it
docker compose up -d      # osrm-routed on :5000
```

Preprocessing (`osrm-extract` + `osrm-partition` + `osrm-customize`) runs once and takes tens of
minutes; the compose file skips it when `/data/brazil-latest.osrm` already exists. Re-run
`prepare.sh --force` after updating the extract (Geofabrik publishes daily).

## Nominatim

```bash
cd deploy/nominatim
./prepare.sh              # downloads the extract into ./data
docker compose up -d      # first start imports for hours; watch the logs
```

`IMPORT_WIKIPEDIA=false` keeps the import manageable. Set `NOMINATIM_PASSWORD` in a local `.env`
(never commit it). The image pins the PostgreSQL version, so keep its volume.

## Kubernetes (k3s)

Both services are long-running stateful pods with large volumes. The simplest path is to run the
compose files on a VPS with enough RAM/disk and expose them through the cluster ingress, rather than
importing OSM data inside k3s. If you want them in-cluster, use a `PersistentVolume` per service and
run the prepare step as a Job that writes the OSRM dataset and the Nominatim database.

## Updates

1. Download the new extract (`prepare.sh --force`).
2. Re-run OSRM preprocessing and restart `osrm-routed`.
3. Re-import or replicate Nominatim (its update flow is separate) and restart it.
4. Verify `curl "$OSRM_URL/route/v1/driving/-46.6,-23.5;-46.5,-23.4?overview=false"` and
   `curl "$NOMINATIM_URL/search?q=posto&format=jsonv2&limit=1"`.
