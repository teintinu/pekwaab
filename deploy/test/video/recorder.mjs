import { chromium } from 'playwright';
import { createServer } from 'node:http';
import { mkdir, rename } from 'node:fs/promises';

const OUT = process.env.VIDEO_DIR ?? '/out';
const PORT = Number(process.env.PORT ?? 7800);
const CARS = [
  { name: 'car-mg4', url: process.env.CAR1_WEB ?? 'http://car1-web', label: 'MG4 Urban Luxury', color: '#0f766e', kind: 'electric' },
  { name: 'car-kwid', url: process.env.CAR2_WEB ?? 'http://car2-web', label: 'Renault Kwid 1.0 Flex 2026', color: '#b45309', kind: 'combustion' },
];

let browser = null;
let recordings = [];
let prefix = '';
let selected = null;
let pages = [];

async function start() {
  if (browser !== null) return;
  await mkdir(OUT, { recursive: true });
  browser = await chromium.launch({ args: ['--no-sandbox'] });
  recordings = [];
  pages = [];
  for (const car of CARS.filter((item) => selected === null || selected.includes(item.name))) {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      recordVideo: { dir: OUT, size: { width: 1280, height: 800 } },
    });
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', (error) => errors.push(`pageerror: ${String(error).slice(0, 200)}`));
    page.on('console', (message) => { if (message.type() === 'error') errors.push(`console: ${message.text().slice(0, 200)}`); });
    const profile = car.kind === 'electric'
      ? { kind: 'electric', battery_kwh_usable: 54, reference_consumption_wh_per_km: 160, fuel_l_per_100km: null, tank_liters: null, mass_kg: 1900, drag_area: 0.62, battery_soc_percent: 80, energy_sources: ['electric'], tank_percent: null, connector: 'ccs2', connectors: ['ccs2', 'type2'], max_charge_power_kw: 120 }
      : { kind: 'combustion', battery_kwh_usable: null, reference_consumption_wh_per_km: null, fuel_l_per_100km: 7.3, tank_liters: 38, mass_kg: 1100, drag_area: 0.7, battery_soc_percent: null, tank_percent: 90, energy_sources: ['gasoline', 'ethanol'], tank_percent: 90, connector: null, connectors: [], max_charge_power_kw: null };
    await page.addInitScript(({ car, profile }) => {
      localStorage.setItem('pekwaab.lang', 'pt');
      localStorage.setItem('pekwaab.garage.v1', JSON.stringify({
        activeId: car.name,
        vehicles: [{ id: car.name, label: car.label, kind: car.kind, color: car.color, profile }],
      }));
    }, { car, profile });
    await page.goto(car.url, { waitUntil: 'domcontentloaded', timeout: 60000 }).catch(() => {});
    await page.waitForTimeout(5000);
    recordings.push({ car, context, page, video: page.video() });
    pages.push({ car: car.name, url: page.url(), title: await page.title().catch(() => ''), text: (await page.locator('body').innerText().catch(() => '')).slice(0, 120), errors });
  }
}

async function finish() {
  if (browser === null) return [];
  const files = [];
  for (const item of recordings) {
    const video = item.video;
    await item.context.close();
    const source = await video.path();
    const dir = prefix ? `${OUT}/${prefix}` : OUT;
    await mkdir(dir, { recursive: true });
    const target = `${dir}/${item.car.name}.webm`;
    await rename(source, target).catch(() => {});
    files.push(target);
  }
  await browser.close();
  browser = null;
  recordings = [];
  return files;
}

createServer(async (request, response) => {
  try {
    if (request.method === 'POST' && request.url.startsWith('/start')) {
      const params = new URL(request.url, 'http://localhost').searchParams;
      prefix = params.get('name') ?? '';
      selected = params.get('cars') ? params.get('cars').split(',') : null;
      await start();
      response.writeHead(200, { 'content-type': 'application/json' });
      response.end(JSON.stringify({ started: true, pages }));
      return;
    }
    if (request.method === 'POST' && request.url === '/finish') {
      const files = await finish();
      response.writeHead(200, { 'content-type': 'application/json' });
      response.end(JSON.stringify({ files }));
      return;
    }
    response.writeHead(404).end();
  } catch (error) {
    response.writeHead(500, { 'content-type': 'application/json' });
    response.end(JSON.stringify({ error: String(error) }));
  }
}).listen(PORT, '0.0.0.0', () => console.log(`video recorder on ${PORT}`));
