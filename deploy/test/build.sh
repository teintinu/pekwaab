#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
docker build -t pekwaab-test:local .
docker compose -f deploy/test/compose.yaml up -d --build
docker compose -f deploy/test/compose.yaml wait orchestrator
code=$?
docker compose -f deploy/test/compose.yaml down --remove-orphans
[ "$code" -eq 0 ]
