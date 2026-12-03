#!/usr/bin/env bash
# Renders alpha.yaml from app.yaml by renaming the namespace/hosts and using the alpha image.
set -euo pipefail
cd "$(dirname "$0")"

perl -pe '
  s/namespace: pekwaab\b/namespace: pekwaab-alpha/g;
  s/^  name: pekwaab$/  name: pekwaab-alpha/;
  s/pekwaab-backend:v[0-9]+/pekwaab-backend:alpha/g;
  s#/srv/pekwaab/#/srv/pekwaab-alpha/#g;
  s/pekwaab-redirect-https/pekwaab-alpha-redirect-https/g;
  s/pekwaab-tls/pekwaab-alpha-tls/g;
  s/host: app\.pekwaab\.com/host: alpha.app.pekwaab.com/g;
  s/host: pekwaab\.com/host: alpha.pekwaab.com/g;
  s/host: pekwaab\.org/host: alpha.pekwaab.org/g;
  s/host: pekwaab\.net/host: alpha.pekwaab.net/g;
  s/host: pekwaab\.info/host: alpha.pekwaab.info/g;
  s/^        - app\.pekwaab\.com$/        - alpha.app.pekwaab.com/;
  s/^        - pekwaab\.com$/        - alpha.pekwaab.com/;
  s/^        - pekwaab\.org$/        - alpha.pekwaab.org/;
  s/^        - pekwaab\.net$/        - alpha.pekwaab.net/;
  s/^        - pekwaab\.info$/        - alpha.pekwaab.info/;
' app.yaml > alpha.yaml
echo "rendered alpha.yaml"
