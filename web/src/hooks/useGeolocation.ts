import { useCallback, useEffect, useRef, useState } from 'react';
import { distanceMeters, type LatLon } from '../geo';
import type { SimpleKey } from '../i18n/en';
import { useI18n } from '../i18n/useI18n';
import { useLatest } from './useLatest';

export interface TrackPoint extends LatLon {
  altitudeM: number | null;
  timestampMs: number;
  accuracyM: number | null;
  speedKmh: number | null;
}

export type LocationPermission = PermissionState | 'unknown';

export interface GeolocationTracker {
  tracking: boolean;
  permission: LocationPermission;
  points: TrackPoint[];
  latest: TrackPoint | null;
  error: string | null;
  sessionId: number;
  start: () => void;
  stop: () => void;
}

const GEOLOCATION_ERRORS: Record<number, SimpleKey> = {
  1: 'geo.denied',
  2: 'geo.unavailable',
  3: 'geo.timeout',
};

function resolveSpeedKmh(
  coordinates: GeolocationCoordinates,
  previous: TrackPoint | undefined,
  timestampMs: number,
): number | null {
  if (coordinates.speed !== null && Number.isFinite(coordinates.speed) && coordinates.speed >= 0) {
    return coordinates.speed * 3.6;
  }
  if (previous === undefined) {
    return null;
  }
  const elapsedSeconds = (timestampMs - previous.timestampMs) / 1000;
  if (elapsedSeconds <= 0) {
    return null;
  }
  const meters = distanceMeters(previous, {
    lat: coordinates.latitude,
    lon: coordinates.longitude,
  });
  return (meters / elapsedSeconds) * 3.6;
}

export function useGeolocation(): GeolocationTracker {
  const { t } = useI18n();
  const tRef = useLatest(t);
  const [tracking, setTracking] = useState(false);
  const [points, setPoints] = useState<TrackPoint[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [sessionId, setSessionId] = useState(0);
  const [permission, setPermission] = useState<LocationPermission>('unknown');
  const watchIdRef = useRef<number | null>(null);

  useEffect(() => {
    if (!('permissions' in navigator)) {
      return;
    }
    let active = true;
    let status: PermissionStatus | null = null;
    navigator.permissions
      .query({ name: 'geolocation' })
      .then((result) => {
        if (!active) {
          return;
        }
        status = result;
        setPermission(result.state);
        result.onchange = () => setPermission(result.state);
      })
      .catch(() => undefined);
    return () => {
      active = false;
      if (status !== null) {
        status.onchange = null;
      }
    };
  }, []);

  const clearWatch = useCallback(() => {
    if (watchIdRef.current !== null) {
      navigator.geolocation.clearWatch(watchIdRef.current);
      watchIdRef.current = null;
    }
  }, []);

  const handlePosition = useCallback((position: GeolocationPosition) => {
    const timestampMs = position.timestamp;
    setError(null);
    setPoints((previous) => {
      const last = previous[previous.length - 1];
      if (last !== undefined && timestampMs <= last.timestampMs) {
        return previous;
      }
      const point: TrackPoint = {
        lat: position.coords.latitude,
        lon: position.coords.longitude,
        altitudeM: position.coords.altitude,
        timestampMs,
        accuracyM: position.coords.accuracy,
        speedKmh: resolveSpeedKmh(position.coords, last, timestampMs),
      };
      return [...previous, point];
    });
  }, []);

  const handleError = useCallback(
    (positionError: GeolocationPositionError) => {
      const key = GEOLOCATION_ERRORS[positionError.code];
      setError(
        key !== undefined
          ? tRef.current(key)
          : positionError.message !== ''
            ? positionError.message
            : tRef.current('geo.readFailed'),
      );
      if (positionError.code === positionError.PERMISSION_DENIED) {
        clearWatch();
        setTracking(false);
      }
    },
    [clearWatch, tRef],
  );

  const stop = useCallback(() => {
    clearWatch();
    setTracking(false);
  }, [clearWatch]);

  const start = useCallback(() => {
    if (!('geolocation' in navigator)) {
      setError(tRef.current('geo.unsupported'));
      return;
    }
    if (watchIdRef.current !== null) {
      return;
    }
    setError(null);
    setPoints([]);
    setSessionId((current) => current + 1);
    setTracking(true);
    try {
      watchIdRef.current = navigator.geolocation.watchPosition(handlePosition, handleError, {
        enableHighAccuracy: true,
        maximumAge: 2_000,
        timeout: 15_000,
      });
    } catch {
      setTracking(false);
      setError(tRef.current('geo.startFailed'));
    }
  }, [handleError, handlePosition, tRef]);

  useEffect(() => clearWatch, [clearWatch]);

  return {
    tracking,
    points,
    latest: points.length === 0 ? null : points[points.length - 1],
    error,
    permission,
    sessionId,
    start,
    stop,
  };
}
