import type { LatLngBounds } from 'leaflet';

export interface LatLon {
  lat: number;
  lon: number;
}

export interface Bbox {
  minLon: number;
  minLat: number;
  maxLon: number;
  maxLat: number;
}

const EARTH_RADIUS_M = 6_371_008.8;
const METERS_PER_DEGREE_LAT = 111_320;
const MIN_COS_LATITUDE = 0.01;

function radians(degrees: number): number {
  return (degrees * Math.PI) / 180;
}

export function distanceMeters(a: LatLon, b: LatLon): number {
  const deltaLat = radians(b.lat - a.lat);
  const deltaLon = radians(b.lon - a.lon);
  const latA = radians(a.lat);
  const latB = radians(b.lat);
  const h =
    Math.sin(deltaLat / 2) ** 2 +
    Math.cos(latA) * Math.cos(latB) * Math.sin(deltaLon / 2) ** 2;
  return 2 * EARTH_RADIUS_M * Math.asin(Math.min(1, Math.sqrt(h)));
}

export function pathDistanceMeters(points: readonly LatLon[]): number {
  let total = 0;
  for (let index = 1; index < points.length; index += 1) {
    total += distanceMeters(points[index - 1], points[index]);
  }
  return total;
}

export function boundsToBbox(bounds: LatLngBounds): Bbox {
  return {
    minLon: bounds.getWest(),
    minLat: bounds.getSouth(),
    maxLon: bounds.getEast(),
    maxLat: bounds.getNorth(),
  };
}

export function formatBbox(bbox: Bbox): string {
  return [bbox.minLon, bbox.minLat, bbox.maxLon, bbox.maxLat]
    .map((value) => value.toFixed(5))
    .join(',');
}

/** Reads a bbox produced by `formatBbox`; null when the text is not a bbox key. */
export function parseBbox(key: string): Bbox | null {
  const parts = key.split(',');
  if (parts.length !== 4) {
    return null;
  }
  const numbers = parts.map(Number);
  if (!numbers.every((value) => Number.isFinite(value))) {
    return null;
  }
  const [minLon, minLat, maxLon, maxLat] = numbers;
  return { minLon, minLat, maxLon, maxLat };
}

export function isBbox(value: unknown): value is Bbox {
  if (typeof value !== 'object' || value === null) {
    return false;
  }
  const box = value as Record<string, unknown>;
  return [box.minLon, box.minLat, box.maxLon, box.maxLat].every(
    (value) => typeof value === 'number' && Number.isFinite(value),
  );
}

export function bboxCenter(bbox: Bbox): LatLon {
  return {
    lat: (bbox.minLat + bbox.maxLat) / 2,
    lon: (bbox.minLon + bbox.maxLon) / 2,
  };
}

/**
 * True when `inner` is fully inside `outer`. The small epsilon absorbs float round-trips through
 * JSON, so an area downloaded from a domain coverage bbox still matches that exact bbox.
 */
export function bboxContains(outer: Bbox, inner: Bbox, epsilon = 1e-9): boolean {
  return (
    inner.minLat >= outer.minLat - epsilon &&
    inner.maxLat <= outer.maxLat + epsilon &&
    inner.minLon >= outer.minLon - epsilon &&
    inner.maxLon <= outer.maxLon + epsilon
  );
}

export function pointsBbox(points: readonly LatLon[]): Bbox | null {
  if (points.length === 0) {
    return null;
  }
  let minLat = points[0].lat;
  let maxLat = points[0].lat;
  let minLon = points[0].lon;
  let maxLon = points[0].lon;
  for (const point of points) {
    minLat = Math.min(minLat, point.lat);
    maxLat = Math.max(maxLat, point.lat);
    minLon = Math.min(minLon, point.lon);
    maxLon = Math.max(maxLon, point.lon);
  }
  return { minLat, minLon, maxLat, maxLon };
}

/**
 * Expands a bounding box by a corridor in metres.
 *
 * TODO(wasm): replace this temporary 3 km corridor with
 * `crates/domain-wasm` `plan_offline_coverage`, which owns offline coverage rules.
 */
export function padBbox(bbox: Bbox, paddingMeters: number): Bbox {
  const latPadding = paddingMeters / METERS_PER_DEGREE_LAT;
  const meanLatRadians = radians((bbox.minLat + bbox.maxLat) / 2);
  const lonPadding =
    paddingMeters / (METERS_PER_DEGREE_LAT * Math.max(Math.cos(meanLatRadians), MIN_COS_LATITUDE));
  return {
    minLat: bbox.minLat - latPadding,
    maxLat: bbox.maxLat + latPadding,
    minLon: bbox.minLon - lonPadding,
    maxLon: bbox.maxLon + lonPadding,
  };
}
