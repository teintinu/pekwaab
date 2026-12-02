#!/usr/bin/env bash
# Starts Nominatim; the first run imports the Brazil extract (hours, needs ~8 GB RAM).
set -euo pipefail
cd "$(dirname "$0")"
if [[ ! -f .env ]]; then
  echo "NOMINATIM_PASSWORD=$(openssl rand -hex 16)" > .env
  echo "Wrote a random password to deploy/nominatim/.env (keep it private)."
fi
docker compose up -d
echo "Import takes hours. Follow it with: docker compose logs -f nominatim"
echo "Health: curl 'http://127.0.0.1:8080/search?q=posto&format=jsonv2&limit=1'"
