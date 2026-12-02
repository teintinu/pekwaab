/**
 * Offline bridge to the Rust domain.
 *
 * The browser must apply exactly the same energy and coverage rules as the backend, so this module
 * calls the WASM build of `pekwaab-domain` instead of reimplementing them in TypeScript.
 */
import init, {
  estimate_energy,
  decide_p2p,
  evaluate_hazard_alerts,
  validate_bookmark,
  max_upload_attempts,
  offline_coverage,
  plan_offline_removal,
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

/** `OfflineAssetKind` in the Rust domain, serialized as snake_case. */
export type OfflineAssetKind = 'map_area' | 'route' | 'hazards' | 'traffic' | 'other';

/** One downloaded item as the Rust removal planner expects it. */
export interface OfflineAsset {
  id: string;
  kind: OfflineAssetKind;
  label: string;
  size_bytes: number;
  last_used_at_ms: number;
  dependencies: string[];
}

/** Result of `plan_offline_removal`: dependents first, the target last. */
export interface RemovalPlan {
  target_id: string;
  remove_ids: string[];
  total_bytes: number;
  affected_routes: string[];
  warnings: string[];
}

export const OFFLINE_ASSET_KINDS: readonly OfflineAssetKind[] = [
  'map_area',
  'route',
  'hazards',
  'traffic',
  'other',
];

export function isOfflineAssetKind(value: unknown): value is OfflineAssetKind {
  return (
    typeof value === 'string' &&
    (OFFLINE_ASSET_KINDS as readonly string[]).includes(value)
  );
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

/**
 * Plans deleting one offline asset plus every asset that transitively depends on it. The Rust
 * domain owns the dependency walk and the byte total; the registry only supplies the assets.
 */
export async function planOfflineRemoval(
  assets: readonly OfflineAsset[],
  targetId: string,
): Promise<RemovalPlan> {
  await ensureReady();
  const payload: OfflineAsset[] = assets.map((asset) => ({
    id: asset.id,
    kind: asset.kind,
    label: asset.label,
    size_bytes: asset.size_bytes,
    last_used_at_ms: asset.last_used_at_ms,
    dependencies: [...asset.dependencies],
  }));
  const raw = plan_offline_removal(JSON.stringify(payload), targetId);
  return JSON.parse(raw) as RemovalPlan;
}

export function domainVersion(): string {
  return version();
}


export interface DrivingContext {
  position: { lat: number; lon: number; altitude_m: number | null; timestamp_ms: number };
  heading_deg: number | null;
  speed_mps: number | null;
}

export async function decideP2p(
  consent: boolean,
  network: string,
  saveData: boolean,
  roaming: boolean,
): Promise<string> {
  await ensureReady();
  return decide_p2p(consent, network, saveData, roaming);
}

export async function validateBookmark(json: string): Promise<boolean> {
  await ensureReady();
  return validate_bookmark(json);
}

export interface HazardAlert {
  hazard_id: string;
  kind: string;
  distance_m: number;
  bearing_deg: number;
  eta_s: number | null;
}

/** Filters hazards to the ones ahead of the driver using the Rust domain (WASM). */
export async function evaluateHazardAlerts(
  context: DrivingContext,
  hazards: readonly unknown[],
  lookaheadM = 800,
): Promise<HazardAlert[]> {
  await ensureReady();
  const raw = evaluate_hazard_alerts(
    JSON.stringify(context),
    Date.now(),
    JSON.stringify(hazards),
    lookaheadM,
  );
  return JSON.parse(raw) as HazardAlert[];
}
