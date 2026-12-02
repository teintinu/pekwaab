import { listHazards, listTraffic } from '../api';
import { formatBbox, padBbox, pointsBbox, type Bbox } from '../geo';
import type { TrackPoint } from '../hooks/useGeolocation';
import { coverageForRoute } from '../wasm';
import { cacheHazards } from './hazardCache';
import { cacheTraffic } from './trafficCache';

const inFlight = new Map<string, Promise<void>>();

/**
 * Fetches hazards for an area so they are available offline and caches them with
 * a timestamp. Best-effort: preloading never blocks the UI.
 *
 * `preloadRouteHazards` asks the Rust domain (WASM) for the 3 km corridor around the driven
 * route, so offline coverage is not a second TypeScript rule.
 */
export function preloadHazards(bbox: Bbox): Promise<void> {
  const bboxKey = formatBbox(bbox);
  const existing = inFlight.get(bboxKey);
  if (existing !== undefined) {
    return existing;
  }
  const request = listHazards(bboxKey)
    .then((hazards) => {
      cacheHazards(bboxKey, hazards);
    })
    .catch(() => {
      // Offline or API failure: keep whatever is already cached.
    })
    .finally(() => {
      inFlight.delete(bboxKey);
    });
  inFlight.set(bboxKey, request);
  return request;
}


/**
 * Preloads hazards along the driven track using the domain's offline-coverage rule.
 * Falls back to the local 3 km padding only if the WASM module cannot load.
 */
export async function preloadRouteHazards(points: readonly TrackPoint[]): Promise<void> {
  if (points.length < 2) {
    const bbox = pointsBbox(points);
    if (bbox !== null) {
      await preloadHazards(padBbox(bbox, 3_000));
    }
    return;
  }
  const trip = points.map((point) => ({
    lat: point.lat,
    lon: point.lon,
    altitude_m: point.altitudeM ?? 0,
    timestamp_ms: point.timestampMs,
  }));
  try {
    const coverage = await coverageForRoute(trip);
    await preloadHazards({
      minLat: coverage.minLat,
      minLon: coverage.minLon,
      maxLat: coverage.maxLat,
      maxLon: coverage.maxLon,
    });
  } catch {
    const bbox = pointsBbox(points);
    if (bbox !== null) {
      await preloadHazards(padBbox(bbox, 3_000));
    }
  }
}


/** Caches hazards and traffic for an area; both are needed before going offline. */
function preloadArea(bbox: Bbox): Promise<void> {
  const bboxKey = formatBbox(bbox);
  const traffic = listTraffic(bboxKey)
    .then((incidents) => {
      cacheTraffic(bboxKey, incidents);
    })
    .catch(() => {
      // Best-effort; cached traffic stays available.
    });
  return Promise.all([preloadHazards(bbox), traffic]).then(() => undefined);
}

/** Preloads everything a route needs, using the domain coverage rule. */
export async function preloadRoute(points: readonly TrackPoint[]): Promise<void> {
  if (points.length < 2) {
    const bbox = pointsBbox(points);
    if (bbox !== null) {
      await preloadArea(padBbox(bbox, 3_000));
    }
    return;
  }
  const trip = points.map((point) => ({
    lat: point.lat,
    lon: point.lon,
    altitude_m: point.altitudeM ?? 0,
    timestamp_ms: point.timestampMs,
  }));
  try {
    const coverage = await coverageForRoute(trip);
    await preloadArea({
      minLat: coverage.minLat,
      minLon: coverage.minLon,
      maxLat: coverage.maxLat,
      maxLon: coverage.maxLon,
    });
  } catch {
    const bbox = pointsBbox(points);
    if (bbox !== null) {
      await preloadArea(padBbox(bbox, 3_000));
    }
  }
}
