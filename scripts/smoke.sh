#!/usr/bin/env bash
# End-to-end smoke test against a running gateway.
# Usage: BASE=http://127.0.0.1:8080 scripts/smoke.sh
set -euo pipefail

BASE="${BASE:-http://127.0.0.1:8080}"
BODY="$(mktemp)"
trap 'rm -f "$BODY"' EXIT

api() { curl -fsS --max-time 15 "$@"; }

echo "→ health"
api "$BASE/health" | python3 -c 'import sys,json; d=json.load(sys.stdin); assert d["status"]=="ok", d; print("  ok", d["version"])'

echo "→ vehicle"
api -X PUT "$BASE/v1/vehicle" -H 'content-type: application/json' -d '{
  "kind":"electric","battery_kwh_usable":60,"reference_consumption_wh_per_km":160,
  "mass_kg":1900,"drag_area":0.62,"soc_percent":80}' >/dev/null

echo "→ energy estimate with climb"
api -X POST "$BASE/v1/trips/estimate" -H 'content-type: application/json' -d '{
  "points":[{"lat":0,"lon":0,"altitude_m":700,"timestamp_ms":0},
            {"lat":0.01,"lon":0,"altitude_m":800,"timestamp_ms":60000}]}' >"$BODY"
python3 - "$BODY" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
assert d["energy_wh"] > 500, d
assert d["altitude_gain_m"] == 100, d
print("  ok", round(d["energy_wh"]), "Wh")
PY

echo "→ route"
api -X POST "$BASE/v1/route" -H 'content-type: application/json' -d '{
  "waypoints":[{"lat":-23.55,"lon":-46.63,"timestamp_ms":0},
               {"lat":-23.40,"lon":-46.50,"timestamp_ms":0}]}' >"$BODY"
python3 - "$BODY" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
assert d["distance_m"] > 0 and len(d["geometry"]) >= 2, d
assert len(d.get("steps", [])) >= 1, d
print("  ok", round(d["distance_m"] / 1000, 1), "km")
PY

echo "→ search"
api "$BASE/v1/search?q=posto" >"$BODY"
python3 - "$BODY" <<'PY'
import json, sys
places = json.load(open(sys.argv[1]))
assert places and places[0]["kind"] == "fuel", places
print("  ok", places[0]["name"])
PY

echo "→ traffic"
api "$BASE/v1/traffic?bbox=-47.2,-24,-46,-22.5" >"$BODY"
python3 - "$BODY" <<'PY'
import json, sys
items = json.load(open(sys.argv[1]))
assert len(items) >= 1, items
print("  ok", len(items), "incidents")
PY

echo "→ hazard report, list and vote"
api -X POST "$BASE/v1/hazards" -H 'content-type: application/json' \
  -H "idempotency-key: smoke-$(date +%s)" -d '{"kind":"pothole","lat":-23.5,"lon":-46.6}' >"$BODY"
ID="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["id"])' "$BODY")"
api "$BASE/v1/hazards?bbox=-47,-24,-46,-23" >"$BODY"
python3 - "$BODY" <<'PY'
import json, sys
items = json.load(open(sys.argv[1]))
assert len(items) >= 1, items
print("  ok", len(items), "visible")
PY
api -X POST "$BASE/v1/hazards/$ID/votes" -H 'content-type: application/json' \
  -d '{"vote":"confirm"}' >"$BODY"
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["confirmations"]>=1, d; print("  ok confirmed")' "$BODY"

echo "→ charging plan"
api -X POST "$BASE/v1/charging/plan" -H 'content-type: application/json' -d '{
  "points":[{"lat":-23.55,"lon":-46.63,"timestamp_ms":0},
            {"lat":-23.40,"lon":-46.50,"timestamp_ms":60000}],
  "reserve_percent":10,"start_soc_percent":80}' >"$BODY"
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert "feasible" in d, d; print("  ok feasible:", d["feasible"])' "$BODY"

echo "→ OBD-II telemetry updates SoC"
api -X POST "$BASE/v1/obd2/telemetry" -H 'content-type: application/json' \
  -d '{"soc_percent":61.5}' >"$BODY"
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["soc_percent"]==61.5, d; print("  ok SoC 61.5%")' "$BODY"

echo "→ personal key-value store"
api -X PUT "$BASE/v1/kv/settings/theme" -H 'content-type: application/json' \
  -H 'x-owner-id: smoke-device-01' -d '{"value":"dark"}' >"$BODY"
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["value"]=="dark", d; print("  ok stored")' "$BODY"
api "$BASE/v1/kv" -H 'x-owner-id: smoke-device-01' >"$BODY"
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["keys"]==1, d; print("  ok usage", d["total_bytes"], "bytes")' "$BODY"

echo "SMOKE OK"
