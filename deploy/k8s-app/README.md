# Deploying Pekwaab to k3s

Tested against the private cluster (`srv1550081` control plane, `srv1159895` worker).

## 1. Backend image

`.github/workflows/backend-image.yml` builds a `linux/amd64` image and uploads it as a workflow
artifact (no registry credentials needed).

```bash
gh run list -R teintinu/pekwaab -w backend-image -L 1
gh run download <run-id> -R teintinu/pekwaab -n pekwaab-backend -D /tmp/pekwaab-image
gunzip -c /tmp/pekwaab-image/pekwaab-backend.tar.gz | docker load
docker tag pekwaab-backend:ci pekwaab-backend:v1
```

Import it into every node's containerd:

```bash
docker save pekwaab-backend:v1 | gzip -1 | \
  ssh root@srv1550081.hstgr.cloud 'gunzip | k3s ctr -n k8s.io images import -'
docker save pekwaab-backend:v1 | gzip -1 | \
  ssh root@srv1159895.hstgr.cloud 'gunzip | k3s ctr -n k8s.io images import -'
```

## 2. Static assets

The web and site pods serve host directories on the control plane:

```bash
tar -C web/dist -czf /tmp/pekwaab-web.tgz .
tar -C site -czf /tmp/pekwaab-site.tgz .
ssh root@srv1550081.hstgr.cloud 'mkdir -p /srv/pekwaab/web /srv/pekwaab/site'
ssh root@srv1550081.hstgr.cloud 'tar -C /srv/pekwaab/web -xzf -' < /tmp/pekwaab-web.tgz
ssh root@srv1550081.hstgr.cloud 'tar -C /srv/pekwaab/site -xzf -' < /tmp/pekwaab-site.tgz
```

`web/dist` must be built with `VITE_API_URL=` (empty) so the PWA calls `/v1/*` on its own origin; the
nginx config in the manifest proxies those paths to the gateway service.

## 3. DNS

The domains are registered but currently parked at `91.195.240.94`, so DNS must be changed before
cert-manager can issue certificates (HTTP-01 failures were observed until then). At the current DNS
provider/registrar, replace the parking records with the ingress addresses
(`187.124.248.88` and `187.41.110.244`):

| Name | Type | Value |
|---|---|---|
| `pekwaab.com`, `pekwaab.org`, `pekwaab.net`, `pekwaab.info` | A | both ingress IPs |
| `app.pekwaab.com` (and, if wanted, `app.` on the other TLDs) | A | both ingress IPs |
| `www.*` (optional) | A | both ingress IPs, or CNAME to the apex |

Alpha hosts (same addresses):

| Name | Type | Value |
|---|---|---|
| `alpha.pekwaab.com`, `alpha.pekwaab.org`, `alpha.pekwaab.net`, `alpha.pekwaab.info` | A | both ingress IPs |
| `alpha.app.pekwaab.com` | A | both ingress IPs |

Do not use a wildcard unless every TLD is delegated to the same zone. If the domains are delegated to
the project's own BIND (`ns1.hoda5.com`, `ns2.hoda5.com`), create the A records in the `pekwaab.*` zones
instead of at the registrar.

After the records propagate, cert-manager retries automatically; to force it:

```bash
kubectl -n pekwaab delete certificate pekwaab-tls
kubectl -n pekwaab get certificate -w
```

The same applies to `pekwaab-alpha-tls` in the alpha namespace. Until then, `http://<ingress-ip>/`
redirects to HTTPS, which has no certificate, and the ACME challenges stay pending.

## 4. Apply

```bash
kubectl -n pekwaab create secret generic pekwaab-admin \
  --from-literal=flags-admin-token="$(openssl rand -hex 24)"
kubectl apply -f deploy/k8s-app/app.yaml
kubectl -n pekwaab rollout status deploy/gateway --timeout=120s
kubectl -n pekwaab get pods,ingress,certificate
```

cert-manager issues `pekwaab-tls` once DNS resolves and port 80 reaches Traefik. Until then the
certificate stays `False` and HTTPS is unavailable; HTTP works.

## 5. Storage

`trips`, `hazards` and `flags` persist to SQLite under `/data` (`SQLITE_DIR=/data`) on three 1 GiB
`local-path` PVCs: `trips-data`, `hazards-data` and `flags-data`. The deployments use the `Recreate`
strategy because each volume is `ReadWriteOnce`; a rolling update would otherwise start the new pod
while the old one still holds the SQLite file. The alpha namespace has the same three PVCs.

- Pod restarts, image updates and rescheduling keep the data; deleting a PVC deletes it.
- `local-path` provisions the volume on one node and pins the pod there. If that node is lost the
  data is unavailable until the volume is copied to another node.
- No backup is configured. Back up the PVCs (or the three `.sqlite` files with their `-wal`) with
  your usual node/PV backup tooling.
- A fresh `flags.sqlite` is empty; recreate flags with `PUT /v1/admin/flags/{key}` (see below).

## 6. Verify

```bash
curl -s https://pekwaab.com | head
curl -s https://app.pekwaab.com/health
BASE=https://app.pekwaab.com scripts/smoke.sh
```

## Alpha and A/B releases

`alpha.yaml` is rendered from `app.yaml` with `./deploy/k8s-app/render-alpha.sh`; the alpha namespace
uses the `pekwaab-backend:alpha` image, `alpha.*` hosts and its own TLS secret.

Every push to `main` builds a fresh backend image artifact. `deploy-alpha.yml` deploys that artifact to
the alpha namespace automatically when these repository secrets exist:

| Secret | Value |
| --- | --- |
| `ALPHA_SSH_KEY` | private key whose public half is in `root`'s `authorized_keys` on both nodes (`pekwaab/.local/alpha_deploy_ed25519.pub`) |
| `ALPHA_CONTROL_HOST` | `187.124.248.88` |
| `ALPHA_WORKER_HOST` | `187.41.110.244` |

Without the secret the workflow stops with a notice and alpha stays untouched. Manual fallback:

```bash
CONTROL_HOST=root@187.124.248.88 WORKER_HOST=root@187.41.110.244 scripts/deploy-alpha.sh
```

Feature flags are the A/B mechanism. Fetch the admin token and target a user explicitly:

```bash
TOKEN=$(kubectl -n pekwaab get secret pekwaab-admin -o jsonpath='{.data.flags-admin-token}' | base64 -d)
kubectl -n pekwaab port-forward svc/flags 8087:8087 &
curl -X PUT localhost:8087/v1/admin/flags/beta_ui \
  -H "x-admin-token: $TOKEN" -H 'content-type: application/json' \
  -d '{"key":"beta_ui","description":"Experimental interface","enabled":true,
       "rollout_percent":0,"allowlist":["user-123"]}'
curl 'localhost:8087/v1/flags?user_id=user-123'   # enabled=true for user-123
curl 'localhost:8087/v1/flags?user_id=user-999'   # enabled=false for everyone else
```

`rollout_percent` gives a deterministic percentage rollout; `allowlist` selects individual users
before the main release. The same controls exist in alpha (`pekwaab-alpha` namespace).

## Alpha environment

`alpha.yaml` mirrors the production app in namespace `pekwaab-alpha`, using the `pekwaab-backend:alpha`
image (built from every push to `main` by the backend workflow) and the `alpha.*` hosts:

- `alpha.pekwaab.com`, `alpha.pekwaab.org`, `alpha.pekwaab.net`, `alpha.pekwaab.info` → site
- `alpha.app.pekwaab.com` → web app
- static assets live in `/srv/pekwaab-alpha/{web,site}` on the control plane

```bash
kubectl -n pekwaab-alpha create secret generic pekwaab-admin \
  --from-literal=flags-admin-token="$(openssl rand -hex 24)"
kubectl apply -f deploy/k8s-app/alpha.yaml
```

Feature flags decide which users see experimental features. The flags service reads
`FLAGS_ADMIN_TOKEN` from the `pekwaab-admin` secret (replace the placeholder before applying). To give
one device access to a beta feature:

```bash
kubectl -n pekwaab exec deploy/flags -- true   # port-forward instead of exposing it:
kubectl -n pekwaab port-forward svc/flags 8087:8087 &
curl -H "x-admin-token: $TOKEN" -X PUT localhost:8087/v1/admin/flags/beta_ui \
  -H 'content-type: application/json' \
  -d '{"description":"Beta UI","enabled":true,"rollout_percent":0,"allowlist":["<device-id>"]}'
```

The same flag can be set in `pekwaab-alpha` to test a feature there before promoting it to production.

## Updating

- Backend: rebuild/import the image, then `kubectl -n pekwaab rollout restart deploy/<service>`.
- Web/site: re-extract the tarballs; nginx serves the new files without a restart.


## PostGIS amenities (real next stops)

The production routing service uses the demo amenities unless `POSTGIS_URL` is set. To enable real
OpenStreetMap places:

```bash
kubectl -n pekwaab create secret generic postgis \
  --from-literal=password="$(openssl rand -hex 16)" \
  --from-literal=url="postgres://pekwaab:<same password>@postgis:5432/pekwaab"
kubectl apply -f deploy/k8s-app/postgis.yaml
kubectl -n pekwaab rollout status deploy/postgis
kubectl apply -f deploy/k8s-app/osm-import-job.yaml     # one shot, downloads the São Paulo state extract
kubectl -n pekwaab logs -f job/osm-amenities-import
kubectl -n pekwaab rollout restart deploy/routing
```

Then check a São Paulo route:

```bash
curl -s https://app.pekwaab.com/v1/route/upcoming -H 'content-type: application/json' \
  -d '{"waypoints":[{"lat":-23.56,"lon":-46.64,"timestamp_ms":0},{"lat":-23.48,"lon":-46.55,"timestamp_ms":0}],"vehicle_kind":"combustion"}'
```

The import Job downloads the Geofabrik Sudeste extract (~865 MB) and writes only amenity nodes. Re-run
it with `kubectl delete job osm-amenities-import` and apply again. The routing deployment receives
`POSTGIS_URL` through the optional `postgis` secret, so alpha/beta without that secret keep using the
demo list.
