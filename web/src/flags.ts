import { newId } from './id';
const DEVICE_KEY = 'pekwaab.device-id';
const CACHE_KEY = 'pekwaab.flags.v1';

export type FlagAssignment = 'disabled' | 'allowlisted' | 'rollout' | 'not_in_rollout';

export interface FlagState {
  key: string;
  enabled: boolean;
  assignment: FlagAssignment;
}

/** Stable anonymous id used for A/B assignment and offline report idempotency. */
export function deviceId(): string {
  let value = window.localStorage.getItem(DEVICE_KEY);
  if (value === null || value.length < 8) {
    value = newId();
    window.localStorage.setItem(DEVICE_KEY, value);
  }
  return value;
}

export async function fetchFlags(userId: string, signal?: AbortSignal): Promise<FlagState[]> {
  const response = await fetch(`/v1/flags?user_id=${encodeURIComponent(userId)}`, { signal });
  if (!response.ok) {
    throw new Error(`flags request failed: ${response.status}`);
  }
  return (await response.json()) as FlagState[];
}

export function readCachedFlags(): Record<string, boolean> {
  try {
    const raw = window.localStorage.getItem(CACHE_KEY);
    return raw === null ? {} : (JSON.parse(raw) as Record<string, boolean>);
  } catch {
    return {};
  }
}

export function cacheFlags(flags: FlagState[]): void {
  try {
    const map: Record<string, boolean> = {};
    for (const flag of flags) {
      map[flag.key] = flag.enabled;
    }
    window.localStorage.setItem(CACHE_KEY, JSON.stringify(map));
  } catch {
    // Flags stay in memory when storage is unavailable.
  }
}
