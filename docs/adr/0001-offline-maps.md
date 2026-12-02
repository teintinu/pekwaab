# ADR 0001 — Offline basemap strategy

Status: accepted for v0.0.1, migration planned.

## Context

Offline is a first-class requirement: routes must be usable without connectivity, including the
basemap. The web client uses Leaflet with raster tiles (OSM by default). Those tiles are cached by the
service worker as they are viewed, and the app can pre-download the visible area or a route corridor
(zooms 11–15, capped at 2,000 tiles). The public OSM tile service forbids bulk downloads, so this is a
demo path; production needs its own tiles.

## Options

1. **Self-hosted raster tiles** (TileServer GL / mbtiles): minimal client change (`VITE_TILE_URL`),
   works with the existing Leaflet map and service-worker cache. Area downloads are straightforward.
   Storage grows with zoom and area; global offline is impractical.
2. **PMTiles (vector) + MapLibre GL**: a single archive served over HTTP range requests, one file per
   region, ideal for “download the region once”. Requires replacing Leaflet with MapLibre, a style,
   a tile-generation pipeline (tilemaker/tippecanoe + pmtiles) and a download UX for archives (tens to
   hundreds of MB).
3. **Hybrid**: raster now, PMTiles for regions later, same UI/domain.

## Decision

Ship v0.0.1 with **(1)** and keep the client decoupled through `VITE_TILE_URL` and the domain’s
`PlanOfflineCoverage`. Adopt **(2)** next for web and iOS (MapLibre supports both); Android needs a
MapLibre native view or a WebView, which is a separate decision.

## Consequences

- Today: offline works for the areas the user downloads, bounded by the OSM policy and the tile cap.
- PMTiles migration touches only presentation + a new tile-generation pipeline; business rules
  (coverage, energy, routing, hazards) stay in `pekwaab-domain` and do not change.
- Offline archive downloads must be explicit (size shown before download), resumable and clearable;
  storage quota is surfaced in the offline panel (`navigator.storage.estimate`).

## Migration outline

1. Generate a São Paulo PMTiles package with tilemaker (OSM extract + style) and publish it.
2. Add a MapLibre map implementation behind the same props as `MapCanvas`; keep Leaflet as fallback.
3. Download the archive into Cache Storage with progress and mount it through the `pmtiles` protocol.
4. Validate offline routing/energy/hazards against the cached archive.
5. Repeat for iOS with MapLibre; evaluate Android afterwards.
