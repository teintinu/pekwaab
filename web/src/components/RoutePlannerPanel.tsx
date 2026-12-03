import {
  ArrowDown,
  ArrowUp,
  BatteryCharging,
  CloudOff,
  Crosshair,
  LoaderCircle,
  Navigation,
  Route as RouteIcon,
  TriangleAlert,
  Wifi,
  X,
  Zap,
} from 'lucide-react';
import { useEffect, useRef, useState, type FormEvent } from 'react';
import { Bike, Car, ChevronDown, Footprints, Fuel, Plus } from 'lucide-react';
import {
  errorMessage,
  estimateTrip,
  forecastTrip,
  type TripForecast,
  getVehicle,
  getRouteSignals,
  planAlternatives,
  planCharging,
  planRoute,
  type Bookmark,
  type ChargingPlan,
  type Route,
  type UpcomingSignal,
  type TripEstimate,
  type TripPoint,
  type VehicleProfile,
} from '../api';
import { activeVehicle, selectVehicle, type Garage, type GarageVehicle } from '../garage';
import { convertBrl, loadMoney } from '../money';
import type { Formatters } from '../format';
import type { Translate } from '../i18n/en';
import { useI18n } from '../i18n/useI18n';
import type { TrackPoint } from '../hooks/useGeolocation';
import {
  clearCachedRoute,
  readCachedRoute,
  saveCachedRoute,
  type RoutePlan,
  type RouteSource,
} from '../offline/routeCache';
import {
  registerRoutePlan,
  removeRouteAssets,
  touchRouteUsage,
} from '../offline/assets';
import { routeDestinationLabel, routeLabel } from '../offline/assetLabels';
import { preloadRoute } from '../offline/preload';
import { loadCachedVehicleProfile } from '../offline/vehicleCache';
import {
  MAX_ROUTE_ESTIMATE_POINTS,
  routeAverageSpeedKmh,
  thinRouteGeometry,
} from '../routePlan';
import { Button, FIELD_CLASS, Panel } from './ui';
import { RouteSteps } from './RouteSteps';
import { UpcomingStops } from './UpcomingStops';

interface PointInput {
  lat: string;
  lon: string;
}

interface FieldErrors {
  originLat?: string;
  originLon?: string;
  destinationLat?: string;
  destinationLon?: string;
}

function coordinateError(
  raw: string,
  label: string,
  min: number,
  max: number,
  t: Translate,
): string | undefined {
  const trimmed = raw.trim();
  if (trimmed === '') {
    return t('route.error.required', { field: label });
  }
  const value = Number(trimmed);
  if (!Number.isFinite(value)) {
    return t('route.error.number', { field: label });
  }
  if (value < min || value > max) {
    return t('route.error.range', { field: label, min, max });
  }
  return undefined;
}

function parseCoordinate(raw: string): number {
  return Number(raw.trim());
}

function energyLabel(
  estimate: TripEstimate,
  t: Translate,
  format: Formatters,
): { primary: string; fuelNote: string | null } {
  if (estimate.energy_wh > 0) {
    return {
      primary: format.energyWh(estimate.energy_wh),
      fuelNote:
        estimate.fuel_liters === null
          ? null
          : t('tracker.fuelNote', { value: format.fuelLiters(estimate.fuel_liters) }),
    };
  }
  if (estimate.fuel_liters !== null) {
    return { primary: format.fuelLiters(estimate.fuel_liters), fuelNote: null };
  }
  return { primary: format.energyWh(0), fuelNote: null };
}

function chargingErrorMessage(error: unknown, t: Translate): string {
  const message = errorMessage(error, t);
  if (/electric vehicle/i.test(message)) {
    return t('route.chargingElectricOnly');
  }
  if (/vehicle not configured/i.test(message)) {
    return t('route.chargingProfile');
  }
  return message;
}

function estimateErrorMessage(error: unknown, t: Translate): string {
  const message = errorMessage(error, t);
  if (/vehicle not configured/i.test(message)) {
    return t('route.estimateProfile');
  }
  return message;
}

/**
 * The charging service reads the vehicle profile from the trips service itself. This local lookup is
 * only used to pass the current state of charge into the charging plan.
 */
async function loadVehicleProfile(signal: AbortSignal): Promise<VehicleProfile | null> {
  try {
    return await getVehicle(signal);
  } catch (error) {
    if (signal.aborted) {
      throw error;
    }
    return loadCachedVehicleProfile()?.profile ?? null;
  }
}

function FreshnessBadge({
  source,
  timestamp,
  compact = false,
}: {
  source: RouteSource;
  timestamp: number;
  compact?: boolean;
}) {
  const { t, format } = useI18n();
  const cached = source === 'cached';
  const Icon = cached ? CloudOff : Wifi;
  const label = cached
    ? t('route.cachedSaved', { time: format.dateTime(timestamp) })
    : t('route.liveFetched', { time: format.clockTime(timestamp) });
  return (
    <span
      title={label}
      aria-label={label}
      className={`inline-flex items-center gap-1 rounded-full px-1.5 py-0.5 text-[10px] font-semibold tracking-wide uppercase ${
        cached
          ? 'bg-amber-100 text-amber-900 dark:bg-amber-500/15 dark:text-amber-300'
          : 'bg-emerald-100 text-emerald-800 dark:bg-emerald-500/15 dark:text-emerald-300'
      }`}
    >
      <Icon className="size-3" aria-hidden="true" />
      {compact ? (cached ? t('common.cached') : t('common.live')) : label}
    </span>
  );
}

interface CoordinateInputProps {
  id: string;
  label: string;
  value: string;
  placeholder: string;
  min: number;
  max: number;
  disabled?: boolean;
  error?: string;
  onChange: (value: string) => void;
}

function CoordinateInput({
  id,
  label,
  value,
  placeholder,
  min,
  max,
  disabled = false,
  error,
  onChange,
}: CoordinateInputProps) {
  const errorId = `${id}-error`;
  return (
    <div className="space-y-1">
      <label
        htmlFor={id}
        className="text-[10px] font-medium text-slate-600 dark:text-slate-300"
      >
        {label}
      </label>
      <input
        id={id}
        type="number"
        inputMode="decimal"
        step="any"
        min={min}
        max={max}
        placeholder={placeholder}
        value={value}
        disabled={disabled}
        onChange={(event) => onChange(event.target.value)}
        aria-invalid={error !== undefined}
        aria-describedby={error !== undefined ? errorId : undefined}
        className={FIELD_CLASS}
      />
      {error !== undefined && (
        <p id={errorId} className="text-[10px] font-medium text-rose-700 dark:text-rose-400">
          {error}
        </p>
      )}
    </div>
  );
}

function RouteStat({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-xl bg-slate-100 px-2.5 py-2 dark:bg-slate-950/60">
      <dt className="text-[11px] font-medium tracking-wide text-slate-500 uppercase dark:text-slate-400">
        {label}
      </dt>
      <dd className="mt-0.5 text-sm font-semibold whitespace-nowrap tabular-nums text-slate-900 dark:text-slate-50">
        {value}
      </dd>
    </div>
  );
}


function pointAlongRoute(route: Route, distance: number): { lat: number; lon: number } | null {
  let remaining = distance;
  for (let index = 0; index + 1 < route.geometry.length; index += 1) {
    const a = route.geometry[index];
    const b = route.geometry[index + 1];
    const segment = haversineMeters(a, b);
    if (segment <= 0) continue;
    if (remaining <= segment) {
      const t = remaining / segment;
      return { lat: a.lat + (b.lat - a.lat) * t, lon: a.lon + (b.lon - a.lon) * t };
    }
    remaining -= segment;
  }
  const last = route.geometry[route.geometry.length - 1];
  return last ? { lat: last.lat, lon: last.lon } : null;
}


function stopDistanceAlongRoute(route: Route, lat: number, lon: number): number | null {
  let covered = 0;
  let best: { distance: number; offset: number } | null = null;
  for (let index = 0; index + 1 < route.geometry.length; index += 1) {
    const a = route.geometry[index];
    const b = route.geometry[index + 1];
    const segment = haversineMeters(a, b);
    const scale = 111_320 * Math.cos((lat * Math.PI) / 180);
    const ax = (a.lon - lon) * scale;
    const ay = (a.lat - lat) * 110_540;
    const bx = (b.lon - lon) * scale;
    const by = (b.lat - lat) * 110_540;
    const dx = bx - ax;
    const dy = by - ay;
    const length = dx * dx + dy * dy;
    const t = length === 0 ? 0 : Math.max(0, Math.min(1, -(ax * dx + ay * dy) / length));
    const offset = Math.hypot(ax + t * dx, ay + t * dy);
    if (best === null || offset < best.offset) {
      best = { distance: covered + segment * t, offset };
    }
    covered += segment;
  }
  return best === null || best.offset > 100 ? null : best.distance;
}

function haversineMeters(a: { lat: number; lon: number }, b: { lat: number; lon: number }): number {
  const radius = 6_371_000;
  const dLat = ((b.lat - a.lat) * Math.PI) / 180;
  const dLon = ((b.lon - a.lon) * Math.PI) / 180;
  const lat1 = (a.lat * Math.PI) / 180;
  const lat2 = (b.lat * Math.PI) / 180;
  const h = Math.sin(dLat / 2) ** 2 + Math.cos(lat1) * Math.cos(lat2) * Math.sin(dLon / 2) ** 2;
  return 2 * radius * Math.asin(Math.sqrt(h));
}

interface RoutePlannerPanelProps {
  online: boolean;
  tracking: boolean;
  latest: TrackPoint | null;
  bookmarks?: readonly Bookmark[];
  travelMode?: 'car' | 'walk' | 'bike';
  onTravelModeChange?: (mode: 'car' | 'walk' | 'bike') => void;
  garage?: Garage;
  onGarageChange?: (garage: Garage) => void;
  onAddVehicle?: () => void;
  cacheEpoch: number;
  onRouteChange: (route: Route | null) => void;
  onDetour?: (route: Route) => void;
  onSimulatedPoint?: (point: TrackPoint | null) => void;
}

export function RoutePlannerPanel({
  online,
  tracking,
  latest,
  bookmarks = [],
  travelMode = 'car',
  onTravelModeChange,
  garage,
  onGarageChange,
  onAddVehicle,
  cacheEpoch,
  onRouteChange,
  onDetour,
  onSimulatedPoint,
}: RoutePlannerPanelProps) {
  const { t, format } = useI18n();
  const [origin, setOrigin] = useState<PointInput>({ lat: '', lon: '' });
  const [destination, setDestination] = useState<PointInput>({ lat: '', lon: '' });
  const [placeQuery, setPlaceQuery] = useState('');
  const [originQuery, setOriginQuery] = useState('');
  const [originResults, setOriginResults] = useState<Array<{ display_name: string; lat: string; lon: string }>>([]);
  const [originError, setOriginError] = useState<string | null>(null);
  const [routeOptions, setRouteOptions] = useState({ highways: true, tolls: true, ferries: true });
  const [forecast, setForecast] = useState<TripForecast | null>(null);
  const [geoResults, setGeoResults] = useState<Array<{ display_name: string; lat: string; lon: string }>>([]);
  const [geoBusy, setGeoBusy] = useState(false);
  const [stops, setStops] = useState<Array<{ id: string; label: string; lat: number; lon: number }>>([]);
  const [selectedPlace, setSelectedPlace] = useState<{ label: string; lat: number; lon: number } | null>(null);
  const [vehicleMenuOpen, setVehicleMenuOpen] = useState(false);
  const [alternatives, setAlternatives] = useState<Route[]>([]);
  const [signals, setSignals] = useState<UpcomingSignal[]>([]);
  const formRef = useRef<HTMLFormElement>(null);
  const isAlpha = window.location.hostname.startsWith('alpha.');
  const [simulator, setSimulator] = useState(false);
  const [simulatorSpeed, setSimulatorSpeed] = useState(50);
  const simulatorProgress = useRef(0);
  const maxSimulatorSpeed = travelMode === 'walk' ? 6 : travelMode === 'bike' ? 30 : 120;
  const stopSpeedThreshold = travelMode === 'walk' ? 0.8 : travelMode === 'bike' ? 1.5 : 3;
  const reachedStops = useRef<Set<number>>(new Set());
  const latestRef = useRef(latest);
  latestRef.current = latest;
  const stopsRef = useRef(stops);
  stopsRef.current = stops;
  const destinationRef = useRef(destination);
  destinationRef.current = destination;
  const [errors, setErrors] = useState<FieldErrors>({});
  const [status, setStatus] = useState<'idle' | 'loading'>('idle');
  const [routeError, setRouteError] = useState<string | null>(null);
  const [result, setResult] = useState<RoutePlan | null>(null);
  const resultRef = useRef(result);
  resultRef.current = result;
  const [source, setSource] = useState<RouteSource | null>(null);

  const abortRef = useRef<AbortController | null>(null);
  const cacheLoadedRef = useRef(false);
  const cacheEpochRef = useRef(cacheEpoch);
  const onlineRef = useRef(online);

  useEffect(() => {
    if (cacheLoadedRef.current) {
      return;
    }
    cacheLoadedRef.current = true;
    const cached = readCachedRoute();
    if (cached === null) {
      return;
    }
    setResult(cached);
    setSource('cached');
    const first = cached.route.geometry[0];
    const last = cached.route.geometry[cached.route.geometry.length - 1];
    setOrigin({ lat: first.lat.toFixed(6), lon: first.lon.toFixed(6) });
    setDestination({ lat: last.lat.toFixed(6), lon: last.lon.toFixed(6) });
    onRouteChange(cached.route);
    touchRouteUsage();
    // Backfills plans saved before the library existed.
    void registerRoutePlan(cached, {
      label: routeLabel(cached, format, t),
      destinationLabel: routeDestinationLabel(cached, format),
    }).catch(() => undefined);
  }, [format, onRouteChange, t]);

  useEffect(() => {
    if (!tracking || latest === null) {
      return;
    }
    setOrigin({ lat: latest.lat.toFixed(6), lon: latest.lon.toFixed(6) });
  }, [tracking, latest]);

  useEffect(() => {
    const wasOnline = onlineRef.current;
    onlineRef.current = online;
    if (!wasOnline || online) {
      return;
    }
    const cached = readCachedRoute();
    if (cached === null) {
      return;
    }
    setResult(cached);
    setSource('cached');
    onRouteChange(cached.route);
    touchRouteUsage();
  }, [online, onRouteChange]);

  useEffect(() => {
    if (cacheEpochRef.current === cacheEpoch) {
      return;
    }
    cacheEpochRef.current = cacheEpoch;
    abortRef.current?.abort();
    abortRef.current = null;
    setResult(null);
    setSource(null);
    setRouteError(null);
    setStatus('idle');
    onRouteChange(null);
  }, [cacheEpoch, onRouteChange]);

  useEffect(() => {
    if (result === null) {
      setForecast(null);
      return;
    }
    const controller = new AbortController();
    forecastTrip(result.route.distance_m, result.route.duration_s, 'BR', result.route.geometry[0]?.lat, result.route.geometry[0]?.lon, controller.signal)
      .then((next) => { if (!controller.signal.aborted) setForecast(next); })
      .catch(() => undefined);
    return () => controller.abort();
  }, [result]);

  useEffect(() => () => abortRef.current?.abort(), []);

  const clearFieldError = (field: keyof FieldErrors) => {
    setErrors((current) => ({ ...current, [field]: undefined }));
  };

  const useCurrentLocation = () => {
    if (simulator) {
      setOriginError('Selecione a origem manualmente no simulador.');
      return;
    }
    const applyFix = (lat: number, lon: number) => {
      setOrigin({ lat: lat.toFixed(6), lon: lon.toFixed(6) });
      setOriginError(null);
      setErrors((current) => ({ ...current, originLat: undefined, originLon: undefined }));
    };
    if (latest !== null) {
      applyFix(latest.lat, latest.lon);
      return;
    }
    if (!navigator.geolocation) {
      setOriginError('Este dispositivo não oferece GPS.');
      return;
    }
    navigator.geolocation.getCurrentPosition(
      (position) => applyFix(position.coords.latitude, position.coords.longitude),
      () => setOriginError('Permissão de localização negada. Autorize o GPS ou informe a origem.'),
      { enableHighAccuracy: true, timeout: 10_000 },
    );
  };

  const chooseOrigin = (lat: number, lon: number, label: string) => {
    setOrigin({ lat: String(lat), lon: String(lon) });
    setOriginQuery(label);
    setOriginResults([]);
    setOriginError(null);
    setErrors((current) => ({ ...current, originLat: undefined, originLon: undefined }));
  };

  const validate = (): { from: TripPoint; to: TripPoint } | null => {
    const next: FieldErrors = {
      originLat: coordinateError(origin.lat, t('route.field.originLat'), -90, 90, t),
      originLon: coordinateError(origin.lon, t('route.field.originLon'), -180, 180, t),
      destinationLat: coordinateError(
        destination.lat,
        t('route.field.destinationLat'),
        -90,
        90,
        t,
      ),
      destinationLon: coordinateError(
        destination.lon,
        t('route.field.destinationLon'),
        -180,
        180,
        t,
      ),
    };
    setErrors(next);
    if (
      next.originLat !== undefined ||
      next.originLon !== undefined ||
      next.destinationLat !== undefined ||
      next.destinationLon !== undefined
    ) {
      return null;
    }
    return {
      from: {
        lat: parseCoordinate(origin.lat),
        lon: parseCoordinate(origin.lon),
        timestamp_ms: Date.now(),
      },
      to: {
        lat: parseCoordinate(destination.lat),
        lon: parseCoordinate(destination.lon),
        timestamp_ms: Date.now() + 1_000,
      },
    };
  };

  useEffect(() => {
    const query = originQuery.trim();
    if (query.length < 3) {
      setOriginResults([]);
      return;
    }
    const controller = new AbortController();
    const timer = window.setTimeout(() => {
      fetch(
        `https://nominatim.openstreetmap.org/search?format=jsonv2&limit=5&accept-language=${encodeURIComponent(navigator.language)}&q=${encodeURIComponent(query)}`,
        { signal: controller.signal, headers: { Accept: 'application/json' } },
      )
        .then((response) => (response.ok ? response.json() : []))
        .then((items: Array<{ display_name: string; lat: string; lon: string }>) => {
          if (!controller.signal.aborted) setOriginResults(items);
        })
        .catch(() => undefined);
    }, 450);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [originQuery]);

  useEffect(() => {
    const query = placeQuery.trim();
    if (query.length < 3) {
      setGeoResults([]);
      return;
    }
    const controller = new AbortController();
    const timer = window.setTimeout(() => {
      setGeoBusy(true);
      fetch(
        `https://nominatim.openstreetmap.org/search?format=jsonv2&limit=5&accept-language=${encodeURIComponent(navigator.language)}&q=${encodeURIComponent(query)}`,
        { signal: controller.signal, headers: { Accept: 'application/json' } },
      )
        .then((response) => (response.ok ? response.json() : []))
        .then((items: Array<{ display_name: string; lat: string; lon: string }>) => {
          if (!controller.signal.aborted) setGeoResults(items);
        })
        .catch(() => undefined)
        .finally(() => {
          if (!controller.signal.aborted) setGeoBusy(false);
        });
    }, 450);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [placeQuery]);

  const choosePlace = (lat: number, lon: number, label: string) => {
    setDestination({ lat: String(lat), lon: String(lon) });
    setPlaceQuery(label);
    setGeoResults([]);
    setSelectedPlace({ label, lat, lon });
    clearFieldError('destinationLat');
    clearFieldError('destinationLon');
  };

  useEffect(() => {
    if (!online || !tracking || result === null) {
      return;
    }
    const seconds =
      result.route.duration_s >= 600 && result.route.duration_s <= 1800
        ? 180
        : 3 * 60 * 60;
    const timer = window.setInterval(() => {
      if ((latestRef.current?.speedKmh ?? 0) < stopSpeedThreshold) return;
      formRef.current?.requestSubmit();
    }, seconds * 1000);
    return () => window.clearInterval(timer);
  }, [online, tracking, result]);


  useEffect(() => {
    if (!online || !tracking) return;
    const timer = window.setInterval(() => {
      const current = latestRef.current;
      const plan = resultRef.current;
      if (current === null || plan === null) return;
      if ((current.speedKmh ?? 0) < stopSpeedThreshold) return;
      if (distanceToRouteMeters(current, plan.route) < 150) return;
      const next = stopsRef.current[0];
      const lat = next?.lat ?? Number(destinationRef.current.lat);
      const lon = next?.lon ?? Number(destinationRef.current.lon);
      if (!Number.isFinite(lat) || !Number.isFinite(lon)) return;
      void planRoute([
        { lat: current.lat, lon: current.lon, timestamp_ms: Date.now() },
        { lat, lon, timestamp_ms: Date.now() + 1000 },
      ])
        .then((leg) => onDetour?.(leg))
        .catch(() => undefined);
    }, 15_000);
    return () => window.clearInterval(timer);
  }, [online, tracking, onDetour, planRoute]);

  function distanceToRouteMeters(point: { lat: number; lon: number }, route: Route): number {
    let best = Infinity;
    for (let index = 0; index + 1 < route.geometry.length; index += 1) {
      const a = route.geometry[index];
      const b = route.geometry[index + 1];
      const scale = 111_320 * Math.cos((point.lat * Math.PI) / 180);
      const ax = (a.lon - point.lon) * scale;
      const ay = (a.lat - point.lat) * 110_540;
      const bx = (b.lon - point.lon) * scale;
      const by = (b.lat - point.lat) * 110_540;
      const dx = bx - ax;
      const dy = by - ay;
      const length = dx * dx + dy * dy;
      const t = length === 0 ? 0 : Math.max(0, Math.min(1, -(ax * dx + ay * dy) / length));
      best = Math.min(best, Math.hypot(ax + t * dx, ay + t * dy));
    }
    return best;
  }

  useEffect(() => {
    if (!simulator || result === null) {
      onSimulatedPoint?.(null);
      return;
    }
    const total = result.route.distance_m;
    simulatorProgress.current = 0;
    reachedStops.current = new Set();
    const timer = window.setInterval(() => {
      simulatorProgress.current = Math.min(
        total,
        simulatorProgress.current + (simulatorSpeed * 1000) / 3600,
      );
      let atEnd = simulatorProgress.current >= total;
      let atStop = false;
      for (let index = 0; index < stops.length; index += 1) {
        if (reachedStops.current.has(index)) continue;
        const stop = stops[index];
        const distance = stopDistanceAlongRoute(result.route, stop.lat, stop.lon);
        if (distance !== null && simulatorProgress.current >= distance) {
          simulatorProgress.current = distance;
          atStop = true;
          reachedStops.current.add(index);
          break;
        }
      }
      if (atStop) atEnd = false;
      const point = pointAlongRoute(result.route, simulatorProgress.current);
      if (point !== null) {
        onSimulatedPoint?.({
          ...point,
          accuracyM: 5,
          altitudeM: null,
          speedKmh: atEnd || atStop ? 0 : simulatorSpeed,
          timestampMs: Date.now(),
        });
      }
      if (atEnd || atStop) setSimulatorSpeed(0);
    }, 1000);
    return () => window.clearInterval(timer);
  }, [simulator, simulatorSpeed, result, onSimulatedPoint]);


  const advanceSimulator = (seconds: number) => {
    if (result === null || simulatorSpeed === 0) return;
    const total = result.route.distance_m;
    let progress = simulatorProgress.current;
    let speed = simulatorSpeed;
    let wait = 0;
    let cap = simulatorSpeed;
    let capUntil = 0;
    let elapsed = 0;
    let stopIndex: number | null = null;

    while (elapsed < seconds && progress < total) {
      if (wait > 0) {
        wait -= 1;
        elapsed += 1;
        speed = 0;
        continue;
      }
      if (capUntil > 0 && elapsed >= capUntil) {
        cap = simulatorSpeed;
        capUntil = 0;
      }
      const controlIndex = Math.floor(Math.max(0, progress - 40_000) / 45_000);
      const controlAt = 40_000 + controlIndex * 45_000;
      const type = ['bump', 'signal', 'radar'][controlIndex % 3] as 'bump' | 'signal' | 'radar';
      if (controlAt > progress && controlAt - progress <= Math.max(100, (speed * 1000) / 3600)) {
        if (type === 'signal') {
          wait = 20;
          speed = 0;
          continue;
        }
        cap = type === 'bump' ? 30 : 80;
        capUntil = elapsed + 12;
      }
      const goal = Math.min(simulatorSpeed, cap);
      speed = speed < goal ? Math.min(goal, speed + 3 * 3.6) : Math.max(goal, speed - 5 * 3.6);
      progress = Math.min(total, progress + (speed * 1000) / 3600);
      for (let index = 0; index < stops.length; index += 1) {
        if (reachedStops.current.has(index)) continue;
        const stop = stops[index];
        const distance = stopDistanceAlongRoute(result.route, stop.lat, stop.lon);
        if (distance !== null && progress >= distance) {
          progress = distance;
          stopIndex = index;
          break;
        }
      }
      elapsed += 1;
      if (stopIndex !== null) break;
    }

    simulatorProgress.current = progress;
    const atEnd = progress >= total;
    const point = pointAlongRoute(result.route, progress);
    if (point !== null) {
      onSimulatedPoint?.({
        ...point,
        accuracyM: 5,
        altitudeM: null,
        speedKmh: atEnd || stopIndex !== null ? 0 : speed,
        timestampMs: Date.now(),
      });
    }
    if (stopIndex !== null) {
      reachedStops.current.add(stopIndex);
      setSimulatorSpeed(0);
    } else if (atEnd) {
      setSimulatorSpeed(0);
    }
  };
  const handlePlan = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!online || status === 'loading' || (tracking && latest === null)) {
      return;
    }
    const waypoints = validate();
    if (waypoints === null) {
      return;
    }

    abortRef.current?.abort();
    const controller = new AbortController();
    abortRef.current = controller;
    setStatus('loading');
    setRouteError(null);

    try {
      const stopPoints = stops.map((stop, index) => ({
        lat: stop.lat,
        lon: stop.lon,
        timestamp_ms: Date.now() + 1_000 * (index + 1),
      }));
      const allWaypoints = [waypoints.from, ...stopPoints, waypoints.to];
      const route = await planRoute(allWaypoints, controller.signal);
      if (controller.signal.aborted) {
        return;
      }
      void getRouteSignals(allWaypoints, controller.signal)
        .then((next) => {
          if (!controller.signal.aborted) setSignals(next);
        })
        .catch(() => undefined);
      void planAlternatives(allWaypoints, controller.signal)
        .then((candidates) => {
          if (!controller.signal.aborted) setAlternatives(candidates.slice(0, 3));
        })
        .catch(() => undefined);

      const routePoints = thinRouteGeometry(
        route.geometry,
        MAX_ROUTE_ESTIMATE_POINTS,
      );
      let estimate: TripEstimate | null = null;
      let estimateError: string | null = null;
      if (routePoints.length < 2) {
        estimateError = t('route.tooShort');
      } else {
        try {
          estimate = await estimateTrip(routePoints, controller.signal);
        } catch (error) {
          if (controller.signal.aborted) {
            return;
          }
          estimateError = estimateErrorMessage(error, t);
        }
      }
      if (controller.signal.aborted) {
        return;
      }

      let charging: ChargingPlan | null = null;
      let chargingError: string | null = null;
      if (estimate !== null && routePoints.length >= 2) {
        let profile: VehicleProfile | null = null;
        try {
          profile = await loadVehicleProfile(controller.signal);
        } catch {
          if (controller.signal.aborted) {
            return;
          }
          profile = null;
        }
        if (controller.signal.aborted) {
          return;
        }
        try {
          charging = await planCharging(routePoints, {
            startSocPercent: profile?.battery_soc_percent ?? null,
            signal: controller.signal,
          });
        } catch (error) {
          if (controller.signal.aborted) {
            return;
          }
          chargingError = chargingErrorMessage(error, t);
        }
      }
      if (controller.signal.aborted) {
        return;
      }

      const saved = saveCachedRoute({
        route,
        estimate,
        estimateError,
        charging,
        chargingError,
        socAfterPercent: estimate?.soc_after_percent ?? null,
      });
      setResult(saved);
      setSource('live');
      onRouteChange(route);

      // Keep the offline library in sync with the saved plan; registration is best-effort.
      void registerRoutePlan(saved, {
        label: routeLabel(saved, format, t),
        destinationLabel: routeDestinationLabel(saved, format),
      })
        .then(() => touchRouteUsage())
        .catch(() => undefined);

      // Cache hazards and traffic around the planned route for offline use; best-effort.
      void preloadRoute(
        route.geometry.map((point) => ({
          lat: point.lat,
          lon: point.lon,
          altitudeM: point.altitude_m ?? null,
          timestampMs: point.timestamp_ms,
          accuracyM: null,
          speedKmh: null,
        })),
      );
    } catch (error) {
      if (controller.signal.aborted) {
        return;
      }
      const cached = readCachedRoute();
      setRouteError(
        cached === null
          ? errorMessage(error, t)
          : `${errorMessage(error, t)} ${t('route.showingCachedSuffix', {
              time: format.dateTime(cached.savedAt),
            })}`,
      );
      if (cached !== null) {
        setResult(cached);
        setSource('cached');
        onRouteChange(cached.route);
      } else {
        setResult(null);
        setSource(null);
        onRouteChange(null);
      }
    } finally {
      if (!controller.signal.aborted) {
        setStatus('idle');
      }
    }
  };

  const pickVehicle = (vehicle: GarageVehicle) => {
    onGarageChange?.(selectVehicle(garage ?? { activeId: null, vehicles: [] }, vehicle.id));
    onTravelModeChange?.('car');
    setVehicleMenuOpen(false);
  };

  const chooseTravelMode = (mode: 'walk' | 'bike') => {
    onTravelModeChange?.(mode);
    setVehicleMenuOpen(false);
  };

  const handleClear = () => {
    abortRef.current?.abort();
    abortRef.current = null;
    clearCachedRoute();
    removeRouteAssets();
    setResult(null);
    setSource(null);
    setRouteError(null);
    setStatus('idle');
    onRouteChange(null);
  };

  const loading = status === 'loading';
  const originFixed = tracking && latest !== null;
  const planDisabled = loading || !online || (tracking && latest === null);
  const averageSpeed =
    result === null
      ? null
      : routeAverageSpeedKmh(result.route.distance_m, result.route.duration_s);
  const hasAltitude =
    result !== null &&
    result.route.geometry.some((point) => typeof point.altitude_m === 'number');
  const energy =
    result?.estimate === null || result === null
      ? null
      : energyLabel(result.estimate, t, format);
  const charging = result?.charging ?? null;

  return (
    <Panel
      title={t('route.panel')}
      icon={RouteIcon}
      action={
        result !== null && source !== null ? (
          <FreshnessBadge source={source} timestamp={result.savedAt} compact />
        ) : undefined
      }
    >
      <div className="relative mb-3">
        <button
          type="button"
          onClick={() => setVehicleMenuOpen((value) => !value)}
          className="flex w-full items-center gap-2 rounded-xl border border-slate-200 bg-white px-2.5 py-2 text-left text-xs font-medium text-slate-700 shadow-sm dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
        >
          {travelMode === 'walk' ? <Footprints className="size-4" /> : travelMode === 'bike' ? <Bike className="size-4" /> : activeVehicle(garage ?? { activeId: null, vehicles: [] }) ? (
            <>
              <span className="size-2 rounded-full" style={{ backgroundColor: activeVehicle(garage ?? { activeId: null, vehicles: [] })?.color ?? '#0f766e' }} />
              {activeVehicle(garage ?? { activeId: null, vehicles: [] })?.kind === 'electric' ? <Zap className="size-4" /> : activeVehicle(garage ?? { activeId: null, vehicles: [] })?.kind === 'combustion' ? <Fuel className="size-4" /> : <Car className="size-4" />}
            </>
          ) : <Car className="size-4" />}
          <span className="truncate">{travelMode === 'walk' ? 'A pé' : travelMode === 'bike' ? 'Bicicleta' : activeVehicle(garage ?? { activeId: null, vehicles: [] })?.label ?? 'Adicionar veículo'}</span>
          <ChevronDown className="ml-auto size-3.5" />
        </button>
        {vehicleMenuOpen && (
          <div className="absolute z-30 mt-1 w-full rounded-xl border border-slate-200 bg-white p-1.5 shadow-lg dark:border-slate-700 dark:bg-slate-900">
            {(garage?.vehicles ?? []).map((vehicle) => (
              <button key={vehicle.id} type="button" onClick={() => pickVehicle(vehicle)} className="flex w-full items-center gap-2 rounded-lg px-2 py-1.5 text-left text-xs hover:bg-slate-100 dark:hover:bg-slate-800">
                <span className="size-2 rounded-full" style={{ backgroundColor: vehicle.color ?? '#0f766e' }} />
                {vehicle.kind === 'electric' ? <Zap className="size-4" /> : vehicle.kind === 'combustion' ? <Fuel className="size-4" /> : <Car className="size-4" />}
                <span className="truncate">{vehicle.label}</span>
              </button>
            ))}
            <button type="button" onClick={() => chooseTravelMode('walk')} className="flex w-full items-center gap-2 rounded-lg px-2 py-1.5 text-left text-xs hover:bg-slate-100 dark:hover:bg-slate-800"><Footprints className="size-4" /> A pé</button>
            <button type="button" onClick={() => chooseTravelMode('bike')} className="flex w-full items-center gap-2 rounded-lg px-2 py-1.5 text-left text-xs hover:bg-slate-100 dark:hover:bg-slate-800"><Bike className="size-4" /> Bicicleta</button>
            <button type="button" onClick={() => { setVehicleMenuOpen(false); onAddVehicle?.(); }} className="mt-1 flex w-full items-center gap-2 rounded-lg border-t border-slate-200 px-2 py-1.5 text-left text-xs font-medium text-emerald-700 dark:border-slate-700 dark:text-emerald-400"><Plus className="size-4" /> Adicionar veículo</button>
          </div>
        )}
      </div>
      <form ref={formRef} onSubmit={handlePlan} noValidate className="space-y-3" aria-busy={loading}>
        <div role="group" aria-labelledby="route-origin-label" className="space-y-2">
          <div className="flex items-center justify-between gap-2">
            <p
              id="route-origin-label"
              className="text-[11px] font-semibold tracking-wider text-slate-500 uppercase dark:text-slate-400"
            >
              {t('route.origin')}
            </p>
            <Button
              size="sm"
              variant="ghost"
              onClick={useCurrentLocation}
              aria-label={t('route.useCurrentLocationAria')}
            >
              <Crosshair className="size-3.5" aria-hidden="true" />
              {t('route.useCurrentLocation')}
            </Button>
          </div>
          <div className="relative">
            <input
              type="search"
              value={originQuery}
              onChange={(event) => setOriginQuery(event.target.value)}
              placeholder={t('route.originPlaceholder')}
              className={FIELD_CLASS}
            />
            {originResults.length > 0 && (
              <div className="absolute z-20 mt-1 max-h-60 w-full overflow-y-auto rounded-xl border border-slate-200 bg-white p-1 shadow-lg dark:border-slate-700 dark:bg-slate-900">
                {originResults.map((item) => (
                  <button key={`${item.lat},${item.lon}`} type="button" onClick={() => chooseOrigin(Number(item.lat), Number(item.lon), item.display_name)} className="block w-full truncate rounded-lg px-2 py-1.5 text-left text-xs hover:bg-slate-100 dark:hover:bg-slate-800">
                    {item.display_name}
                  </button>
                ))}
              </div>
            )}
          </div>
          {originError !== null && <p className="text-[11px] text-rose-700 dark:text-rose-400">{originError}</p>}
          <div className="grid grid-cols-2 gap-2">
            <CoordinateInput
              id="route-origin-lat"
              label={t('route.latitude')}
              value={origin.lat}
              placeholder="-23.5505"
              min={-90}
              max={90}
              disabled={originFixed}
              error={errors.originLat}
              onChange={(value) => {
                setOrigin((current) => ({ ...current, lat: value }));
                clearFieldError('originLat');
              }}
            />
            <CoordinateInput
              id="route-origin-lon"
              label={t('route.longitude')}
              value={origin.lon}
              placeholder="-46.6333"
              min={-180}
              max={180}
              disabled={originFixed}
              error={errors.originLon}
              onChange={(value) => {
                setOrigin((current) => ({ ...current, lon: value }));
                clearFieldError('originLon');
              }}
            />
          </div>
          <p className="text-[11px] leading-snug text-slate-500 dark:text-slate-400">
            {tracking
              ? latest === null
                ? t('route.waitingOrigin')
                : t('route.usingFix', { time: format.clockTime(latest.timestampMs) })
              : latest === null
                ? t('route.typeOrigin')
                : t('route.typeOriginOrFix', {
                    time: format.clockTime(latest.timestampMs),
                  })}
          </p>
        </div>

        <div role="group" aria-labelledby="route-destination-label" className="space-y-2">
          <p
            id="route-destination-label"
            className="text-[11px] font-semibold tracking-wider text-slate-500 uppercase dark:text-slate-400"
          >
            {t('route.destination')}
          </p>
          <div className="relative">
            <label htmlFor="route-destination-search" className="sr-only">{t('search.label')}</label>
            <input
              id="route-destination-search"
              type="search"
              value={placeQuery}
              onChange={(event) => setPlaceQuery(event.target.value)}
              placeholder={t('route.destinationPlaceholder')}
              className={FIELD_CLASS}
            />
            {(geoBusy || geoResults.length > 0 || (placeQuery.trim().length > 0 && bookmarks.some((bookmark) => bookmark.name.toLowerCase().includes(placeQuery.trim().toLowerCase())))) && (
              <div className="absolute z-20 mt-1 max-h-60 w-full overflow-y-auto rounded-xl border border-slate-200 bg-white p-1 shadow-lg dark:border-slate-700 dark:bg-slate-900">
                {bookmarks
                  .filter((bookmark) => placeQuery.trim().length > 0 && bookmark.name.toLowerCase().includes(placeQuery.trim().toLowerCase()))
                  .slice(0, 3)
                  .map((bookmark) => (
                    <button key={`saved-${bookmark.id}`} type="button" onClick={() => choosePlace(bookmark.lat, bookmark.lon, bookmark.name)} className="flex w-full items-center gap-2 rounded-lg px-2 py-1.5 text-left text-xs hover:bg-slate-100 dark:hover:bg-slate-800">
                      <span className="truncate">{bookmark.name}</span>
                      <span className="ml-auto text-[10px] text-slate-400">saved</span>
                    </button>
                  ))}
                {geoResults.map((item) => (
                  <button key={`${item.lat},${item.lon}`} type="button" onClick={() => choosePlace(Number(item.lat), Number(item.lon), item.display_name)} className="block w-full truncate rounded-lg px-2 py-1.5 text-left text-xs hover:bg-slate-100 dark:hover:bg-slate-800">
                    {item.display_name}
                  </button>
                ))}
                {geoBusy && <p className="px-2 py-1 text-[10px] text-slate-400">…</p>}
              </div>
            )}
          </div>
          <details className="text-[11px] text-slate-500 dark:text-slate-400">
            <summary className="cursor-pointer select-none">Latitude / Longitude</summary>
          <div className="mt-2 grid grid-cols-2 gap-2">
            <CoordinateInput
              id="route-destination-lat"
              label={t('route.latitude')}
              value={destination.lat}
              placeholder="-23.4000"
              min={-90}
              max={90}
              error={errors.destinationLat}
              onChange={(value) => {
                setDestination((current) => ({ ...current, lat: value }));
                clearFieldError('destinationLat');
              }}
            />
            <CoordinateInput
              id="route-destination-lon"
              label={t('route.longitude')}
              value={destination.lon}
              placeholder="-46.5000"
              min={-180}
              max={180}
              error={errors.destinationLon}
              onChange={(value) => {
                setDestination((current) => ({ ...current, lon: value }));
                clearFieldError('destinationLon');
              }}
            />
          </div>
          </details>
        </div>

        {stops.length > 0 && (
          <div className="space-y-1">
            <p className="text-[11px] font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">
              Paradas ({stops.length})
            </p>
            <ol className="space-y-1">
              {stops.map((stop, index) => (
                <li key={stop.id} className="flex items-center gap-1 rounded-xl border border-slate-200 bg-white px-2 py-1.5 text-xs dark:border-slate-700 dark:bg-slate-900">
                  <span className="flex size-5 shrink-0 items-center justify-center rounded-full bg-emerald-700 text-[10px] font-semibold text-white">{index + 1}</span>
                  <span className="min-w-0 flex-1 truncate text-slate-700 dark:text-slate-200">{stop.label}</span>
                  <button type="button" aria-label="Mover para cima" disabled={index === 0} onClick={() => setStops((current) => { const next = [...current]; [next[index - 1], next[index]] = [next[index], next[index - 1]]; return next; })} className="rounded p-1 text-slate-500 disabled:opacity-30"><ArrowUp className="size-3.5" /></button>
                  <button type="button" aria-label="Mover para baixo" disabled={index === stops.length - 1} onClick={() => setStops((current) => { const next = [...current]; [next[index + 1], next[index]] = [next[index], next[index + 1]]; return next; })} className="rounded p-1 text-slate-500 disabled:opacity-30"><ArrowDown className="size-3.5" /></button>
                  <button type="button" aria-label="Remover parada" onClick={() => setStops((current) => current.filter((item) => item.id !== stop.id))} className="rounded p-1 text-rose-600"><X className="size-3.5" /></button>
                </li>
              ))}
            </ol>
          </div>
        )}

        <details className="rounded-xl border border-slate-200 bg-white p-2 text-xs dark:border-slate-700 dark:bg-slate-900">
          <summary className="cursor-pointer font-semibold text-slate-700 dark:text-slate-200">{t('route.options')}</summary>
          <div className="mt-2 space-y-1.5">
            {([['highways', t('route.avoidHighways')], ['tolls', t('route.avoidTolls')], ['ferries', t('route.avoidFerries')]] as const).map(([key, label]) => (
              <label key={key} className="flex items-center gap-2 text-slate-600 dark:text-slate-300">
                <input
                  type="checkbox"
                  checked={routeOptions[key]}
                  onChange={(event) => setRouteOptions((current) => ({ ...current, [key]: event.target.checked }))}
                />
                {label}
              </label>
            ))}
            <label className="flex items-center gap-2 text-slate-400" title={t('route.inDevelopment')}>
              <input type="checkbox" disabled />
              {t('route.avoidUnpaved')}
              <span className="rounded bg-slate-100 px-1 text-[10px] dark:bg-slate-800">{t('route.inDevelopment')}</span>
            </label>
          </div>
        </details>

        <Button
          size="sm"
          variant="ghost"
          onClick={() => {
            if (selectedPlace === null) {
              document.getElementById('route-destination-search')?.focus();
              return;
            }
            setStops((current) => [...current, { ...selectedPlace, id: crypto.randomUUID() }]);
            setSelectedPlace(null);
            setDestination({ lat: '', lon: '' });
          }}
        >
          + Adicionar parada
        </Button>

        {isAlpha && (
          <div className="space-y-2 rounded-xl border border-dashed border-emerald-600/40 bg-emerald-50/40 p-2 dark:bg-emerald-500/5">
            <label className="flex items-center gap-2 text-xs font-medium text-emerald-800 dark:text-emerald-300">
              <input type="checkbox" checked={simulator} onChange={(event) => setSimulator(event.target.checked)} />
              Simulador (alfa)
            </label>
            {simulator && (
              <label className="block text-[11px] text-slate-600 dark:text-slate-300">
                Velocidade: {simulatorSpeed} km/h
                <input type="range" min={0} max={maxSimulatorSpeed} step={1} value={simulatorSpeed} onChange={(event) => setSimulatorSpeed(Number(event.target.value))} className="mt-1 w-full accent-emerald-700" />
                <span className="block text-[10px] text-slate-400">0 = veículo parado</span>                <button
                  type="button"
                  onClick={() => advanceSimulator(3600)}
                  disabled={simulatorSpeed === 0 || result === null}
                  className="mt-1 rounded-full border border-emerald-700 px-3 py-1 text-[11px] font-semibold text-emerald-800 disabled:opacity-40 dark:border-emerald-400 dark:text-emerald-300"
                >
                  Avançar 1 h
                </button>

              </label>
            )}
          </div>
        )}

        {!online && (
          <p
            role="status"
            className="text-[11px] leading-snug text-amber-700 dark:text-amber-400"
          >
            {t('route.offline')}
          </p>
        )}

        {signals.length > 0 && (
          <div className="space-y-1">
            <p className="text-[11px] font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">
              Semáforos próximos
            </p>
            {signals.slice(0, 5).map(({ signal, distance_m, status }) => (
              <div key={signal.id} className="flex items-center justify-between rounded-lg border border-slate-200 px-2 py-1 text-[11px] dark:border-slate-700">
                <span className="truncate text-slate-700 dark:text-slate-200">{signal.name ?? 'Semáforo'}</span>
                <span className="ml-2 shrink-0 text-slate-500 dark:text-slate-400">
                  {format.distance(distance_m)} · {status.state === 'unknown' ? 'status desconhecido' : status.state}
                </span>
              </div>
            ))}
          </div>
        )}

        {alternatives.length > 1 && (
          <div className="space-y-1">
            <p className="text-[11px] font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">
              Rotas alternativas
            </p>
            {alternatives.map((candidate, index) => (
              <button
                key={`${candidate.distance_m}-${index}`}
                type="button"
                onClick={() => onRouteChange(candidate)}
                className="flex w-full items-center justify-between rounded-xl border border-slate-200 bg-white px-2 py-1.5 text-left text-xs hover:border-emerald-600 dark:border-slate-700 dark:bg-slate-900"
              >
                <span>Rota {index + 1}</span>
                <span className="text-slate-500 dark:text-slate-400">
                  {format.distance(candidate.distance_m)} · {format.minutes(Math.round(candidate.duration_s / 60))}
                </span>
              </button>
            ))}
          </div>
        )}

        <Button
          type="submit"
          variant="primary"
          className="w-full"
          disabled={planDisabled}
          aria-label={loading ? t('route.planning') : t('route.plan')}
        >
          {loading ? (
            <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
          ) : (
            <Navigation className="size-4" aria-hidden="true" />
          )}
          {loading ? t('route.planning') : t('route.plan')}
        </Button>

        {loading && (
          <p
            role="status"
            className="flex items-center gap-1.5 text-[11px] text-slate-500 dark:text-slate-400"
          >
            <LoaderCircle className="size-3 animate-spin" aria-hidden="true" />
            {t('route.planningDetail')}
          </p>
        )}
        <Button
          type="submit"
          variant="ghost"
          className="w-full"
          disabled={planDisabled || result === null}
        >
          Recalcular
        </Button>
      </form>

      {routeError !== null && (
        <p
          role="alert"
          className="mt-3 flex items-start gap-1.5 text-xs font-medium text-rose-700 dark:text-rose-400"
        >
          <TriangleAlert className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" />
          <span>{routeError}</span>
        </p>
      )}

      {result !== null && source !== null && (
        <div
          className="mt-4 space-y-3 border-t border-slate-200 pt-3 dark:border-slate-800"
          aria-live="polite"
        >
          {!online && source === 'cached' && (
            <p
              role="status"
              className="rounded-lg bg-amber-50 px-2.5 py-2 text-[11px] leading-snug text-amber-900 dark:bg-amber-500/10 dark:text-amber-200"
            >
              {t('route.offlineCached', { time: format.dateTime(result.savedAt) })}
            </p>
          )}

          <div className="flex flex-wrap items-center justify-between gap-2">
            <h3 className="flex items-center gap-1.5 text-[11px] font-semibold tracking-wider text-slate-600 uppercase dark:text-slate-300">
              <RouteIcon
                className="size-3.5 text-indigo-600 dark:text-indigo-400"
                aria-hidden="true"
              />
              {t('route.planned')}
            </h3>
            <Button
              size="sm"
              variant="ghost"
              className="whitespace-nowrap"
              onClick={handleClear}
              aria-label={t('route.clearAria')}
            >
              <X className="size-3.5" aria-hidden="true" />
              {t('route.clear')}
            </Button>
          </div>

          <FreshnessBadge source={source} timestamp={result.savedAt} />

          <dl className="grid grid-cols-3 gap-2">
            <RouteStat
              label={t('common.distance')}
              value={format.distance(result.route.distance_m)}
            />
            <RouteStat
              label={t('common.duration')}
              value={
                result.route.duration_s / 60 < 1
                  ? t('route.lessThanMinute')
                  : format.minutes(result.route.duration_s / 60)
              }
            />
            <RouteStat
              label={t('route.avgSpeed')}
              value={averageSpeed === null ? '—' : format.speed(averageSpeed)}
            />
          </dl>

          {forecast !== null && (
            <div className="rounded-xl border border-emerald-200 bg-emerald-50/60 p-3 text-xs dark:border-emerald-900 dark:bg-emerald-500/5">
              <p className="text-[11px] font-semibold uppercase tracking-wide text-emerald-800 dark:text-emerald-300">Previsão da viagem</p>
              <div className="mt-1 grid grid-cols-2 gap-1">
                {forecast.energy.map((line) => (
                  <p key={line.source} className="text-slate-600 dark:text-slate-300">
                    {line.source}: {line.quantity === null ? '—' : line.quantity.toFixed(2)} {line.unit}
                  </p>
                ))}
                <p className="col-span-2 font-semibold text-emerald-900 dark:text-emerald-200">
                  Custo aproximado: {forecast.total_cost_cents === null
                    ? 'desconhecido'
                    : new Intl.NumberFormat(undefined, { style: 'currency', currency: loadMoney().currency }).format(convertBrl(forecast.total_cost_cents / 100, loadMoney()))}
                </p>
              </div>
            </div>
          )}

          <RouteSteps steps={result.route.steps ?? []} />

          <UpcomingStops
            route={result.route}
            onInserted={(updated) => {
              setResult((current) => (current === null ? current : { ...current, route: updated }));
              onRouteChange(updated);
            }}
          />

          <div className="rounded-xl border border-slate-200 bg-slate-100/70 p-3 dark:border-slate-800 dark:bg-slate-950/50">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <p className="flex items-center gap-1.5 text-[11px] font-medium tracking-wide text-slate-500 uppercase dark:text-slate-400">
                <Zap
                  className="size-3.5 text-emerald-700 dark:text-emerald-400"
                  aria-hidden="true"
                />
                {t('route.energy')}
              </p>
              <FreshnessBadge source={source} timestamp={result.savedAt} compact />
            </div>

            {result.estimate === null || energy === null ? (
              <p className="mt-1.5 text-xs leading-snug text-slate-500 dark:text-slate-400">
                {result.estimateError ?? t('route.estimateUnavailable')}
              </p>
            ) : (
              <>
                <p className="mt-1 text-2xl font-semibold tabular-nums text-slate-900 dark:text-slate-50">
                  {energy.primary}
                </p>
                {energy.fuelNote !== null && (
                  <p className="text-xs font-medium text-slate-600 dark:text-slate-300">
                    {energy.fuelNote}
                  </p>
                )}
                <dl className="mt-2 grid grid-cols-2 gap-2 text-xs">
                  <div>
                    <dt className="text-slate-500 dark:text-slate-400">
                      {t('common.elevationGain')}
                    </dt>
                    <dd className="font-semibold tabular-nums text-slate-800 dark:text-slate-100">
                      {format.altitude(result.estimate.altitude_gain_m)}
                    </dd>
                  </div>
                  <div>
                    <dt className="text-slate-500 dark:text-slate-400">
                      {t('route.socAfter')}
                    </dt>
                    <dd className="font-semibold tabular-nums text-slate-800 dark:text-slate-100">
                      {result.socAfterPercent === null
                        ? '—'
                        : format.percentValue(result.socAfterPercent)}
                    </dd>
                  </div>
                </dl>
                {!hasAltitude && (
                  <p className="mt-1.5 text-[10px] leading-snug text-slate-500 dark:text-slate-400">
                    {t('route.noAltitude')}
                  </p>
                )}
                {result.socAfterPercent === null && (
                  <p className="mt-1 text-[10px] leading-snug text-slate-500 dark:text-slate-400">
                    {t('route.socHint')}
                  </p>
                )}
              </>
            )}
          </div>

          <div className="rounded-xl border border-slate-200 bg-slate-100/70 p-3 dark:border-slate-800 dark:bg-slate-950/50">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <p className="flex items-center gap-1.5 text-[11px] font-medium tracking-wide text-slate-500 uppercase dark:text-slate-400">
                <BatteryCharging
                  className="size-3.5 text-indigo-600 dark:text-indigo-400"
                  aria-hidden="true"
                />
                {t('route.chargingPlan')}
              </p>
              {result.estimate !== null && (
                <FreshnessBadge source={source} timestamp={result.savedAt} compact />
              )}
            </div>

            {result.estimate === null ? (
              <p className="mt-1.5 text-xs leading-snug text-slate-500 dark:text-slate-400">
                {t('route.chargingNeedsEstimate')}
              </p>
            ) : result.chargingError !== null ? (
              <p className="mt-1.5 text-xs leading-snug text-slate-500 dark:text-slate-400">
                {result.chargingError}
              </p>
            ) : charging === null ? (
              <p className="mt-1.5 text-xs leading-snug text-slate-500 dark:text-slate-400">
                {t('route.chargingUnavailable')}
              </p>
            ) : charging.feasible && charging.stops.length === 0 ? (
              <p className="mt-1.5 text-xs font-medium text-emerald-700 dark:text-emerald-400">
                {t('route.chargingNotNeeded')}
              </p>
            ) : (
              <>
                {!charging.feasible && (
                  <p className="mt-1.5 text-xs font-medium text-amber-700 dark:text-amber-400">
                    {t('route.chargingInfeasible')}
                  </p>
                )}
                {charging.stops.length > 0 && (
                  <ol className="mt-2 space-y-2">
                    {charging.stops.map((stop, index) => (
                      <li
                        key={`${stop.station.id}-${index}`}
                        className="rounded-lg bg-white/80 p-2 dark:bg-slate-900/70"
                      >
                        <div className="flex items-start justify-between gap-2">
                          <p className="text-xs font-semibold text-slate-800 dark:text-slate-100">
                            {stop.station.name}
                          </p>
                          <span className="shrink-0 text-[10px] font-medium tabular-nums text-slate-500 dark:text-slate-400">
                            {format.distance(stop.at_distance_m)}
                          </span>
                        </div>
                        <p className="mt-0.5 text-[11px] tabular-nums text-slate-600 dark:text-slate-300">
                          {t('route.chargeStop', {
                            duration: format.minutes(stop.charge_minutes),
                            arrival: format.percentValue(stop.arrival_soc_percent),
                            departure: format.percentValue(stop.departure_soc_percent),
                          })}
                        </p>
                      </li>
                    ))}
                  </ol>
                )}
                {charging.stops.length > 0 && (
                  <p className="mt-2 text-[11px] text-slate-500 dark:text-slate-400">
                    {t('route.totalChargeTime', {
                      duration: format.minutes(charging.total_charge_minutes),
                    })}
                  </p>
                )}
              </>
            )}
          </div>
        </div>
      )}

    </Panel>
  );
}
