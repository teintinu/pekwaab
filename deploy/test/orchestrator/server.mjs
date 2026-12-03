import { mkdir, readdir, rename, rm, writeFile } from 'node:fs/promises';

const CAR1 = (process.env.CAR1 ?? 'http://localhost:7001').replace(/\/$/, '');
const CAR2 = (process.env.CAR2 ?? 'http://localhost:7002').replace(/\/$/, '');
const VIDEO = (process.env.VIDEO_URL ?? '').replace(/\/$/, '');
const OUT = process.env.ARTIFACT_DIR ?? '/out';

const SCENARIOS = [
  {
    id: 'S1',
    name: 'Viagem de teste S1 - Praia das Fontes até Morro Branco em Beberibe-CE - um carro elétrico com tanque cheio sem paradas',
    cars: [{ name: 'car-mg4', base: CAR1 }],
    origin: { lat: -4.1833, lon: -38.1167 },
    destination: { lat: -4.1667, lon: -38.1 },
    stops: [],
    full: true,
    hours: 2,
  },
];

async function archivePreviousRun() {
  await mkdir(OUT, { recursive: true });
  await rm(`${OUT}/last-run`, { recursive: true, force: true });
  const entries = await readdir(OUT);
  const results = entries.filter((entry) => entry !== 'last-run' && (entry === 'report.json' || /^[SML]\d+$/.test(entry)));
  if (results.length === 0) return;
  await mkdir(`${OUT}/last-run`, { recursive: true });
  for (const entry of results) {
    await rename(`${OUT}/${entry}`, `${OUT}/last-run/${entry}`).catch(() => {});
  }
}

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
  const dir = `${OUT}/${scenario.id}`;
  await mkdir(dir, { recursive: true });
  const logPath = `${dir}/${car.name}.log`;
  const lines = [`scenario=${scenario.id}`, `car=${car.name}`, `route_m=${planned.route.distance_m}`, `duration_s=${planned.route.duration_s}`, 't,lat,lon,planned_lat,planned_lon,speed_kmh,progress_m,deviation_m,event'];
  let state = await call(car.base, '/state');
  let maxDeviation = 0;
  let sumDeviation = 0;
  let samples = 0;
  let offRoute = 0;
  let speedSum = 0;
  let speedSamples = 0;
  const stepSeconds = scenario.id === 'S1' ? 10 : 600;
  const maxSteps = Math.ceil((scenario.hours * 3600) / stepSeconds);
  for (let step = 0; step < maxSteps; step += 1) {
    const advanced = await call(car.base, '/advance', { method: 'POST', body: JSON.stringify({ seconds: stepSeconds }) });
    if (scenario.id === 'S1') await new Promise((resolve) => setTimeout(resolve, 400));
    state = await call(car.base, '/state');
    const plannedPoint = state.planned ?? advanced.planned;
    const gps = state.gps ?? advanced.gps;
    if (plannedPoint && gps) {
      const deviation = haversine(plannedPoint, gps);
      maxDeviation = Math.max(maxDeviation, deviation);
      sumDeviation += deviation;
      samples += 1;
      if (deviation > 50) offRoute += 1;
      speedSum += state.speedKmh;
      speedSamples += 1;
      lines.push(`${step * stepSeconds},${gps.lat.toFixed(6)},${gps.lon.toFixed(6)},${plannedPoint.lat.toFixed(6)},${plannedPoint.lon.toFixed(6)},${state.speedKmh.toFixed(1)},${state.progressM.toFixed(1)},${deviation.toFixed(1)},sample`);
    }
    if (step === 0) lines.push(`0,,,,,,,charging=${JSON.stringify(planned.charging)}`);
    if (state.progressM >= (state.route_distance_m ?? planned.route.distance_m)) break;
  }
  await writeFile(logPath, `${lines.join('\n')}\n`);
  await writeFile(`${dir}/${car.name}.txt`, `${lines.join('\n')}\n`);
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
    avg_speed_kmh: speedSamples ? Number((speedSum / speedSamples).toFixed(1)) : null,
    planned_duration_s: planned.route.duration_s,
    simulated_duration_s: (state.progressM >= (state.route_distance_m ?? planned.route.distance_m)) ? Math.ceil((state.progressM / 1000) / Math.max(1, speedSum / Math.max(1, speedSamples)) * 3600) : null,
    controls_seen: state.controlsSeen?.length ?? null,
    stopped_seconds: state.stoppedSeconds ?? null,
  };
}

const report = { startedAt: new Date().toISOString(), scenarios: [] };
try {
  await archivePreviousRun();
  await waitFor(CAR1);
  for (const scenario of SCENARIOS) {
    let videoStarted = false;
    if (VIDEO) {
      for (let attempt = 0; attempt < 30; attempt += 1) {
        try { const response = await fetch('http://car-mg4-web'); if (response.ok) break; } catch {}
        await new Promise((resolve) => setTimeout(resolve, 1000));
      }
      await new Promise((resolve) => setTimeout(resolve, 3000));
      for (let attempt = 0; attempt < 20 && !videoStarted; attempt += 1) {
        try { const started = await call(VIDEO, `/start?name=${scenario.id}&cars=${scenario.cars.map((car) => car.name).join(',')}`, { method: 'POST' }); report.videoPages = started.pages; videoStarted = true; } catch { await new Promise((resolve) => setTimeout(resolve, 1000)); }
      }
      if (!videoStarted) report.videoError = 'video recorder did not start';
    }
    const cars = [];
    for (const car of scenario.cars) cars.push(await runCar(scenario, car));
    if (VIDEO && videoStarted) {
      const finished = await call(VIDEO, '/finish', { method: 'POST' });
      for (const entry of cars) entry.video = finished.files?.find((file) => file.includes(`/${entry.car}.webm`)) ?? null;
    }
    const entry = { id: scenario.id, name: scenario.name, cars, ok: cars.every((car) => car.max_deviation_m < 100 && car.off_route_samples === 0) };
    report.scenarios.push(entry);
    await writeFile(`${OUT}/${scenario.id}/report.json`, `${JSON.stringify({ scenarios: [entry] }, null, 2)}\n`);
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
