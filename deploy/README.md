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

Manifests live in [`k8s/`](k8s/): namespace `pekwaab-data`, `local-path` PVCs (OSRM 30 Gi,
Nominatim 80 Gi), an OSRM prepare Job, and Deployments/Services for both.

```bash
kubectl create namespace pekwaab-data
kubectl -n pekwaab-data create secret generic nominatim \
  --from-literal=NOMINATIM_PASSWORD="$(openssl rand -hex 16)"
kubectl apply -k deploy/k8s
kubectl -n pekwaab-data wait --for=condition=complete job/osrm-prepare --timeout=3h
```

Requirements: a node with at least **12 GiB RAM and ~120 GiB free disk** for both datasets; the
`local-path` storage class pins each PVC to the node where it was created. Nominatim's import takes
hours and its readiness probe waits up to 60 minutes. Point the backend at the in-cluster services:

```
OSRM_URL=http://osrm.pekwaab-data.svc.cluster.local:5000
NOMINATIM_URL=http://nominatim.pekwaab-data.svc.cluster.local:8080
```

## Updates

1. Download the new extract (`prepare.sh --force`).
2. Re-run OSRM preprocessing and restart `osrm-routed`.
3. Re-import or replicate Nominatim (its update flow is separate) and restart it.
4. Verify `curl "$OSRM_URL/route/v1/driving/-46.6,-23.5;-46.5,-23.4?overview=false"` and
   `curl "$NOMINATIM_URL/search?q=posto&format=jsonv2&limit=1"`.
