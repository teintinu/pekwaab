import { clearHazardCache } from './hazardCache';
import { clearCachedVehicleProfile } from './vehicleCache';

/**
 * Clears cached API data and the cached vehicle profile. Pending hazard reports
 * are user data, not cache, so they are deliberately kept.
 */
export async function clearCachedData(): Promise<void> {
  clearHazardCache();
  clearCachedVehicleProfile();
  if ('caches' in window) {
    const keys = await window.caches.keys();
    await Promise.all(keys.map((key) => window.caches.delete(key)));
  }
}
