import { useCallback, useEffect, useRef, useState } from 'react';
import { distanceMeters, type LatLon } from '../geo';

export interface TrackPoint extends LatLon {
  altitudeM: number | null;
  timestampMs: number;
  accuracyM: number | null;
  speedKmh: number | null;
}

export interface GeolocationTracker {
  tracking: boolean;
  points: TrackPoint[];
  latest: TrackPoint | null;
  error: string | null;
  sessionId: number;
  start: () => void;
  stop: () => void;
}

const GEOLOCATION_ERRORS: Record<number, string> = {
  1: 'Location permission was denied. Allow location access and try again.',
  2: 'Your position is currently unavailable. Move to an open area and try again.',
  3: 'Timed out while waiting for a GPS fix. Still trying…',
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
  const [tracking, setTracking] = useState(false);
  const [points, setPoints] = useState<TrackPoint[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [sessionId, setSessionId] = useState(0);
  const watchIdRef = useRef<number | null>(null);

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
      setError(
        GEOLOCATION_ERRORS[positionError.code] ??
          positionError.message ??
          'Could not read your position.',
      );
      if (positionError.code === positionError.PERMISSION_DENIED) {
        clearWatch();
        setTracking(false);
      }
    },
    [clearWatch],
  );

  const stop = useCallback(() => {
    clearWatch();
    setTracking(false);
  }, [clearWatch]);

  const start = useCallback(() => {
    if (!('geolocation' in navigator)) {
      setError('Geolocation is not supported by this browser.');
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
      setError('Could not start GPS tracking in this browser.');
    }
  }, [handleError, handlePosition]);

  useEffect(() => clearWatch, [clearWatch]);

  return {
    tracking,
    points,
    latest: points.length === 0 ? null : points[points.length - 1],
    error,
    sessionId,
    start,
    stop,
  };
}
