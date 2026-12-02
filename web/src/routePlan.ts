import type { TripPoint } from './api';
import { distanceMeters } from './geo';

/** The energy and charging services accept a bounded number of points. */
export const MAX_ROUTE_ESTIMATE_POINTS = 120;

/**
 * Picks at most `maxPoints` vertices spaced evenly by distance along the polyline and assigns
 * timestamps one second apart. The estimate endpoint uses the timestamps only for sampling, so a
 * synthetic cadence is enough; the route duration comes from the routing service.
 */
export function thinRouteGeometry(
  geometry: readonly TripPoint[],
  maxPoints = MAX_ROUTE_ESTIMATE_POINTS,
): TripPoint[] {
  if (geometry.length === 0 || maxPoints < 1) {
    return [];
  }
  const count = Math.min(maxPoints, geometry.length);
  const baseTimestamp = Date.now();

  if (count === 1) {
    const point = geometry[0];
    return [
      {
        lat: point.lat,
        lon: point.lon,
        altitude_m: point.altitude_m ?? 0,
        timestamp_ms: baseTimestamp,
      },
    ];
  }

  const cumulative: number[] = [0];
  let total = 0;
  for (let index = 1; index < geometry.length; index += 1) {
    total += distanceMeters(geometry[index - 1], geometry[index]);
    cumulative.push(total);
  }

  const points: TripPoint[] = [];
  let cursor = 0;
  let lastIndex = -1;
  for (let index = 0; index < count; index += 1) {
    const target = (total * index) / (count - 1);
    while (cursor < geometry.length - 1 && cumulative[cursor] < target) {
      cursor += 1;
    }
    // Dense clusters can map two targets to the same vertex; keep the list unique.
    if (cursor === lastIndex) {
      continue;
    }
    lastIndex = cursor;
    const point = geometry[cursor];
    points.push({
      lat: point.lat,
      lon: point.lon,
      altitude_m: point.altitude_m ?? 0,
      timestamp_ms: baseTimestamp + points.length * 1_000,
    });
  }
  return points;
}

/** Average speed of a planned route in km/h, or null when the duration is unusable. */
export function routeAverageSpeedKmh(distanceM: number, durationS: number): number | null {
  if (!Number.isFinite(distanceM) || !Number.isFinite(durationS) || durationS <= 0) {
    return null;
  }
  return (distanceM / durationS) * 3.6;
}
