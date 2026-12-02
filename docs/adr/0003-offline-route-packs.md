# ADR 0003 — Offline route packs for PMTiles

Status: proposed (design agreed with the user, implementation pending).

## Context

A full PMTiles archive per route is not a simple slice: PMTiles is a random-access tile archive, and a
corridor would have to be clipped server-side or fetched tile by tile. Phones also cannot store a
4,000 km route at urban zoom. The user asked for a corridor width `X km`, a non-blocking download, and
more detail near the driver than far away.

## Decision

1. **Corridor of tiles, not a PMTiles cut.** The client computes the route buffer at `X km` and
   downloads the vector tiles that intersect it from a regional PMTiles source, storing tile bytes in
   Cache Storage/IndexedDB with a manifest (route id, width, zooms, byte size, timestamps).
2. **`X km` selector** at route creation: `0` means online-only; larger values increase the pack.
   Show an estimated size and a hard cap (default 500 MB) before downloading.
3. **Progressive download**: show the route immediately; a discreet progress indicator downloads
   tiles in priority order (current segment first, then forward). Cancel/retry/resume are supported.
4. **Graded detail**: current/next 100–200 km at zoom 14–15; 200–800 km at 12–13; beyond 800 km at
   9–11. As the driver advances, prefetch the next segment and evict tiles behind the car.
5. **Auxiliary data**: POIs (amenities) and hazards/traffic are cached as JSON per corridor segment
   with their own TTL; they are not baked into the map tiles. Hazard/traffic snapshots expire quickly
   and are refreshed when online; offline reports are queued and synced peer-to-peer or with the
   backend seed (ADR 0004).
6. **Format**: MapLibre + PMTiles on web, Android and iOS reads the same tile pack/manifest; the PMTiles
   source stays remote and is queried by range requests, never embedded whole.

## Consequences

- A 100 km corridor at 20 km width is roughly 30–100 MB; a 300 km at 50 km roughly 150–400 MB. The
  estimates must be measured against the real archive before shipping.
- A 4,000 km route is only feasible with graded zoom and a rolling window; no high zoom everywhere.
- Online-only remains the default; the pack is an explicit user choice.
- Tile expiry and schema changes need a pack version field; stale packs can be refreshed in place.
- Apple/Android offline managers will list these packs with size, last use and deletion warnings.
