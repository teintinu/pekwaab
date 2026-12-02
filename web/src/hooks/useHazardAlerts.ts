import { useEffect, useMemo, useRef, useState } from 'react';
import type { Hazard } from '../api';
import { HAZARD_META } from '../hazards';
import { useI18n } from '../i18n/useI18n';
import { evaluateHazardAlerts, type DrivingContext, type HazardAlert } from '../wasm';
import type { TrackPoint } from './useGeolocation';

const MUTED_KEY = 'pekwaab.alerts.muted';
const LOOKAHEAD_M = 800;
const MIN_HEADING_DISTANCE_M = 8;

function bearing(from: TrackPoint, to: TrackPoint): number {
  const lat1 = (from.lat * Math.PI) / 180;
  const lat2 = (to.lat * Math.PI) / 180;
  const dLon = ((to.lon - from.lon) * Math.PI) / 180;
  const y = Math.sin(dLon) * Math.cos(lat2);
  const x = Math.cos(lat1) * Math.sin(lat2) - Math.sin(lat1) * Math.cos(lat2) * Math.cos(dLon);
  return ((Math.atan2(y, x) * 180) / Math.PI + 360) % 360;
}

function distanceM(a: TrackPoint, b: TrackPoint): number {
  const r = 6_371_000;
  const dLat = ((b.lat - a.lat) * Math.PI) / 180;
  const dLon = ((b.lon - a.lon) * Math.PI) / 180;
  const h =
    Math.sin(dLat / 2) ** 2 +
    Math.cos((a.lat * Math.PI) / 180) * Math.cos((b.lat * Math.PI) / 180) * Math.sin(dLon / 2) ** 2;
  return 2 * r * Math.asin(Math.sqrt(h));
}

function headingFrom(points: readonly TrackPoint[]): number | null {
  for (let i = points.length - 1; i > 0; i -= 1) {
    const previous = points[i - 1];
    const current = points[i];
    if (distanceM(previous, current) >= MIN_HEADING_DISTANCE_M) {
      return bearing(previous, current);
    }
  }
  return null;
}

export interface HazardAlertState {
  alert: HazardAlert | null;
  muted: boolean;
  setMuted: (muted: boolean) => void;
}

/** Nearest hazard ahead, announced once by speech synthesis unless muted. */
export function useHazardAlerts(
  hazards: readonly Hazard[],
  points: readonly TrackPoint[],
  latest: TrackPoint | null,
  tracking: boolean,
): HazardAlertState {
  const { t, language, format } = useI18n();
  const [alert, setAlert] = useState<HazardAlert | null>(null);
  const [muted, setMutedState] = useState(() => window.localStorage.getItem(MUTED_KEY) === '1');
  const announced = useRef(new Set<string>());

  const context = useMemo<DrivingContext | null>(() => {
    if (latest === null) {
      return null;
    }
    return {
      position: {
        lat: latest.lat,
        lon: latest.lon,
        altitude_m: latest.altitudeM,
        timestamp_ms: latest.timestampMs,
      },
      heading_deg: headingFrom(points),
      speed_mps: latest.speedKmh === null ? null : latest.speedKmh / 3.6,
    };
  }, [latest, points]);

  useEffect(() => {
    if (!tracking || context === null || hazards.length === 0) {
      setAlert(null);
      return;
    }
    let active = true;
    evaluateHazardAlerts(context, hazards, LOOKAHEAD_M)
      .then((alerts) => {
        if (active) {
          setAlert(alerts[0] ?? null);
        }
      })
      .catch(() => {
        // The alert is best effort; the map still shows the hazards.
      });
    return () => {
      active = false;
    };
  }, [context, hazards, tracking]);

  const setMuted = (value: boolean) => {
    setMutedState(value);
    window.localStorage.setItem(MUTED_KEY, value ? '1' : '0');
    if (value) {
      window.speechSynthesis?.cancel();
    }
  };

  useEffect(() => {
    if (alert === null || muted || !tracking) {
      return;
    }
    if (announced.current.has(alert.hazard_id)) {
      return;
    }
    announced.current.add(alert.hazard_id);
    const meta = HAZARD_META[alert.kind as keyof typeof HAZARD_META];
    const text = t('alerts.ahead', {
      kind: t(meta.labelKey),
      distance: format.distance(alert.distance_m),
    });
    if ('speechSynthesis' in window) {
      window.speechSynthesis.cancel();
      const utterance = new SpeechSynthesisUtterance(text);
      utterance.lang = language;
      window.speechSynthesis.speak(utterance);
    }
  }, [alert, muted, tracking, t, language, format]);

  useEffect(() => {
    if (!tracking) {
      setAlert(null);
      announced.current.clear();
      window.speechSynthesis?.cancel();
    }
  }, [tracking]);

  return { alert, muted, setMuted };
}
