import type {
  ChargingPlan,
  ChargingStation,
  ChargingStop,
  EnergyBreakdown,
  Route,
  TripEstimate,
  TripPoint,
} from '../api';

const STORAGE_KEY = 'pekwaab.route-plan.v1';

export type RouteSource = 'live' | 'cached';

/** A planned route together with its energy estimate and charging plan. */
export interface RoutePlan {
  route: Route;
  estimate: TripEstimate | null;
  estimateError: string | null;
  charging: ChargingPlan | null;
  chargingError: string | null;
  socAfterPercent: number | null;
  savedAt: number;
}

export type RoutePlanDraft = Omit<RoutePlan, 'savedAt'>;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
}

function isFiniteNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value);
}

function isNullableString(value: unknown): value is string | null {
  return value === null || typeof value === 'string';
}

function isTripPoint(value: unknown): value is TripPoint {
  if (!isRecord(value)) {
    return false;
  }
  const altitude = value.altitude_m;
  return (
    isFiniteNumber(value.lat) &&
    isFiniteNumber(value.lon) &&
    isFiniteNumber(value.timestamp_ms) &&
    (altitude === undefined || altitude === null || isFiniteNumber(altitude))
  );
}

function isRoute(value: unknown): value is Route {
  return (
    isRecord(value) &&
    Array.isArray(value.geometry) &&
    value.geometry.length >= 2 &&
    value.geometry.every(isTripPoint) &&
    isFiniteNumber(value.distance_m) &&
    isFiniteNumber(value.duration_s)
  );
}

function isBreakdown(value: unknown): value is EnergyBreakdown {
  return (
    isRecord(value) &&
    isFiniteNumber(value.rolling_wh) &&
    isFiniteNumber(value.aero_wh) &&
    isFiniteNumber(value.grade_wh) &&
    isFiniteNumber(value.aux_wh)
  );
}

function isEstimate(value: unknown): value is TripEstimate {
  return (
    isRecord(value) &&
    isFiniteNumber(value.distance_m) &&
    isFiniteNumber(value.duration_s) &&
    isFiniteNumber(value.average_speed_kmh) &&
    isFiniteNumber(value.energy_wh) &&
    (value.fuel_liters === null || isFiniteNumber(value.fuel_liters)) &&
    isBreakdown(value.breakdown) &&
    isFiniteNumber(value.altitude_gain_m) &&
    (value.soc_after_percent === undefined ||
      value.soc_after_percent === null ||
      isFiniteNumber(value.soc_after_percent))
  );
}

function isStation(value: unknown): value is ChargingStation {
  return (
    isRecord(value) &&
    typeof value.id === 'string' &&
    typeof value.name === 'string' &&
    isFiniteNumber(value.lat) &&
    isFiniteNumber(value.lon) &&
    isFiniteNumber(value.power_kw) &&
    Array.isArray(value.connectors) &&
    value.connectors.every((connector) => typeof connector === 'string') &&
    (value.price_per_kwh === null || isFiniteNumber(value.price_per_kwh)) &&
    (value.available === null || isFiniteNumber(value.available)) &&
    (value.total === null || isFiniteNumber(value.total))
  );
}

function isStop(value: unknown): value is ChargingStop {
  return (
    isRecord(value) &&
    isStation(value.station) &&
    isFiniteNumber(value.at_distance_m) &&
    isFiniteNumber(value.arrival_soc_percent) &&
    isFiniteNumber(value.departure_soc_percent) &&
    isFiniteNumber(value.charge_minutes)
  );
}

function isChargingPlan(value: unknown): value is ChargingPlan {
  return (
    isRecord(value) &&
    Array.isArray(value.stops) &&
    value.stops.every(isStop) &&
    isFiniteNumber(value.total_charge_minutes) &&
    isFiniteNumber(value.total_distance_m) &&
    typeof value.feasible === 'boolean'
  );
}

function isRoutePlan(value: unknown): value is RoutePlan {
  return (
    isRecord(value) &&
    isRoute(value.route) &&
    (value.estimate === null || isEstimate(value.estimate)) &&
    isNullableString(value.estimateError) &&
    (value.charging === null || isChargingPlan(value.charging)) &&
    isNullableString(value.chargingError) &&
    (value.socAfterPercent === null || isFiniteNumber(value.socAfterPercent)) &&
    isFiniteNumber(value.savedAt)
  );
}

/**
 * Persists the last planned route, estimate and charging plan. Best-effort: private browsing or a
 * full quota must not break planning itself.
 */
export function saveCachedRoute(draft: RoutePlanDraft): RoutePlan {
  const entry: RoutePlan = { ...draft, savedAt: Date.now() };
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(entry));
  } catch {
    // The plan still works for this session.
  }
  return entry;
}

export function readCachedRoute(): RoutePlan | null {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (raw === null) {
      return null;
    }
    const parsed: unknown = JSON.parse(raw);
    return isRoutePlan(parsed) ? parsed : null;
  } catch {
    return null;
  }
}

export function clearCachedRoute(): void {
  try {
    window.localStorage.removeItem(STORAGE_KEY);
  } catch {
    // Nothing to clear when storage is unavailable.
  }
}
