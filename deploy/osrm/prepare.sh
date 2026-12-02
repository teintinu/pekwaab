#!/usr/bin/env bash
# Downloads the Brazil OSM extract and preprocesses it for OSRM (MLD).
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p data
PBF=data/brazil-latest.osm.pbf

if [[ "${1:-}" == "--force" ]]; then
  rm -f "$PBF" data/brazil-latest.osrm* data/brazil-latest.osrm
fi

if [[ ! -f "$PBF" ]]; then
  echo "Downloading Brazil extract (~1.5 GB)…"
  curl -fL --retry 3 -o "$PBF.part" https://download.geofabrik.de/south-america/brazil-latest.osm.pbf
  mv "$PBF.part" "$PBF"
fi

echo "Preprocessing (this can take 20–60 minutes)…"
docker compose --profile prepare run --rm osrm-prepare
echo "Done. Start the server with: docker compose up -d osrm"
