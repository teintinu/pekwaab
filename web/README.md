# Pekwaab web client

Browser client for Pekwaab: live driving tracking with browser GPS, API-backed energy
estimates, vehicle profiles, community road hazards, and an offline-capable PWA.

Built with Vite, React 19, TypeScript (strict), Tailwind CSS v4, Leaflet and lucide-react.
Map data © OpenStreetMap contributors.

## Requirements

- Node.js 22+ and pnpm 10+ (`corepack enable`)
- The Pekwaab API running at `http://127.0.0.1:8080` (or `VITE_API_URL`)
- A browser with the Geolocation API; location access requires HTTPS or `localhost`

## Commands

```bash
pnpm install
pnpm dev        # http://localhost:5173
pnpm lint       # ESLint plus the locale parity check
pnpm check:i18n # locale keys, placeholders and English fallbacks
pnpm build      # tsc --noEmit + vite build (emits the PWA service worker)
pnpm preview    # serves the production build at http://localhost:4173
```

The API URL defaults to `http://127.0.0.1:8080`. To override it, create `.env.local`:

```bash
VITE_API_URL=http://127.0.0.1:8080
```

`.env.example` contains the same value.

## Internationalization

The UI ships in English, Português, Español, Français, Deutsch, Nederlands, Русский and 中文.
There is no external i18n dependency: `src/i18n/` is a small typed layer over plain objects.

- `src/i18n/en.ts` is the source of truth and defines every key. All other locale files export a
  default object with the exact same keys, checked with `satisfies LocaleMessages`.
- `useI18n()` exposes `t(key, params?)`, `tn(base, count, params?)`, `language`, `setLanguage` and
  `format`. `t` interpolates `{name}` placeholders and formats numeric parameters with `Intl`;
  `tn` picks the CLDR plural category (`one`/`few`/`many`/`other`) and formats the count.
- Language resolution is `?lang=xx` → the stored choice (`pekwaab.lang`) → browser languages →
  English. Selecting a language persists it, updates `document.documentElement.lang`, the meta
  description and the Web App Manifest link. `?lang=pt-BR`, `?lang=zh-Hans-CN` and similar BCP 47
  tags resolve to their base language.
- Numbers, distances, speeds, fuel, minutes, percentages and dates/times are formatted with `Intl`
  through `src/format.ts`. Units Intl does not support (`Wh`, `kWh`, `Wh/km`, `L/100 km`, `m²`)
  live in the `unit.*` keys.

### Adding or changing a string

1. Add or edit the key in `src/i18n/en.ts`. Keep the English key order and use `{name}`
   placeholders. Plural strings belong to a `PLURAL_BASES` entry and need all four categories.
2. Copy the same key into every other locale file (`pt.ts`, `es.ts`, `fr.ts`, `de.ts`, `nl.ts`,
   `ru.ts`, `zh.ts`) and translate the value. Do not leave English text as a fallback; the check
   below fails on identical values except proper nouns, shared cognates and technical unit symbols.
3. Run `pnpm check:i18n` (also part of `pnpm lint`). It fails on a missing or extra key, a changed
   or missing placeholder, a plural base without all categories, an empty value, or an untranslated
   English value.
4. Use `t(...)`/`tn(...)` in components and `format.*` for numbers and dates; never hardcode
   user-visible text in JSX, `aria-label`, `title`, `placeholder` or toast/error strings.

Server-returned error messages are shown as returned; client-generated errors use translated keys
(`UiError` for modules, `errorMessage(error, t)` at the UI edge).

The build emits `manifest.<lang>.webmanifest` copies of the PWA manifest and the client points the
manifest link at the selected language.

### PWA

The production build (`pnpm build && pnpm preview`) generates `manifest.webmanifest` and
`sw.js`. The service worker precaches the app shell and caches:

- OpenStreetMap tiles with a cache-first policy (3,000 entries, 30 days)
- Successful API `GET /v1/*` responses with a network-first policy (100 entries, 24 hours)

The service worker is disabled in `pnpm dev`; use `pnpm preview` to test installability and
offline startup. The manifest uses the generated maskable PNG icons in `public/` and an SVG
icon; Chrome/Edge can install the app when served from HTTPS or localhost.

### API endpoint expectations

- Hazard reports are sent as `POST /v1/hazards` with `{ "kind", "lat", "lon" }`.
- Every report carries an `Idempotency-Key` header, including queued offline reports.
  The API's CORS configuration must allow the `Idempotency-Key` request header.
- If the API response body is empty (for example `204`), it is treated as a successful write.
- Route planning sends two waypoints to `POST /v1/route`. The returned geometry is thinned
  to at most 120 points, one second apart, for `POST /v1/trips/estimate` and
  `POST /v1/charging/plan`; the client never computes energy or charging rules itself.

## Map tiles

`VITE_TILE_URL` overrides the raster tile template (default `https://tile.openstreetmap.org/{z}/{x}/{y}.png`).
The service worker caches any `/{z}/{x}/{y}.png` image request, so a self-hosted tile server works offline
the same way. For production, use your own tiles or a PMTiles package: the public OSM tile service
forbids bulk downloads.

## Offline behaviour

- **Hazard reports**: while offline, or when a POST fails with a network/5xx/429 error, the
  report is stored in IndexedDB with an `idempotencyKey`, `createdAt`, `kind`, `lat`, `lon`,
  `attempts` and `lastAttemptAt`. Reports are replayed oldest-first when the browser comes
  back online, using the original idempotency key. Failures keep their entry and use
  exponential backoff (5 s → 10 s → … capped at 5 min); after 5 attempts automatic retries
  stop. The offline panel shows the pending badge and a manual **Sync now** action. Pending
  reports survive reloads.
- **Hazards**: GET responses are cached in `localStorage` per viewport with a timestamp.
  When offline (or when the API is unreachable) the app shows the cached area and labels it
  **Cached** with the time it was stored. Tracking start refreshes the current area, and the
  travelled route is preloaded with a 3 km corridor as points accumulate.
- **Vehicle profile**: every successful load/save is mirrored to `localStorage`. If the API
  is unreachable, the form loads the device copy and edits are stored locally with a clear
  warning; save again while online to upload them.
- **Energy estimates**: estimates always come from the API. When the API is unreachable the
  last estimate is shown with an **Offline** badge and its timestamp; when there is no
  estimate the app says a connection is required. There is deliberately no TypeScript
  energy formula. `TODO(wasm)` in `src/hooks/useTripEstimate.ts` tracks switching offline
  estimation to `crates/domain-wasm` (`estimate_energy`).
- **Route planning**: the sidebar route panel draws the planned route in indigo and fits the
  map bounds. It caches the route, its energy estimate and charging plan in `localStorage`
  with a timestamp. When offline or when the API fails it shows that plan with a **Cached**
  badge; cleared routes also clear the saved plan. Energy and charging are never computed in
  TypeScript.
- **Clear cache**: the offline/sync panel in the sidebar clears cached hazards, the planned
  route, the cached vehicle profile and Cache Storage (`caches`), leaving unsent hazard
  reports untouched.

## Notes and current limitations

- Map tiles require a network connection unless they were previously cached; the service
  worker serves cached tiles when offline.
- Altitude can be missing on some devices; the tracker says so and sends `altitude_m: 0` to
  the estimate endpoint.
- Offline coverage and sync rules are currently orchestrated in the client because the WASM
  domain package is not integrated yet. `TODO(wasm)` markers point at
  `plan_offline_coverage`, `estimate_energy` and `sync_offline_hazards` once
  `crates/domain-wasm` is available.
- Charging planning uses `POST /v1/charging/plan` through the gateway. The raw station list
  (`/v1/charging/stations`) and OBD-II status (`/v1/obd2/status`) are not used directly in
  v0.0.1 of the web client.

## Layout

```
src/
├─ api.ts                 typed API client (vehicle, trip estimate, route, charging, hazards)
├─ App.tsx                layout, map overlays, offline queue wiring
├─ format.ts              Intl number, unit and date formatters per language
├─ geo.ts                 haversine distance and viewport bbox helpers
├─ hazards.ts             hazard kinds, translation keys, colours, lucide icons
├─ i18n/                  typed catalogs, provider, language resolution, language selector copy
├─ routePlan.ts           route thinning and average-speed helpers
├─ components/            tracker, route planner, vehicle form, map, report and offline panels
├─ hooks/                 geolocation, trip estimate, hazards, online status, queue
└─ offline/               IndexedDB queue, hazard/vehicle/route caches, PWA preload
scripts/
└─ check-locales.mjs      fails when a locale key/placeholder/translation drifts from en.ts
```
