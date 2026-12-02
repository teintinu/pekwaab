#!/usr/bin/env node
// Measures route planning, next stops and nearby data for the reference routes.
// Usage: BASE=https://app.pekwaab.com node scripts/benchmark-routes.mjs [--json]
const BASE = (process.env.BASE ?? 'https://app.pekwaab.com').replace(/\/$/, '');
const ROUNDS = Number(process.env.ROUNDS ?? 3);

const routes = [
  {
    id: 'beberibe-trindade',
    label: 'Praia das Fontes (Beberibe-CE) → Jardim California (Trindade-GO)',
    from: { lat: -4.183, lon: -38.128 },
    to: { lat: -16.648, lon: -49.489 },
    vehicle: 'combustion',
  },
  {
    id: 'jundiai-santos',
    label: 'Jundiaí-SP → Santos-SP',
    from: { lat: -23.186, lon: -46.884 },
    to: { lat: -23.960, lon: -46.333 },
    vehicle: 'combustion',
  },
];

async function timed(path, init) {
  const started = performance.now();
  const response = await fetch(`${BASE}${path}`, init);
  const text = await response.text();
  const ms = performance.now() - started;
  if (!response.ok) {
    throw new Error(`${path}: HTTP ${response.status} ${text.slice(0, 160)}`);
  }
  return { ms, bytes: Buffer.byteLength(text), json: JSON.parse(text) };
}

function point(p) {
  return { ...p, timestamp_ms: 0 };
}

function bboxOf(points) {
  const lats = points.map((p) => p.lat);
  const lons = points.map((p) => p.lon);
  return `${Math.min(...lons)},${Math.min(...lats)},${Math.max(...lons)},${Math.max(...lats)}`;
}

async function measure(route) {
  const waypoints = [point(route.from), point(route.to)];
  const samples = { route: [], upcoming: [], hazards: [], traffic: [] };
  let routeJson;
  let upcomingJson;
  for (let i = 0; i < ROUNDS; i += 1) {
    const planned = await timed('/v1/route', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ waypoints }),
    });
    routeJson = planned.json;
    samples.route.push(planned);
    const upcoming = await timed('/v1/route/upcoming', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ waypoints, vehicle_kind: route.vehicle }),
    });
    upcomingJson = upcoming.json;
    samples.upcoming.push(upcoming);
    const bbox = bboxOf(routeJson.geometry);
    samples.hazards.push(await timed(`/v1/hazards?bbox=${bbox}`, undefined));
    samples.traffic.push(await timed(`/v1/traffic?bbox=${bbox}`, undefined));
  }
  const median = (values) => {
    const sorted = [...values].sort((a, b) => a - b);
    return sorted[Math.floor(sorted.length / 2)];
  };
  const last = (items) => items[items.length - 1];
  return {
    id: route.id,
    label: route.label,
    distanceKm: Math.round(routeJson.distance_m / 1000),
    routeMs: Math.round(median(samples.route.map((s) => s.ms))),
    routeBytes: last(samples.route).bytes,
    upcomingMs: Math.round(median(samples.upcoming.map((s) => s.ms))),
    upcomingBytes: last(samples.upcoming).bytes,
    places: upcomingJson.places?.length ?? 0,
    hazards: last(samples.hazards).json.length,
    hazardMs: Math.round(median(samples.hazards.map((s) => s.ms))),
    traffic: last(samples.traffic).json.length,
    trafficMs: Math.round(median(samples.traffic.map((s) => s.ms))),
  };
}

const results = [];
for (const route of routes) {
  process.stderr.write(`measuring ${route.id}…\n`);
  results.push(await measure(route));
}

if (process.argv.includes('--json')) {
  console.log(JSON.stringify(results, null, 2));
} else {
  console.log('| Rota | Distância | Cálculo | GeoJSON | Próximas paradas | Bytes | POIs | Perigos | Trânsito |');
  console.log('| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |');
  for (const r of results) {
    console.log(
      `| ${r.label} | ${r.distanceKm} km | ${r.routeMs} ms | ${r.routeBytes} B | ${r.upcomingMs} ms | ${r.upcomingBytes} B | ${r.places} | ${r.hazards} (${r.hazardMs} ms) | ${r.traffic} (${r.trafficMs} ms) |`,
    );
  }
}
