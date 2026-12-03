// Simple HTTP controller used by the acceptance orchestrator to drive one simulated car.
import http from 'node:http';

const port = Number(process.env.PORT ?? 7001);
const gateway = (process.env.GATEWAY_URL ?? 'http://localhost:8080').replace(/\/$/, '');
const car = process.env.CAR ?? 'car';
const model = process.env.MODEL ?? 'MG4 Urban Luxury';
const vehicle = process.env.VEHICLE === 'kwid'
  ? { kind: 'combustion', battery_kwh_usable: null, reference_consumption_wh_per_km: null, fuel_l_per_100km: 7.1, tank_liters: 38, mass_kg: 1000, drag_area: 0.68, battery_soc_percent: null, energy_sources: ['gasoline', 'ethanol'], tank_percent: 90 }
  : { kind: 'electric', battery_kwh_usable: 54, reference_consumption_wh_per_km: 160, fuel_l_per_100km: null, tank_liters: null, mass_kg: 1900, drag_area: 0.62, battery_soc_percent: 80, energy_sources: ['electric'], tank_percent: null, connector: 'ccs2', max_charge_power_kw: 120 };

const state = {
  car, model, vehicle, speedKmh: 0, targetSpeedKmh: 0, progressM: 0,
  route: null, charging: null, fuel: null, signals: null, hazards: [], events: [],
  controls: [], nextControl: 0, controlsSeen: [], stoppedSeconds: 0, waitSeconds: 0, capUntil: 0, capKmh: null,
};

async function json(path, init = {}) {
  const response = await fetch(`${gateway}${path}`, {
    ...init,
    headers: { 'content-type': 'application/json', ...(init.headers ?? {}) },
  });
  const text = await response.text();
  if (!response.ok) throw new Error(`${path}: ${response.status} ${text.slice(0, 200)}`);
  return text ? JSON.parse(text) : null;
}

async function register(body = {}) {
  const profile = body.full ? { ...vehicle, battery_soc_percent: vehicle.battery_soc_percent == null ? null : 100, tank_percent: vehicle.tank_percent == null ? null : 100 } : vehicle;
  state.vehicle = profile;
  await json('/v1/vehicle', { method: 'PUT', body: JSON.stringify(profile) });
}

function pointAlong(distance) {
  const route = state.route;
  if (!route) return null;
  let remaining = Math.max(0, Math.min(distance, route.distance_m));
  for (let i = 0; i + 1 < route.geometry.length; i += 1) {
    const a = route.geometry[i], b = route.geometry[i + 1];
    const segment = haversine(a, b);
    if (segment <= 0) continue;
    if (remaining <= segment) {
      const t = remaining / segment;
      return { lat: a.lat + (b.lat - a.lat) * t, lon: a.lon + (b.lon - a.lon) * t };
    }
    remaining -= segment;
  }
  const last = route.geometry.at(-1);
  return last ? { lat: last.lat, lon: last.lon } : null;
}

function haversine(a, b) {
  const R = 6371000, dLat = (b.lat - a.lat) * Math.PI / 180, dLon = (b.lon - a.lon) * Math.PI / 180;
  const h = Math.sin(dLat / 2) ** 2 + Math.cos(a.lat * Math.PI / 180) * Math.cos(b.lat * Math.PI / 180) * Math.sin(dLon / 2) ** 2;
  return 2 * R * Math.asin(Math.sqrt(h));
}

async function route(body) {
  const waypoints = [body.origin, ...(body.stops ?? []), body.destination].map((p, index) => ({ ...p, timestamp_ms: Date.now() + index * 1000 }));
  const planned = await json('/v1/route', { method: 'POST', body: JSON.stringify({ waypoints }) });
  state.route = planned;
  state.controls = [];
  const types = ['bump', 'signal', 'radar'];
  for (let at = 40000, index = 0; at < planned.distance_m; at += 45000, index += 1) {
    state.controls.push({ at, type: types[index % types.length] });
  }
  state.nextControl = 0;
  state.controlsSeen = [];
  state.stoppedSeconds = 0;
  state.waitSeconds = 0;
  state.capUntil = 0;
  state.capKmh = null;
  state.progressM = 0;
  state.speedKmh = 0;
  state.targetSpeedKmh = 0;
  try { state.charging = await json('/v1/charging/plan', { method: 'POST', body: JSON.stringify({ points: planned.geometry, start_soc_percent: vehicle.battery_soc_percent ?? 80 }) }); } catch (error) { state.charging = { error: String(error) }; }
  try { state.fuel = await json('/v1/fuel/plan', { method: 'POST', body: JSON.stringify({ points: planned.geometry, reserve_percent: 10 }) }); } catch (error) { state.fuel = { error: String(error) }; }
  try { state.signals = await json('/v1/route/signals', { method: 'POST', body: JSON.stringify({ waypoints }) }); } catch { state.signals = null; }
  return { route: { distance_m: planned.distance_m, duration_s: planned.duration_s, stops: (body.stops ?? []).length }, charging: state.charging, fuel: state.fuel };
}

function sample() {
  const planned = pointAlong(state.progressM);
  if (!planned) return { planned: null, gps: null };
  const wobble = 0.00004;
  const gps = {
    lat: planned.lat + Math.sin(state.progressM / 700) * wobble,
    lon: planned.lon + Math.cos(state.progressM / 900) * wobble,
  };
  return { planned, gps };
}

function advance(seconds) {
  if (!state.route) return { error: 'no route' };
  const accel = 3; // m/s²
  const brake = 5;
  let remaining = seconds;
  let elapsed = 0;
  while (remaining > 0) {
    const dt = Math.min(1, remaining);
    if (state.waitSeconds > 0) {
      state.waitSeconds -= dt;
      state.stoppedSeconds += dt;
      state.speedKmh = 0;
      remaining -= dt;
      elapsed += dt;
      continue;
    }
    const control = state.controls[state.nextControl];
    const distanceAhead = control ? control.at - state.progressM : Infinity;
    if (control && distanceAhead <= 250) {
      state.controlsSeen.push({ type: control.type, at: control.at });
      state.nextControl += 1;
      if (control.type === 'signal') {
        state.waitSeconds = 20;
        state.capKmh = 0;
      } else {
        state.capKmh = control.type === 'bump' ? 30 : 80;
        state.capUntil = elapsed + 12;
      }
      state.speedKmh = 0;
      continue;
    }
    if (state.capUntil && elapsed >= state.capUntil) {
      state.capKmh = null;
      state.capUntil = 0;
    }
    const effectiveTarget = Math.min(state.targetSpeedKmh, state.capKmh ?? state.targetSpeedKmh) / 3.6;
    const current = state.speedKmh / 3.6;
    const next = current < effectiveTarget
      ? Math.min(effectiveTarget, current + accel * dt)
      : Math.max(effectiveTarget, current - brake * dt);
    state.speedKmh = next * 3.6;
    state.progressM = Math.min(state.route.distance_m, state.progressM + next * dt);
    remaining -= dt;
    elapsed += dt;
    if (state.progressM >= state.route.distance_m) {
      state.speedKmh = 0;
      break;
    }
  }
  const point = pointAlong(state.progressM);
  state.lastPoint = { ...point, speed_kmh: state.speedKmh, timestamp_ms: Date.now() };
  const samplePoint = sample();
  return { progress_m: state.progressM, speed_kmh: state.speedKmh, point: state.lastPoint, planned: samplePoint.planned, gps: samplePoint.gps, route_distance_m: state.route?.distance_m ?? 0, route_duration_s: state.route?.duration_s ?? 0, controls_seen: state.controlsSeen.length, stopped_seconds: state.stoppedSeconds };
}

const server = http.createServer(async (req, res) => {
  const url = new URL(req.url, 'http://localhost');
  const send = (status, body) => { res.writeHead(status, { 'content-type': 'application/json' }); res.end(JSON.stringify(body)); };
  try {
    if (req.method === 'GET' && url.pathname === '/health') return send(200, { status: 'ok', car });
    if (req.method === 'GET' && url.pathname === '/state') { const samplePoint = sample(); return send(200, { ...state, point: state.lastPoint ?? null, ...samplePoint, route_distance_m: state.route?.distance_m ?? 0, route_duration_s: state.route?.duration_s ?? 0 }); }
    if (req.method === 'POST' && url.pathname === '/register') { const chunks = []; for await (const chunk of req) chunks.push(chunk); const body = chunks.length ? JSON.parse(Buffer.concat(chunks).toString()) : {}; await register(body); return send(200, { ...state.vehicle }); }
    if (req.method === 'POST' && url.pathname === '/route') {
      const chunks = []; for await (const chunk of req) chunks.push(chunk);
      return send(200, await route(JSON.parse(Buffer.concat(chunks).toString())));
    }
    if (req.method === 'POST' && url.pathname === '/speed') {
      const chunks = []; for await (const chunk of req) chunks.push(chunk);
      state.targetSpeedKmh = Number(JSON.parse(Buffer.concat(chunks).toString()).kmh ?? 0);
      return send(200, { target_speed_kmh: state.targetSpeedKmh });
    }
    if (req.method === 'POST' && url.pathname === '/advance') {
      const chunks = []; for await (const chunk of req) chunks.push(chunk);
      return send(200, advance(Number(JSON.parse(Buffer.concat(chunks).toString()).seconds ?? 0)));
    }
    if (req.method === 'POST' && url.pathname === '/hazard') {
      const chunks = []; for await (const chunk of req) chunks.push(chunk);
      const body = JSON.parse(Buffer.concat(chunks).toString());
      const created = await json('/v1/hazards', { method: 'POST', body: JSON.stringify(body) });
      return send(200, created);
    }
    if (req.method === 'GET' && url.pathname === '/geocode') {
      const query = url.searchParams.get('q') ?? '';
      const response = await fetch(`https://nominatim.openstreetmap.org/search?format=jsonv2&limit=1&q=${encodeURIComponent(query)}`, { headers: { 'User-Agent': 'pekwaab-acceptance/0.0.1' } });
      const items = response.ok ? await response.json() : [];
      if (!items.length) return send(404, { error: 'not found' });
      return send(200, { name: items[0].display_name, lat: Number(items[0].lat), lon: Number(items[0].lon) });
    }
    if (req.method === 'GET' && url.pathname === '/hazards') {
      return send(200, await json(`/v1/hazards?bbox=${url.searchParams.get('bbox')}`));
    }
    send(404, { error: 'not found' });
  } catch (error) { send(500, { error: String(error) }); }
});
server.listen(port, () => console.log(`controller ${car} on ${port}, gateway ${gateway}`));
