import type { TripPoint } from '../api';
import type { Bbox } from '../geo';
import { UiError } from '../i18n/errors';
import { coverageForRoute } from '../wasm';

/** Must match `runtimeCaching` for tile.openstreetmap.org in vite.config.ts. */
export const TILE_CACHE_NAME = 'pekwaab-map-tiles';
const TEMPLATE =
  import.meta.env.VITE_TILE_URL ?? 'https://tile.openstreetmap.org/{z}/{x}/{y}.png';
const TILE_URL = (z: number, x: number, y: number) =>
  TEMPLATE.replace('{z}', String(z)).replace('{x}', String(x)).replace('{y}', String(y));

/** Zooms downloaded for an area, highest first because they matter most while driving. */
export const TILE_ZOOMS: readonly number[] = [15, 14, 13, 12, 11];
const MAX_TILES = 2_000;
const CONCURRENCY = 4;

export interface TileProgress {
  done: number;
  total: number;
  bytes: number;
}

export interface RouteTileProgress extends TileProgress {
  /** Corridor bbox returned by the domain coverage rule, stored for later tile deletion. */
  bbox: Bbox;
}

function lonToTileX(lon: number, zoom: number): number {
  return Math.floor(((lon + 180) / 360) * 2 ** zoom);
}

function latToTileY(lat: number, zoom: number): number {
  const radians = (lat * Math.PI) / 180;
  return Math.floor(
    ((1 - Math.log(Math.tan(radians) + 1 / Math.cos(radians)) / Math.PI) / 2) * 2 ** zoom,
  );
}

/** Number of tiles a bbox needs at every download zoom, before the cap is applied. */
export function tileCountForBbox(bbox: Bbox): number {
  let total = 0;
  for (const zoom of TILE_ZOOMS) {
    const minX = lonToTileX(bbox.minLon, zoom);
    const maxX = lonToTileX(bbox.maxLon, zoom);
    const minY = latToTileY(bbox.maxLat, zoom);
    const maxY = latToTileY(bbox.minLat, zoom);
    total += (maxX - minX + 1) * (maxY - minY + 1);
  }
  return total;
}

/**
 * URLs a bbox covers at the given zooms. The download path and offline deletion both use this
 * helper, so a stored bbox regenerates exactly the cache keys that were written.
 */
export function tileUrlsForBbox(
  bbox: Bbox,
  zooms: readonly number[] = TILE_ZOOMS,
): string[] {
  const keys: string[] = [];
  for (const zoom of zooms) {
    const minX = lonToTileX(bbox.minLon, zoom);
    const maxX = lonToTileX(bbox.maxLon, zoom);
    const minY = latToTileY(bbox.maxLat, zoom);
    const maxY = latToTileY(bbox.minLat, zoom);
    for (let x = minX; x <= maxX && keys.length < MAX_TILES; x += 1) {
      for (let y = minY; y <= maxY && keys.length < MAX_TILES; y += 1) {
        keys.push(TILE_URL(zoom, x, y));
      }
    }
    if (keys.length >= MAX_TILES) {
      break;
    }
  }
  return keys;
}

/**
 * Downloads map tiles for a bbox into the service worker cache.
 *
 * Demo cap: 2000 tiles at zooms 11–15. The public OSM tile service forbids bulk downloads, so
 * production must point this and the service worker at an own tile server or a PMTiles package.
 */
export async function downloadAreaTiles(
  bbox: Bbox,
  onProgress: (progress: TileProgress) => void,
  signal?: AbortSignal,
): Promise<TileProgress> {
  if (typeof caches === 'undefined') {
    throw new UiError('offline.cacheUnsupported');
  }
  const cache = await caches.open(TILE_CACHE_NAME);
  const keys = tileUrlsForBbox(bbox);
  if (keys.length === 0) {
    throw new UiError('offline.areaTooLarge');
  }

  let done = 0;
  let bytes = 0;
  const total = keys.length;
  onProgress({ done, total, bytes });

  let cursor = 0;
  let failure: unknown = null;
  async function worker(): Promise<void> {
    while (cursor < keys.length) {
      if (signal?.aborted) {
        return;
      }
      const url = keys[cursor];
      cursor += 1;
      try {
        const cached = await cache.match(url);
        if (cached === undefined) {
          const response = await fetch(url, { mode: 'cors' });
          if (response.ok) {
            const blob = await response.clone().blob();
            await cache.put(url, response);
            bytes += blob.size;
          }
        }
      } catch (error) {
        failure = error;
      }
      done += 1;
      if (done % 10 === 0 || done === total) {
        onProgress({ done, total, bytes });
      }
    }
  }

  await Promise.all(Array.from({ length: CONCURRENCY }, () => worker()));
  onProgress({ done, total, bytes });
  if (signal?.aborted) {
    throw new UiError('offline.downloadCancelled');
  }
  if (failure !== null && done === 0) {
    throw failure;
  }
  return { done, total, bytes };
}

/** Downloads the corridor around a planned route (3 km each side). */
export async function downloadRouteTiles(
  geometry: readonly TripPoint[],
  onProgress: (progress: TileProgress) => void,
  signal?: AbortSignal,
): Promise<RouteTileProgress> {
  if (geometry.length < 2) {
    throw new UiError('offline.routeTooShort');
  }
  const coverage = await coverageForRoute(geometry);
  const bbox: Bbox = {
    minLat: coverage.minLat,
    minLon: coverage.minLon,
    maxLat: coverage.maxLat,
    maxLon: coverage.maxLon,
  };
  const progress = await downloadAreaTiles(bbox, onProgress, signal);
  return { ...progress, bbox };
}

/**
 * Deletes the cached tiles of removed areas. URLs still needed by a surviving map area are kept,
 * so two areas that share tiles do not break each other. Returns the number of cache entries
 * deleted.
 */
export async function deleteCachedAreaTiles(
  areas: readonly { bbox: Bbox; zooms: readonly number[] }[],
  keepUrls: ReadonlySet<string> = new Set(),
): Promise<number> {
  if (typeof caches === 'undefined') {
    return 0;
  }
  const cache = await caches.open(TILE_CACHE_NAME);
  const urls = new Set<string>();
  for (const area of areas) {
    for (const url of tileUrlsForBbox(area.bbox, area.zooms)) {
      if (!keepUrls.has(url)) {
        urls.add(url);
      }
    }
  }
  const pending = [...urls];
  let deleted = 0;
  for (let index = 0; index < pending.length; index += 32) {
    const results = await Promise.all(
      pending.slice(index, index + 32).map((url) => cache.delete(url)),
    );
    deleted += results.filter(Boolean).length;
  }
  return deleted;
}

/** Removes every cached map tile. */
export async function clearOfflineTiles(): Promise<void> {
  if (typeof caches === 'undefined') {
    return;
  }
  await caches.delete(TILE_CACHE_NAME);
}
