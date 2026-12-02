import { useEffect, useState } from 'react';
import { errorMessage, listTraffic, type TrafficIncident } from '../api';
import { formatBbox, type Bbox } from '../geo';
import { useI18n } from '../i18n/useI18n';
import { cacheTraffic, readCachedTraffic } from '../offline/trafficCache';
import { useLatest } from './useLatest';

export type TrafficStatus = 'idle' | 'loading' | 'ready' | 'error';
export type TrafficSource = 'live' | 'cached';

export interface TrafficState {
  incidents: TrafficIncident[];
  status: TrafficStatus;
  error: string | null;
  source: TrafficSource | null;
  updatedAt: number | null;
}

/** Traffic for the visible area, falling back to the last cached snapshot offline. */
export function useTraffic(bbox: Bbox | null, online: boolean): TrafficState {
  const { t } = useI18n();
  const tRef = useLatest(t);
  const [incidents, setIncidents] = useState<TrafficIncident[]>([]);
  const [status, setStatus] = useState<TrafficStatus>('idle');
  const [error, setError] = useState<string | null>(null);
  const [source, setSource] = useState<TrafficSource | null>(null);
  const [updatedAt, setUpdatedAt] = useState<number | null>(null);
  const bboxKey = bbox === null ? null : formatBbox(bbox);

  useEffect(() => {
    if (bboxKey === null) {
      return;
    }
    let active = true;

    if (!online) {
      const cached = readCachedTraffic(bboxKey);
      if (cached !== null) {
        setIncidents(cached.incidents);
        setSource('cached');
        setUpdatedAt(cached.updatedAt);
        setStatus('ready');
        setError(null);
      } else {
        setIncidents([]);
        setSource(null);
        setUpdatedAt(null);
        setStatus('error');
        setError(tRef.current('traffic.offlineNoCache'));
      }
      return () => {
        active = false;
      };
    }

    const controller = new AbortController();
    setStatus('loading');
    listTraffic(bboxKey, controller.signal)
      .then((next) => {
        if (!active) {
          return;
        }
        const cachedAt = cacheTraffic(bboxKey, next);
        setIncidents(next);
        setSource('live');
        setUpdatedAt(cachedAt);
        setStatus('ready');
        setError(null);
      })
      .catch((requestError: unknown) => {
        if (!active || controller.signal.aborted) {
          return;
        }
        const cached = readCachedTraffic(bboxKey);
        if (cached !== null) {
          setIncidents(cached.incidents);
          setSource('cached');
          setUpdatedAt(cached.updatedAt);
          setStatus('ready');
        } else {
          setStatus('error');
        }
        setError(errorMessage(requestError, tRef.current));
      });

    return () => {
      active = false;
      controller.abort();
    };
  }, [bboxKey, online, tRef]);

  return { incidents, status, error, source, updatedAt };
}
