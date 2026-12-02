import {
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
import {
  errorMessage,
  estimateTrip,
  getVehicle,
  planCharging,
  planRoute,
  type ChargingPlan,
  type Route,
  type TripEstimate,
  type TripPoint,
  type VehicleProfile,
} from '../api';
import {
  formatClockTime,
  formatDateTime,
  formatDecimal,
  formatInteger,
} from '../format';
import type { TrackPoint } from '../hooks/useGeolocation';
import {
  clearCachedRoute,
  readCachedRoute,
  saveCachedRoute,
  type RoutePlan,
  type RouteSource,
} from '../offline/routeCache';
import { preloadRoute } from '../offline/preload';
import { loadCachedVehicleProfile } from '../offline/vehicleCache';
import {
  MAX_ROUTE_ESTIMATE_POINTS,
  routeAverageSpeedKmh,
  thinRouteGeometry,
} from '../routePlan';
import { Button, FIELD_CLASS, Panel } from './ui';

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
): string | undefined {
  const trimmed = raw.trim();
  if (trimmed === '') {
    return `Enter the ${label}.`;
  }
  const value = Number(trimmed);
  if (!Number.isFinite(value)) {
    return `Enter a valid number for the ${label}.`;
  }
  if (value < min || value > max) {
    return `The ${label} must be between ${min} and ${max}.`;
  }
  return undefined;
}

function parseCoordinate(raw: string): number {
  return Number(raw.trim());
}

function energyLabel(estimate: TripEstimate): { primary: string; fuelNote: string | null } {
  if (estimate.energy_wh > 0) {
    return {
      primary: `${formatInteger(estimate.energy_wh)} Wh`,
      fuelNote:
        estimate.fuel_liters === null ? null : `Fuel ${estimate.fuel_liters.toFixed(2)} L`,
    };
  }
  if (estimate.fuel_liters !== null) {
    return { primary: `${estimate.fuel_liters.toFixed(2)} L`, fuelNote: null };
  }
  return { primary: '0 Wh', fuelNote: null };
}

function chargingErrorMessage(error: unknown): string {
  const message = errorMessage(error);
  if (/electric vehicle/i.test(message)) {
    return 'Charging planning is only available for electric vehicles.';
  }
  if (/vehicle not configured/i.test(message)) {
    return 'Save a vehicle profile to plan charging stops.';
  }
  return message;
}

function estimateErrorMessage(error: unknown): string {
  const message = errorMessage(error);
  if (/vehicle not configured/i.test(message)) {
    return 'Save a vehicle profile to estimate energy for this route.';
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
  const cached = source === 'cached';
  const Icon = cached ? CloudOff : Wifi;
  const savedLabel = formatDateTime(timestamp);
  const label = cached
    ? `Cached result saved ${savedLabel}`
    : `Live result fetched ${formatClockTime(timestamp)}`;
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
      {compact ? (cached ? 'Cached' : 'Live') : label}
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

interface RoutePlannerPanelProps {
  online: boolean;
  tracking: boolean;
  latest: TrackPoint | null;
  cacheEpoch: number;
  onRouteChange: (route: Route | null) => void;
}

export function RoutePlannerPanel({
  online,
  tracking,
  latest,
  cacheEpoch,
  onRouteChange,
}: RoutePlannerPanelProps) {
  const [origin, setOrigin] = useState<PointInput>({ lat: '', lon: '' });
  const [destination, setDestination] = useState<PointInput>({ lat: '', lon: '' });
  const [errors, setErrors] = useState<FieldErrors>({});
  const [status, setStatus] = useState<'idle' | 'loading'>('idle');
  const [routeError, setRouteError] = useState<string | null>(null);
  const [result, setResult] = useState<RoutePlan | null>(null);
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
  }, [onRouteChange]);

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

  useEffect(() => () => abortRef.current?.abort(), []);

  const clearFieldError = (field: keyof FieldErrors) => {
    setErrors((current) => ({ ...current, [field]: undefined }));
  };

  const useCurrentLocation = () => {
    if (latest === null) {
      return;
    }
    setOrigin({ lat: latest.lat.toFixed(6), lon: latest.lon.toFixed(6) });
    setErrors((current) => ({
      ...current,
      originLat: undefined,
      originLon: undefined,
    }));
  };

  const validate = (): { from: TripPoint; to: TripPoint } | null => {
    const next: FieldErrors = {
      originLat: coordinateError(origin.lat, 'origin latitude', -90, 90),
      originLon: coordinateError(origin.lon, 'origin longitude', -180, 180),
      destinationLat: coordinateError(
        destination.lat,
        'destination latitude',
        -90,
        90,
      ),
      destinationLon: coordinateError(
        destination.lon,
        'destination longitude',
        -180,
        180,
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
      const route = await planRoute([waypoints.from, waypoints.to], controller.signal);
      if (controller.signal.aborted) {
        return;
      }

      const routePoints = thinRouteGeometry(
        route.geometry,
        MAX_ROUTE_ESTIMATE_POINTS,
      );
      let estimate: TripEstimate | null = null;
      let estimateError: string | null = null;
      if (routePoints.length < 2) {
        estimateError = 'The route is too short to estimate energy.';
      } else {
        try {
          estimate = await estimateTrip(routePoints, controller.signal);
        } catch (error) {
          if (controller.signal.aborted) {
            return;
          }
          estimateError = estimateErrorMessage(error);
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
          chargingError = chargingErrorMessage(error);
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
          ? errorMessage(error)
          : `${errorMessage(error)} Showing the cached route saved ${formatDateTime(cached.savedAt)}.`,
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

  const handleClear = () => {
    abortRef.current?.abort();
    abortRef.current = null;
    clearCachedRoute();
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
  const energy = result?.estimate === null || result === null ? null : energyLabel(result.estimate);
  const charging = result?.charging ?? null;

  return (
    <Panel
      title="Route"
      icon={RouteIcon}
      action={
        result !== null && source !== null ? (
          <FreshnessBadge source={source} timestamp={result.savedAt} compact />
        ) : undefined
      }
    >
      <form onSubmit={handlePlan} noValidate className="space-y-3" aria-busy={loading}>
        <div role="group" aria-labelledby="route-origin-label" className="space-y-2">
          <div className="flex items-center justify-between gap-2">
            <p
              id="route-origin-label"
              className="text-[11px] font-semibold tracking-wider text-slate-500 uppercase dark:text-slate-400"
            >
              Origin
            </p>
            <Button
              size="sm"
              variant="ghost"
              onClick={useCurrentLocation}
              disabled={latest === null || tracking}
              aria-label="Use the latest GPS fix as the route origin"
            >
              <Crosshair className="size-3.5" aria-hidden="true" />
              Use current location
            </Button>
          </div>
          <div className="grid grid-cols-2 gap-2">
            <CoordinateInput
              id="route-origin-lat"
              label="Latitude"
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
              label="Longitude"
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
                ? 'Waiting for the first GPS fix to set the origin…'
                : `Using the latest GPS fix from ${formatClockTime(latest.timestampMs)}.`
              : latest === null
                ? 'Type an origin, or start tracking to get a GPS fix.'
                : `Type an origin, or use the last GPS fix from ${formatClockTime(latest.timestampMs)}.`}
          </p>
        </div>

        <div role="group" aria-labelledby="route-destination-label" className="space-y-2">
          <p
            id="route-destination-label"
            className="text-[11px] font-semibold tracking-wider text-slate-500 uppercase dark:text-slate-400"
          >
            Destination
          </p>
          <div className="grid grid-cols-2 gap-2">
            <CoordinateInput
              id="route-destination-lat"
              label="Latitude"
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
              label="Longitude"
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
        </div>

        {!online && (
          <p
            role="status"
            className="text-[11px] leading-snug text-amber-700 dark:text-amber-400"
          >
            Offline — reconnect to plan a new route. The last cached plan stays visible below.
          </p>
        )}

        <Button
          type="submit"
          variant="primary"
          className="w-full"
          disabled={planDisabled}
          aria-label={loading ? 'Planning route' : 'Plan route'}
        >
          {loading ? (
            <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
          ) : (
            <Navigation className="size-4" aria-hidden="true" />
          )}
          {loading ? 'Planning route…' : 'Plan route'}
        </Button>

        {loading && (
          <p
            role="status"
            className="flex items-center gap-1.5 text-[11px] text-slate-500 dark:text-slate-400"
          >
            <LoaderCircle className="size-3 animate-spin" aria-hidden="true" />
            Planning the route, then estimating energy and charging stops…
          </p>
        )}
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
              Offline — showing the plan cached on this device at{' '}
              {formatDateTime(result.savedAt)}. Energy and charging are not recalculated
              offline.
            </p>
          )}

          <div className="flex flex-wrap items-center justify-between gap-2">
            <h3 className="flex items-center gap-1.5 text-[11px] font-semibold tracking-wider text-slate-600 uppercase dark:text-slate-300">
              <RouteIcon
                className="size-3.5 text-indigo-600 dark:text-indigo-400"
                aria-hidden="true"
              />
              Planned route
            </h3>
            <Button
              size="sm"
              variant="ghost"
              className="whitespace-nowrap"
              onClick={handleClear}
              aria-label="Clear the planned route"
            >
              <X className="size-3.5" aria-hidden="true" />
              Clear route
            </Button>
          </div>

          <FreshnessBadge source={source} timestamp={result.savedAt} />

          <dl className="grid grid-cols-3 gap-2">
            <RouteStat
              label="Distance"
              value={`${formatDecimal(result.route.distance_m / 1000)} km`}
            />
            <RouteStat
              label="Duration"
              value={
                result.route.duration_s / 60 < 1
                  ? '< 1 min'
                  : `${formatInteger(result.route.duration_s / 60)} min`
              }
            />
            <RouteStat
              label="Avg speed"
              value={averageSpeed === null ? '—' : `${formatDecimal(averageSpeed)} km/h`}
            />
          </dl>

          <div className="rounded-xl border border-slate-200 bg-slate-100/70 p-3 dark:border-slate-800 dark:bg-slate-950/50">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <p className="flex items-center gap-1.5 text-[11px] font-medium tracking-wide text-slate-500 uppercase dark:text-slate-400">
                <Zap
                  className="size-3.5 text-emerald-700 dark:text-emerald-400"
                  aria-hidden="true"
                />
                Route energy
              </p>
              <FreshnessBadge source={source} timestamp={result.savedAt} compact />
            </div>

            {result.estimate === null || energy === null ? (
              <p className="mt-1.5 text-xs leading-snug text-slate-500 dark:text-slate-400">
                {result.estimateError ?? 'The energy estimate is unavailable for this route.'}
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
                    <dt className="text-slate-500 dark:text-slate-400">Elevation gain</dt>
                    <dd className="font-semibold tabular-nums text-slate-800 dark:text-slate-100">
                      {formatInteger(result.estimate.altitude_gain_m)} m
                    </dd>
                  </div>
                  <div>
                    <dt className="text-slate-500 dark:text-slate-400">SoC after</dt>
                    <dd className="font-semibold tabular-nums text-slate-800 dark:text-slate-100">
                      {result.socAfterPercent === null
                        ? '—'
                        : `${formatInteger(result.socAfterPercent)}%`}
                    </dd>
                  </div>
                </dl>
                {!hasAltitude && (
                  <p className="mt-1.5 text-[10px] leading-snug text-slate-500 dark:text-slate-400">
                    The router returned no altitude, so the energy estimate assumes a flat
                    road.
                  </p>
                )}
                {result.socAfterPercent === null && (
                  <p className="mt-1 text-[10px] leading-snug text-slate-500 dark:text-slate-400">
                    SoC after is available for electric vehicles with a saved battery
                    capacity and state of charge.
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
                Charging plan
              </p>
              {result.estimate !== null && (
                <FreshnessBadge source={source} timestamp={result.savedAt} compact />
              )}
            </div>

            {result.estimate === null ? (
              <p className="mt-1.5 text-xs leading-snug text-slate-500 dark:text-slate-400">
                Charging stops need a route energy estimate.
              </p>
            ) : result.chargingError !== null ? (
              <p className="mt-1.5 text-xs leading-snug text-slate-500 dark:text-slate-400">
                {result.chargingError}
              </p>
            ) : charging === null ? (
              <p className="mt-1.5 text-xs leading-snug text-slate-500 dark:text-slate-400">
                No charging plan is available for this route.
              </p>
            ) : charging.feasible && charging.stops.length === 0 ? (
              <p className="mt-1.5 text-xs font-medium text-emerald-700 dark:text-emerald-400">
                No charging needed — the route is within the current range.
              </p>
            ) : (
              <>
                {!charging.feasible && (
                  <p className="mt-1.5 text-xs font-medium text-amber-700 dark:text-amber-400">
                    Not feasible with the current state of charge, reserve and stations
                    along this route.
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
                            {formatDecimal(stop.at_distance_m / 1000)} km
                          </span>
                        </div>
                        <p className="mt-0.5 text-[11px] tabular-nums text-slate-600 dark:text-slate-300">
                          Charge {formatInteger(stop.charge_minutes)} min ·{' '}
                          {formatInteger(stop.arrival_soc_percent)}% →{' '}
                          {formatInteger(stop.departure_soc_percent)}% SoC
                        </p>
                      </li>
                    ))}
                  </ol>
                )}
                {charging.stops.length > 0 && (
                  <p className="mt-2 text-[11px] text-slate-500 dark:text-slate-400">
                    Total charge time {formatInteger(charging.total_charge_minutes)} min.
                  </p>
                )}
              </>
            )}
          </div>
        </div>
      )}

      <p className="mt-3 text-[10px] leading-snug text-slate-400 dark:text-slate-500">
        Route, energy and charging are computed by the Pekwaab API. Offline mode shows the
        last cached plan with its timestamp.
      </p>
    </Panel>
  );
}
