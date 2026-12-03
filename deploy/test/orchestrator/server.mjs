import { mkdir, writeFile } from 'node:fs/promises';

const CAR1 = (process.env.CAR1 ?? 'http://localhost:7001').replace(/\/$/, '');
const CAR2 = (process.env.CAR2 ?? 'http://localhost:7002').replace(/\/$/, '');
const VIDEO = (process.env.VIDEO_URL ?? '').replace(/\/$/, '');
const OUT = process.env.ARTIFACT_DIR ?? '/out';

const SCENARIOS = [
  {
    id: 's1',
    name: 'Viagem de teste S1 - Praia das Fontes até Morro Branco em Beberibe-CE - um carro elétrico com tanque cheio sem paradas',
    cars: [{ name: 'car1', base: CAR1 }],
    origin: { lat: -4.1833, lon: -38.1167 },
    destination: { lat: -4.1667, lon: -38.1 },
    stops: [],
    full: true,
    hours: 2,
  },
  {
    id: 'c1',
    name: 'Viagem de teste C1 - Sayuri Hotel até Shopping Terra Nova em Foz do Iguaçu - PR com um carro elétrico com tanque cheio sem paradas',
    cars: [{ name: 'car1', base: CAR1 }],
    origin: { lat: -25.5163, lon: -54.5854 },
    destination: { lat: -25.5167, lon: -54.6167 },
    stops: [],
    full: true,
    hours: 2,
  },
  {
    id: 'l1',
    name: 'Viagem de teste L1 - Umuarama-PR → Parati-RJ → Niterói-RJ com um carro elétrico e outro flex ambos com tanque cheio',
    cars: [{ name: 'car1', base: CAR1 }, { name: 'car2', base: CAR2 }],
    origin: { lat: -23.65, lon: -53.32 },
    destination: { lat: -22.88, lon: -43.1 },
    stops: [{ lat: -23.22, lon: -44.71 }],
    full: true,
    hours: 12,
  },
];

async function call(base, path, init) {
  const response = await fetch(`${base}${path}`, {
    ...init,
    headers: { 'content-type': 'application/json', ...(init?.headers ?? {}) },
  });
  const text = await response.text();
  if (!response.ok) throw new Error(`${path}: ${response.status} ${text.slice(0, 200)}`);
  return text ? JSON.parse(text) : null;
}

async function waitFor(base) {
  for (let attempt = 0; attempt < 60; attempt += 1) {
    try { if ((await call(base, '/health')).status === 'ok') return; } catch {}
    await new Promise((resolve) => setTimeout(resolve, 2000));
  }
  throw new Error(`${base} did not become healthy`);
}

function haversine(a, b) {
  const R = 6371000;
  const dLat = ((b.lat - a.lat) * Math.PI) / 180;
  const dLon = ((b.lon - a.lon) * Math.PI) / 180;
  const h = Math.sin(dLat / 2) ** 2 + Math.cos((a.lat * Math.PI) / 180) * Math.cos((b.lat * Math.PI) / 180) * Math.sin(dLon / 2) ** 2;
  return 2 * R * Math.asin(Math.sqrt(h));
}

async function runCar(scenario, car) {
  await call(car.base, '/register', { method: 'POST', body: JSON.stringify({ full: scenario.full }) });
  const planned = await call(car.base, '/route', {
    method: 'POST',
    body: JSON.stringify({ origin: scenario.origin, stops: scenario.stops, destination: scenario.destination }),
  });
  await call(car.base, '/speed', { method: 'POST', body: JSON.stringify({ kmh: 100 }) });
  const logPath = `${OUT}/${scenario.id}-${car.name}.txt`;
  const lines = [`scenario=${scenario.id}`, `car=${car.name}`, `route_m=${planned.route.distance_m}`, `duration_s=${planned.route.duration_s}`, 't,lat,lon,planned_lat,planned_lon,speed_kmh,progress_m,deviation_m,event'];
  let state = await call(car.base, '/state');
  let maxDeviation = 0;
  let sumDeviation = 0;
  let samples = 0;
  let offRoute = 0;
  for (let hour = 0; hour < scenario.hours; hour += 1) {
    const advanced = await call(car.base, '/advance', { method: 'POST', body: JSON.stringify({ seconds: 3600 }) });
    state = await call(car.base, '/state');
    const plannedPoint = state.planned ?? advanced.planned;
    const gps = state.gps ?? advanced.gps;
    if (plannedPoint && gps) {
      const deviation = haversine(plannedPoint, gps);
      maxDeviation = Math.max(maxDeviation, deviation);
      sumDeviation += deviation;
      samples += 1;
      if (deviation > 50) offRoute += 1;
      lines.push(`${hour},${gps.lat.toFixed(6)},${gps.lon.toFixed(6)},${plannedPoint.lat.toFixed(6)},${plannedPoint.lon.toFixed(6)},${state.speedKmh.toFixed(1)},${state.progressM.toFixed(1)},${deviation.toFixed(1)},sample`);
    }
    if (hour === 0) lines.push(`0,,,,,,,charging=${JSON.stringify(planned.charging)}`);
    if (state.progressM >= (state.route_distance_m ?? planned.route.distance_m)) break;
  }
  await writeFile(logPath, `${lines.join('\n')}\n`);
  return {
    car: car.name,
    log: logPath,
    route_km: Number((planned.route.distance_m / 1000).toFixed(1)),
    progress_km: Number((state.progressM / 1000).toFixed(1)),
    max_deviation_m: Number(maxDeviation.toFixed(1)),
    avg_deviation_m: samples ? Number((sumDeviation / samples).toFixed(1)) : null,
    off_route_samples: offRoute,
    charging_stops: planned.charging?.stops?.length ?? null,
    fuel_stops: planned.fuel?.stops?.length ?? null,
    controls_seen: state.controlsSeen?.length ?? null,
    stopped_seconds: state.stoppedSeconds ?? null,
  };
}

const report = { startedAt: new Date().toISOString(), scenarios: [] };
try {
  await mkdir(OUT, { recursive: true });
  await Promise.all([waitFor(CAR1), waitFor(CAR2)]);
  for (const scenario of SCENARIOS) {
    if (VIDEO) await call(VIDEO, `/start?name=${scenario.id}`, { method: 'POST' });
    const cars = [];
    for (const car of scenario.cars) cars.push(await runCar(scenario, car));
    if (VIDEO) {
      const finished = await call(VIDEO, '/finish', { method: 'POST' });
      for (const entry of cars) entry.video = finished.files?.find((file) => file.includes(`-${entry.car}.webm`)) ?? null;
    }
    report.scenarios.push({ id: scenario.id, name: scenario.name, cars, ok: cars.every((car) => car.max_deviation_m < 100 && car.off_route_samples === 0) });
  }
  report.ok = report.scenarios.every((scenario) => scenario.ok);
  report.finishedAt = new Date().toISOString();
  await writeFile(`${OUT}/report.json`, `${JSON.stringify(report, null, 2)}\n`);
  console.log(JSON.stringify(report, null, 2));
  process.exit(report.ok ? 0 : 2);
} catch (error) {
  report.error = String(error);
  report.finishedAt = new Date().toISOString();
  await writeFile(`${OUT}/report.json`, `${JSON.stringify(report, null, 2)}\n`).catch(() => {});
  console.log(JSON.stringify(report, null, 2));
  process.exit(1);
}
