#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
docker build -t pekwaab-test:local .
docker compose -f deploy/test/compose.yaml up --build --abort-on-container-exit --exit-code-from orchestrator
