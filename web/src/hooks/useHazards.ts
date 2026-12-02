import { useCallback, useEffect, useState } from 'react';
import { errorMessage, listHazards, type Hazard } from '../api';
import { formatBbox, type Bbox } from '../geo';
import { useI18n } from '../i18n/useI18n';
import { cacheHazards, readCachedHazards } from '../offline/hazardCache';
import { useLatest } from './useLatest';

export type HazardsStatus = 'idle' | 'loading' | 'ready' | 'error';
export type HazardDataSource = 'live' | 'cached';

export interface HazardsState {
  hazards: Hazard[];
  status: HazardsStatus;
  error: string | null;
  source: HazardDataSource | null;
  updatedAt: number | null;
  reload: () => void;
}

export function useHazards(bbox: Bbox | null, online: boolean): HazardsState {
  const { t } = useI18n();
  const tRef = useLatest(t);
  const [hazards, setHazards] = useState<Hazard[]>([]);
  const [status, setStatus] = useState<HazardsStatus>('idle');
  const [error, setError] = useState<string | null>(null);
  const [source, setSource] = useState<HazardDataSource | null>(null);
  const [updatedAt, setUpdatedAt] = useState<number | null>(null);
  const [revision, setRevision] = useState(0);

  const bboxKey = bbox === null ? null : formatBbox(bbox);

  useEffect(() => {
    if (bboxKey === null) {
      return;
    }
    const controller = new AbortController();
    let active = true;

    if (!online) {
      const cached = readCachedHazards(bboxKey);
      if (cached !== null) {
        setHazards(cached.hazards);
        setSource('cached');
        setUpdatedAt(cached.updatedAt);
        setStatus('ready');
        setError(null);
      } else {
        setHazards([]);
        setSource(null);
        setUpdatedAt(null);
        setStatus('error');
        setError(tRef.current('hazards.offlineNoCache'));
      }
      return () => {
        active = false;
      };
    }

    setStatus('loading');
    setError(null);
    listHazards(bboxKey, controller.signal)
      .then((next) => {
        if (!active) {
          return;
        }
        const cachedAt = cacheHazards(bboxKey, next);
        setHazards(next);
        setSource('live');
        setUpdatedAt(cachedAt);
        setStatus('ready');
      })
      .catch((requestError: unknown) => {
        if (!active || controller.signal.aborted) {
          return;
        }
        const cached = readCachedHazards(bboxKey);
        if (cached !== null) {
          setHazards(cached.hazards);
          setSource('cached');
          setUpdatedAt(cached.updatedAt);
          setStatus('ready');
        } else {
          setStatus('error');
          setSource(null);
          setUpdatedAt(null);
        }
        setError(errorMessage(requestError, tRef.current));
      });

    return () => {
      active = false;
      controller.abort();
    };
  }, [bboxKey, revision, online, tRef]);

  const reload = useCallback(() => setRevision((current) => current + 1), []);

  return { hazards, status, error, source, updatedAt, reload };
}
