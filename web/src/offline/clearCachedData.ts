import { clearHazardCache } from './hazardCache';
import { clearCachedRoute } from './routeCache';
import { clearCachedVehicleProfile } from './vehicleCache';

/**
 * Clears cached API data (hazards and the planned route), the cached vehicle profile and Cache
 * Storage. Pending hazard reports are user data, not cache, so they are deliberately kept.
 */
export async function clearCachedData(): Promise<void> {
  clearHazardCache();
  clearCachedVehicleProfile();
  clearCachedRoute();
  if ('caches' in window) {
    const keys = await window.caches.keys();
    await Promise.all(keys.map((key) => window.caches.delete(key)));
  }
}
