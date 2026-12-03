#!/usr/bin/env node
// End-to-end benchmark of the deployed PWA (alpha by default) using the real UI in Chrome.
// It measures page readiness, the route form interaction, and the JSON payloads the app receives.
import { chromium } from 'playwright-core';

const BASE = (process.env.BASE ?? 'https://alpha.app.pekwaab.com').replace(/\/$/, '');
const CHROME =
  process.env.CHROME_PATH ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';

const routes = [
  {
    id: 'beberibe-trindade',
    label: 'Praia das Fontes (Beberibe-CE) → Jardim California (Trindade-GO)',
    from: { lat: -4.183, lon: -38.128 },
    to: { lat: -16.648, lon: -49.489 },
  },
  {
    id: 'jundiai-santos',
    label: 'Jundiaí-SP → Santos-SP',
    from: { lat: -23.186, lon: -46.884 },
    to: { lat: -23.96, lon: -46.333 },
  },
];

const browser = await chromium.launch({ executablePath: CHROME, headless: true });
const results = [];
try {
  for (const route of routes) {
    process.stderr.write(`measuring ${route.id} in ${BASE}…\n`);
    const context = await browser.newContext({
      locale: 'en-US',
      permissions: ['geolocation'],
      geolocation: { latitude: route.from.lat, longitude: route.from.lon },
      viewport: { width: 1280, height: 900 },
    });
    await context.addInitScript(() => {
      const profile = {
        kind: 'combustion',
        battery_kwh_usable: null,
        reference_consumption_wh_per_km: null,
        fuel_l_per_100km: 7,
        tank_liters: 50,
        mass_kg: 1500,
        drag_area: 0.68,
        battery_soc_percent: null,
      };
      localStorage.setItem(
        'pekwaab.garage.v1',
        JSON.stringify({
          activeId: 'bench',
          vehicles: [{ id: 'bench', label: 'Bench vehicle', kind: 'combustion', profile }],
        }),
      );
    });
    const page = await context.newPage();
    const captured = { route: null, upcoming: null, hazards: null, traffic: null };
    page.on('response', async (response) => {
      const url = new URL(response.url());
      if (!url.pathname.startsWith('/v1/')) {
        return;
      }
      const body = await response.body().catch(() => null);
      if (body === null) {
        return;
      }
      if (url.pathname === '/v1/route') captured.route = { bytes: body.length };
      if (url.pathname === '/v1/route/upcoming') {
        try {
          captured.upcoming = { bytes: body.length, json: JSON.parse(body.toString('utf8')) };
        } catch {
          captured.upcoming = { bytes: body.length };
        }
      }
      if (url.pathname === '/v1/hazards') captured.hazards = { bytes: body.length };
      if (url.pathname === '/v1/traffic') captured.traffic = { bytes: body.length };
    });
    await page.goto(BASE, { waitUntil: 'networkidle', timeout: 120_000 });
    await page.waitForSelector('#route-origin-lat', { timeout: 60_000 });
    await page.fill('#route-origin-lat', String(route.from.lat));
    await page.fill('#route-origin-lon', String(route.from.lon));
    const details = page.locator('details summary').first();
    if (await details.count()) await details.click();
    await page.fill('#route-destination-lat', String(route.to.lat));
    await page.fill('#route-destination-lon', String(route.to.lon));
    const started = Date.now();
    await page.getByRole('button', { name: /plan route/i }).click();
    await page.getByText(/planned route/i).waitFor({ timeout: 180_000 });
    if (captured.upcoming === null) {
      await page.waitForTimeout(1500);
    }
    const uiMs = Date.now() - started;
    const domMs = await page.evaluate(() => {
      const navigation = performance.getEntriesByType('navigation')[0];
      return navigation ? Math.round(navigation.domContentLoadedEventEnd) : null;
    });
    const places = captured.upcoming?.json?.places?.length ?? 0;
    results.push({
      id: route.id,
      label: route.label,
      domMs,
      uiMs,
      routeBytes: captured.route?.bytes ?? 0,
      upcomingBytes: captured.upcoming?.bytes ?? 0,
      places,
      hazardsBytes: captured.hazards?.bytes ?? 0,
      trafficBytes: captured.traffic?.bytes ?? 0,
    });
    await context.close();
  }
} finally {
  await browser.close();
}

if (process.argv.includes('--json')) {
  console.log(JSON.stringify(results, null, 2));
} else {
  console.log(`BASE: ${BASE} (Chrome, real UI)\n`);
  console.log('| Rota | Página | Interação até rota | /v1/route | /v1/route/upcoming | POIs | Perigos | Trânsito |');
  console.log('| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |');
  for (const r of results) {
    console.log(
      `| ${r.label} | ${r.domMs ?? '—'} ms | ${r.uiMs} ms | ${r.routeBytes} B | ${r.upcomingBytes} B | ${r.places} | ${r.hazardsBytes} B | ${r.trafficBytes} B |`,
    );
  }
}
