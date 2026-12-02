import type { VehicleKind, VehicleProfile } from '../api';

const STORAGE_KEY = 'pekwaab.vehicle-profile.v1';
const VEHICLE_KINDS: readonly VehicleKind[] = ['electric', 'combustion', 'hybrid'];

export interface CachedVehicleProfile {
  profile: VehicleProfile;
  savedAt: number;
}

function isNumberOrNull(value: unknown): value is number | null {
  return value === null || typeof value === 'number';
}

function isVehicleKind(value: unknown): value is VehicleKind {
  return typeof value === 'string' && VEHICLE_KINDS.some((kind) => kind === value);
}

function isVehicleProfile(value: unknown): value is VehicleProfile {
  if (typeof value !== 'object' || value === null) {
    return false;
  }
  const profile = value as Record<string, unknown>;
  return (
    isVehicleKind(profile.kind) &&
    isNumberOrNull(profile.battery_kwh_usable) &&
    isNumberOrNull(profile.reference_consumption_wh_per_km) &&
    isNumberOrNull(profile.fuel_l_per_100km) &&
    isNumberOrNull(profile.tank_liters) &&
    isNumberOrNull(profile.mass_kg) &&
    isNumberOrNull(profile.drag_area) &&
    isNumberOrNull(profile.battery_soc_percent)
  );
}

export function saveCachedVehicleProfile(profile: VehicleProfile): void {
  const entry: CachedVehicleProfile = { profile, savedAt: Date.now() };
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(entry));
  } catch {
    // Caching is best-effort; the API remains the source of truth.
  }
}

export function loadCachedVehicleProfile(): CachedVehicleProfile | null {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (raw === null) {
      return null;
    }
    const parsed: unknown = JSON.parse(raw);
    if (typeof parsed !== 'object' || parsed === null) {
      return null;
    }
    const entry = parsed as Record<string, unknown>;
    if (typeof entry.savedAt !== 'number' || !isVehicleProfile(entry.profile)) {
      return null;
    }
    return { profile: entry.profile, savedAt: entry.savedAt };
  } catch {
    return null;
  }
}

export function clearCachedVehicleProfile(): void {
  try {
    window.localStorage.removeItem(STORAGE_KEY);
  } catch {
    // Nothing to clear if storage is unavailable.
  }
}
