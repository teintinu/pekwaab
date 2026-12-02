#!/usr/bin/env bash
# Renders alpha.yaml from app.yaml by renaming the namespace/hosts and using the alpha image.
set -euo pipefail
cd "$(dirname "$0")"

sed -e 's/namespace: pekwaab$/namespace: pekwaab-alpha/' \
    -e 's/^  name: pekwaab$/  name: pekwaab-alpha/' \
    -e 's/pekwaab-backend:v1/pekwaab-backend:alpha/' \
    -e 's#/srv/pekwaab/#/srv/pekwaab-alpha/#' \
    -e 's/pekwaab-redirect-https/pekwaab-alpha-redirect-https/' \
    -e 's/pekwaab-tls/pekwaab-alpha-tls/' \
    -e 's/host: app\.pekwaab\.com/host: alpha.app.pekwaab.com/' \
    -e 's/host: pekwaab\.com/host: alpha.pekwaab.com/' \
    -e 's/host: pekwaab\.org/host: alpha.pekwaab.org/' \
    -e 's/host: pekwaab\.net/host: alpha.pekwaab.net/' \
    -e 's/host: pekwaab\.info/host: alpha.pekwaab.info/' \
    -e 's/^        - app\.pekwaab\.com$/        - alpha.app.pekwaab.com/' \
    -e 's/^        - pekwaab\.com$/        - alpha.pekwaab.com/' \
    -e 's/^        - pekwaab\.org$/        - alpha.pekwaab.org/' \
    -e 's/^        - pekwaab\.net$/        - alpha.pekwaab.net/' \
    -e 's/^        - pekwaab\.info$/        - alpha.pekwaab.info/' \
    app.yaml > alpha.yaml
echo "rendered alpha.yaml"
