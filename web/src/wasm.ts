/**
 * Offline bridge to the Rust domain.
 *
 * The browser must apply exactly the same energy and coverage rules as the backend, so this module
 * calls the WASM build of `pekwaab-domain` instead of reimplementing them in TypeScript.
 */
import init, {
  estimate_energy,
  max_upload_attempts,
  offline_coverage,
  version,
} from './wasm/pekwaab_domain.js';
import wasmUrl from './wasm/pekwaab_domain_bg.wasm?url';
import type { TripEstimate, TripPoint, VehicleProfile } from './api';

let ready: Promise<void> | null = null;

function ensureReady(): Promise<void> {
  ready ??= init(wasmUrl).then(() => undefined);
  return ready;
}

export interface Coverage {
  minLat: number;
  minLon: number;
  maxLat: number;
  maxLon: number;
  corridorKm: number;
}

interface DomainVehicle {
  kind: string;
  battery_kwh_usable: number | null;
  reference_consumption_wh_per_km: number | null;
  fuel_l_per_100km: number | null;
  tank_liters: number | null;
  mass_kg: number;
  drag_area: number;
  soc_percent: number | null;
}

function toDomainVehicle(profile: VehicleProfile): DomainVehicle {
  return {
    kind: profile.kind,
    battery_kwh_usable: profile.battery_kwh_usable,
    reference_consumption_wh_per_km: profile.reference_consumption_wh_per_km,
    fuel_l_per_100km: profile.fuel_l_per_100km,
    tank_liters: profile.tank_liters,
    mass_kg: profile.mass_kg ?? 1900,
    drag_area: profile.drag_area ?? 0.62,
    soc_percent: profile.battery_soc_percent,
  };
}

export async function estimateEnergyLocal(
  profile: VehicleProfile,
  points: readonly TripPoint[],
): Promise<TripEstimate> {
  await ensureReady();
  const raw = estimate_energy(JSON.stringify(toDomainVehicle(profile)), JSON.stringify(points));
  return JSON.parse(raw) as TripEstimate;
}

export async function coverageForRoute(
  points: readonly TripPoint[],
  corridorKm = 3,
): Promise<Coverage> {
  await ensureReady();
  const raw = offline_coverage(JSON.stringify(points), corridorKm);
  const parsed = JSON.parse(raw) as {
    min_lat: number;
    min_lon: number;
    max_lat: number;
    max_lon: number;
    corridor_km: number;
  };
  return {
    minLat: parsed.min_lat,
    minLon: parsed.min_lon,
    maxLat: parsed.max_lat,
    maxLon: parsed.max_lon,
    corridorKm: parsed.corridor_km,
  };
}

export async function retryLimit(): Promise<number> {
  await ensureReady();
  return max_upload_attempts();
}

export function domainVersion(): string {
  return version();
}
