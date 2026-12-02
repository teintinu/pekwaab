import { useCallback, useEffect, useRef, useState } from 'react';
import {
  errorMessage,
  estimateTrip,
  type TripEstimate,
  type TripPoint,
} from '../api';
import { useI18n } from '../i18n/useI18n';
import { loadCachedVehicleProfile } from '../offline/vehicleCache';
import { estimateEnergyLocal } from '../wasm';
import type { TrackPoint } from './useGeolocation';
import { useLatest } from './useLatest';

const ESTIMATE_INTERVAL_MS = 10_000;
const ESTIMATE_NEW_POINT_THRESHOLD = 5;
const ESTIMATE_WINDOW_POINTS = 120;

export type EstimateStatus = 'idle' | 'loading' | 'error';

export interface TripEstimateState {
  estimate: TripEstimate | null;
  status: EstimateStatus;
  error: string | null;
  updatedAt: number | null;
  /** Where the current number came from: the API or the on-device WASM domain. */
  source: 'api' | 'local' | null;
}

function toTripPoint(point: TrackPoint): TripPoint {
  return {
    lat: point.lat,
    lon: point.lon,
    altitude_m: point.altitudeM ?? 0,
    timestamp_ms: point.timestampMs,
  };
}

/**
 * Estimates come from the API. There is no TypeScript energy formula on purpose:
 *
 * When the API is unreachable, the same Rust domain compiled to WASM computes the estimate
 * on the device so the driver keeps the number without any duplicated formula.
 */
export function useTripEstimate(
  points: readonly TrackPoint[],
  tracking: boolean,
  sessionId: number,
): TripEstimateState {
  const { t } = useI18n();
  const tRef = useLatest(t);
  const [estimate, setEstimate] = useState<TripEstimate | null>(null);
  const [status, setStatus] = useState<EstimateStatus>('idle');
  const [error, setError] = useState<string | null>(null);
  const [updatedAt, setUpdatedAt] = useState<number | null>(null);
  const [source, setSource] = useState<'api' | 'local' | null>(null);

  const pointsRef = useRef(points);
  const abortRef = useRef<AbortController | null>(null);
  const lastSentCountRef = useRef(0);
  const activeSessionRef = useRef(sessionId);

  useEffect(() => {
    pointsRef.current = points;
  }, [points]);

  const send = useCallback(async () => {
    const current = pointsRef.current;
    if (current.length < 2) {
      return;
    }
    lastSentCountRef.current = current.length;
    abortRef.current?.abort();
    const controller = new AbortController();
    abortRef.current = controller;
    setStatus('loading');
    try {
      const next = await estimateTrip(
        current.slice(-ESTIMATE_WINDOW_POINTS).map(toTripPoint),
        controller.signal,
      );
      if (controller.signal.aborted) {
        return;
      }
      setEstimate(next);
      setUpdatedAt(Date.now());
      setError(null);
      setSource('api');
      setStatus('idle');
    } catch (requestError) {
      if (controller.signal.aborted) {
        return;
      }
      const cached = loadCachedVehicleProfile();
      if (cached !== null) {
        try {
          const local = await estimateEnergyLocal(
            cached.profile,
            current.slice(-ESTIMATE_WINDOW_POINTS).map(toTripPoint),
          );
          if (!controller.signal.aborted) {
            setEstimate(local);
            setUpdatedAt(Date.now());
            setSource('local');
            setError(null);
            setStatus('idle');
            return;
          }
        } catch {
          // Fall through to the API error; the UI will show it.
        }
      }
      setError(errorMessage(requestError, tRef.current));
      setStatus('error');
    }
  }, [tRef]);

  useEffect(() => {
    if (activeSessionRef.current === sessionId) {
      return;
    }
    activeSessionRef.current = sessionId;
    abortRef.current?.abort();
    abortRef.current = null;
    lastSentCountRef.current = 0;
    setEstimate(null);
    setUpdatedAt(null);
    setError(null);
    setStatus('idle');
  }, [sessionId]);

  const pointCount = points.length;

  useEffect(() => {
    if (!tracking) {
      return;
    }
    if (pointCount - lastSentCountRef.current >= ESTIMATE_NEW_POINT_THRESHOLD) {
      void send();
    }
  }, [pointCount, tracking, send]);

  useEffect(() => {
    if (!tracking) {
      return;
    }
    const interval = window.setInterval(() => {
      if (
        pointsRef.current.length >= 2 &&
        pointsRef.current.length !== lastSentCountRef.current
      ) {
        void send();
      }
    }, ESTIMATE_INTERVAL_MS);
    return () => window.clearInterval(interval);
  }, [tracking, send]);

  useEffect(() => () => abortRef.current?.abort(), []);

  return { estimate, status, error, updatedAt, source };
}
