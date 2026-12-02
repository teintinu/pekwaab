import type { TripPoint } from '../api';
import type { Bbox } from '../geo';
import { coverageForRoute } from '../wasm';

/** Must match `runtimeCaching` for tile.openstreetmap.org in vite.config.ts. */
export const TILE_CACHE_NAME = 'pekwaab-map-tiles';
const TILE_URL = (z: number, x: number, y: number) =>
  `https://tile.openstreetmap.org/${z}/${x}/${y}.png`;
const ZOOMS = [15, 14, 13, 12, 11];
const MAX_TILES = 1_500;
const CONCURRENCY = 4;

export interface TileProgress {
  done: number;
  total: number;
  bytes: number;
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
  for (const zoom of ZOOMS) {
    const minX = lonToTileX(bbox.minLon, zoom);
    const maxX = lonToTileX(bbox.maxLon, zoom);
    const minY = latToTileY(bbox.maxLat, zoom);
    const maxY = latToTileY(bbox.minLat, zoom);
    total += (maxX - minX + 1) * (maxY - minY + 1);
  }
  return total;
}

/**
 * Downloads map tiles for the corridor around a route into the service worker cache.
 *
 * This is a demo cap (1500 tiles, zooms 11–15): the public OSM tile service forbids bulk downloads,
 * so production deployments must point `TILE_URL`/the service worker at their own tile server or
 * PMTiles package.
 */
export async function downloadRouteTiles(
  geometry: readonly TripPoint[],
  onProgress: (progress: TileProgress) => void,
  signal?: AbortSignal,
): Promise<TileProgress> {
  if (geometry.length < 2) {
    throw new Error('Plan a route before downloading its map.');
  }
  if (typeof caches === 'undefined') {
    throw new Error('This browser does not expose the Cache API.');
  }
  const coverage = await coverageForRoute(geometry);
  const bbox: Bbox = {
    minLat: coverage.minLat,
    minLon: coverage.minLon,
    maxLat: coverage.maxLat,
    maxLon: coverage.maxLon,
  };

  const cache = await caches.open(TILE_CACHE_NAME);
  const keys: string[] = [];
  for (const zoom of ZOOMS) {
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
    throw new DOMException('Download cancelled', 'AbortError');
  }
  if (failure !== null && done === 0) {
    throw failure;
  }
  return { done, total, bytes };
}

/** Removes every cached map tile. */
export async function clearOfflineTiles(): Promise<void> {
  if (typeof caches === 'undefined') {
    return;
  }
  await caches.delete(TILE_CACHE_NAME);
}
