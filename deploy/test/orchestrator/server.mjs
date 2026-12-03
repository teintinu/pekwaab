const CAR1 = (process.env.CAR1 ?? 'http://localhost:7001').replace(/\/$/, '');
const CAR2 = (process.env.CAR2 ?? 'http://localhost:7002').replace(/\/$/, '');
const VIDEO = (process.env.VIDEO_URL ?? '').replace(/\/$/, '');
const FALLBACK = {
  Umuarama: { lat: -23.65, lon: -53.32 },
  Parati: { lat: -23.22, lon: -44.71 },
  Resende: { lat: -22.47, lon: -44.45 },
  Niteroi: { lat: -22.88, lon: -43.10 },
};
async function city(base, name) {
  try { const place = await call(base, `/geocode?q=${encodeURIComponent(name)}`); return place.lat && place.lon ? { lat: place.lat, lon: place.lon } : FALLBACK[name]; } catch { return FALLBACK[name]; }
}
async function call(base, path, init) {
  const response = await fetch(`${base}${path}`, { ...init, headers: { 'content-type': 'application/json', ...(init?.headers ?? {}) } });
  const text = await response.text();
  if (!response.ok) throw new Error(`${path}: ${response.status} ${text.slice(0, 300)}`);
  return text ? JSON.parse(text) : null;
}
async function retry(fn, attempts = 60, delay = 2000) {
  let last;
  for (let attempt = 0; attempt < attempts; attempt += 1) {
    try { return await fn(); } catch (error) { last = error; }
    await new Promise((resolve) => setTimeout(resolve, delay));
  }
  throw last;
}
async function waitFor(base) {
  for (let attempt = 0; attempt < 60; attempt += 1) {
    try { if ((await call(base, '/health')).status === 'ok') return; } catch {}
    await new Promise((resolve) => setTimeout(resolve, 2000));
  }
  throw new Error(`${base} did not become healthy`);
}
const report = { startedAt: new Date().toISOString(), steps: [] };
try {
  await Promise.all([waitFor(CAR1), waitFor(CAR2)]);
  if (VIDEO) await call(VIDEO, '/start', { method: 'POST' }).catch((error) => { report.videoError = String(error); });
  report.steps.push('both controllers healthy');
  await Promise.all([
    retry(() => call(CAR1, '/register', { method: 'POST', body: '{}' })),
    retry(() => call(CAR2, '/register', { method: 'POST', body: '{}' })),
  ]);
  report.steps.push('vehicles registered');
  const Umuarama = await city(CAR1, 'Umuarama, Paraná');
  const Parati = await city(CAR1, 'Parati, Rio de Janeiro');
  const Resende = await city(CAR1, 'Resende, Rio de Janeiro');
  const Niteroi = await city(CAR1, 'Niterói, Rio de Janeiro');
  report.citySearch = [Umuarama, Parati, Resende, Niteroi].every((p) => p && Number.isFinite(p.lat));
  const planned2 = await retry(() => call(CAR2, '/route', { method: 'POST', body: JSON.stringify({ origin: Umuarama, stops: [Parati, Resende], destination: Niteroi }) }));
  report.fuelStops = planned2.fuel?.stops?.length ?? 0;
  const planned = await retry(() => call(CAR1, '/route', { method: 'POST', body: JSON.stringify({ origin: Umuarama, stops: [Parati, Resende], destination: Niteroi }) }), 120, 2000);
  report.steps.push(`route ${Math.round(planned.route.distance_m / 1000)} km`);
  report.charging = planned.charging;
  report.stops = planned.route.stops ?? 0;
  await call(CAR1, '/speed', { method: 'POST', body: JSON.stringify({ kmh: 100 }) });
  await call(CAR1, '/advance', { method: 'POST', body: JSON.stringify({ seconds: 5 }) });
  const accelerating = await call(CAR1, '/state');
  report.acceleration = accelerating.speedKmh > 0 && accelerating.speedKmh < 100;
  for (let hour = 0; hour < 12; hour += 1) await call(CAR1, '/advance', { method: 'POST', body: JSON.stringify({ seconds: 3600 }) });
  const state1 = await call(CAR1, '/state');
  report.simulated = { progress_km: Math.round(state1.progressM / 1000), speed_kmh: Math.round(state1.speedKmh) };
  report.controlsSeen = state1.controlsSeen.length;
  report.stoppedSeconds = state1.stoppedSeconds;
  report.steps.push('simulator advanced 12 h');
  const hazard = await call(CAR1, '/hazard', { method: 'POST', body: JSON.stringify({ kind: 'pothole', lat: Parati.lat + 0.001, lon: Parati.lon + 0.001 }) });
  const bbox = `${Parati.lon - 0.05},${Parati.lat - 0.05},${Parati.lon + 0.05},${Parati.lat + 0.05}`;
  await new Promise((resolve) => setTimeout(resolve, 1500));
  const received = await call(CAR2, `/hazards?bbox=${encodeURIComponent(bbox)}`);
  report.hazard = { sent: hazard?.id ?? null, received: received.some((item) => item.id === hazard?.id) };
  report.steps.push('hazard sent and read from the other car');
  report.chargingStops = planned.charging?.stops?.length ?? 0;
  report.compatible = (planned.charging?.stops ?? []).every(
    (stop) => stop.station.connectors.includes('ccs2') && stop.station.power_kw <= 120,
  );
  report.feasible = planned.charging?.feasible === true;
  report.ok = report.chargingStops > 0 && report.compatible && report.feasible && report.fuelStops > 0 && report.stops === 2 && report.acceleration && report.controlsSeen > 0 && report.stoppedSeconds > 0 && report.hazard.received;
  if (VIDEO) {
    try { report.videos = (await call(VIDEO, '/finish', { method: 'POST' })).files; } catch (error) { report.videoError = String(error); }
  }
  report.finishedAt = new Date().toISOString();
  console.log(JSON.stringify(report, null, 2));
  process.exit(report.ok ? 0 : 2);
} catch (error) {
  if (VIDEO) { try { report.videos = (await call(VIDEO, '/finish', { method: 'POST' })).files; } catch {} }
  report.error = String(error);
  console.log(JSON.stringify(report, null, 2));
  process.exit(1);
}
