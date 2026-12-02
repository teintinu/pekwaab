import { useEffect, useState } from 'react';
import { cacheFlags, deviceId, fetchFlags, readCachedFlags } from '../flags';

export type FeatureFlags = Record<string, boolean>;

/**
 * Fetches the A/B flags for this device, falling back to the last cached values offline.
 * Unknown flags stay undefined; callers decide the default for their own feature.
 */
export function useFeatureFlags(): { flags: FeatureFlags; ready: boolean; userId: string } {
  const [userId] = useState(() => deviceId());
  const [flags, setFlags] = useState<FeatureFlags>(() => readCachedFlags());
  const [ready, setReady] = useState(false);

  useEffect(() => {
    const controller = new AbortController();
    fetchFlags(userId, controller.signal)
      .then((states) => {
        const map: FeatureFlags = {};
        for (const state of states) {
          map[state.key] = state.enabled;
        }
        setFlags(map);
        cacheFlags(states);
        setReady(true);
      })
      .catch(() => {
        if (!controller.signal.aborted) {
          setReady(true);
        }
      });
    return () => controller.abort();
  }, [userId]);

  return { flags, ready, userId };
}
