#!/usr/bin/env bash
# Deploys the newest backend image artifact of this repository to the alpha namespace.
#
#   CONTROL_HOST=root@187.124.248.88 WORKER_HOST=root@187.41.110.244 scripts/deploy-alpha.sh
#
# Requires: gh (authenticated), docker, ssh access to both nodes, kubectl via `k3s kubectl` on the
# control node, and an alpha.yaml already applied once (deploy/k8s-app/render-alpha.sh).
set -euo pipefail
cd "$(dirname "$0")/.."

: "${CONTROL_HOST:?set CONTROL_HOST, e.g. root@187.124.248.88}"
: "${WORKER_HOST:?set WORKER_HOST, e.g. root@187.41.110.244}"
SSH_OPTS=${SSH_OPTS:--o BatchMode=yes -o UserKnownHostsFile=/dev/null -o StrictHostKeyChecking=no}

RUN=$(gh run list -R teintinu/pekwaab -w "backend image" -L 1 --json databaseId,status,conclusion --jq '.[0] | select(.status=="completed" and .conclusion=="success") | .databaseId')
[[ -n "$RUN" ]] || { echo "no successful backend image run found" >&2; exit 1; }
echo "using backend image run $RUN"

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
gh run download "$RUN" -R teintinu/pekwaab -n pekwaab-backend-alpha -D "$TMP"
gzip -dc "$TMP"/*.tar.gz | docker load
docker tag pekwaab-backend:alpha pekwaab-backend:alpha

for host in "$CONTROL_HOST" "$WORKER_HOST"; do
  echo "importing image on $host"
  # shellcheck disable=SC2086
  docker save pekwaab-backend:alpha | gzip -1 | ssh $SSH_OPTS "$host" 'gunzip | k3s ctr -n k8s.io images import -'
done

# shellcheck disable=SC2086
ssh $SSH_OPTS "$CONTROL_HOST" 'k3s kubectl -n pekwaab-alpha rollout restart deploy/gateway deploy/trips deploy/charging deploy/hazards deploy/traffic deploy/routing deploy/search deploy/flags deploy/kv && k3s kubectl -n pekwaab-alpha rollout status deploy/gateway --timeout=180s'
echo "alpha deployed"
