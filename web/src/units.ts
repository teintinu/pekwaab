export type DistanceUnit = 'auto' | 'km' | 'mi';
export type ConsumptionUnit = 'l_per_100km' | 'l_per_km' | 'km_per_l';

export interface UnitSettings {
  distance: DistanceUnit;
  consumption: ConsumptionUnit;
}

const KEY = 'pekwaab.units.v1';

export function loadUnits(): UnitSettings {
  try {
    const parsed = JSON.parse(localStorage.getItem(KEY) ?? '') as Partial<UnitSettings>;
    if (
      (parsed.distance === 'auto' || parsed.distance === 'km' || parsed.distance === 'mi') &&
      (parsed.consumption === 'l_per_100km' ||
        parsed.consumption === 'l_per_km' ||
        parsed.consumption === 'km_per_l')
    ) {
      return { distance: parsed.distance, consumption: parsed.consumption };
    }
  } catch {
    // ignore malformed storage
  }
  return { distance: 'auto', consumption: 'l_per_100km' };
}

export function saveUnits(settings: UnitSettings): void {
  localStorage.setItem(KEY, JSON.stringify(settings));
  window.dispatchEvent(new Event('pekwaab-units'));
}

/** Formats a canonical per-100-km consumption in the driver's preferred unit. */
export function formatConsumption(valuePer100km: number, unit: ConsumptionUnit): string {
  if (!Number.isFinite(valuePer100km) || valuePer100km <= 0) return '—';
  if (unit === 'l_per_km') return `${(valuePer100km / 100).toFixed(3)} L/km`;
  if (unit === 'km_per_l') return `${(100 / valuePer100km).toFixed(1)} km/L`;
  return `${valuePer100km.toFixed(1)} L/100 km`;
}
