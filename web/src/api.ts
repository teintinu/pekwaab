import type { SimpleKey, TranslationParams, Translate } from './i18n/en';
import { UiError } from './i18n/errors';

const API_URL = (import.meta.env.VITE_API_URL ?? 'http://127.0.0.1:8080').replace(/\/+$/, '');

export class ApiError extends Error {
  readonly status: number;
  /** Set for messages produced by the client; server bodies keep their own text. */
  readonly key?: SimpleKey;
  readonly params?: TranslationParams;

  constructor(
    message: string,
    status: number,
    key?: SimpleKey,
    params?: TranslationParams,
  ) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.key = key;
    this.params = params;
  }
}

export function isRetryableApiError(error: unknown): boolean {
  return (
    error instanceof ApiError &&
    (error.status === 0 || error.status === 429 || error.status >= 500)
  );
}

export function errorMessage(error: unknown, t: Translate): string {
  if (error instanceof UiError) {
    return t(error.key, error.params);
  }
  if (error instanceof ApiError) {
    return error.key === undefined ? error.message : t(error.key, error.params);
  }
  if (error instanceof DOMException && error.name === 'AbortError') {
    return t('error.cancelled');
  }
  if (error instanceof TypeError) {
    return t('error.network');
  }
  if (error instanceof Error && error.message !== '') {
    return error.message;
  }
  return t('error.generic');
}

function isErrorBody(value: unknown): value is { error: string } {
  if (typeof value !== 'object' || value === null) {
    return false;
  }
  return typeof (value as Record<string, unknown>).error === 'string';
}

async function requestJson<T>(
  path: string,
  init: RequestInit = {},
  signal?: AbortSignal,
): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`${API_URL}${path}`, {
      ...init,
      headers: {
        Accept: 'application/json',
        ...(init.body === undefined ? {} : { 'Content-Type': 'application/json' }),
        ...init.headers,
      },
      signal,
    });
  } catch (error) {
    if (error instanceof DOMException && error.name === 'AbortError') {
      throw error;
    }
    throw new ApiError(
      'Cannot reach the Pekwaab API. Check that the server is running.',
      0,
      'error.network',
    );
  }

  if (!response.ok) {
    let message = `Request failed with status ${response.status}.`;
    let key: SimpleKey | undefined = 'error.requestFailed';
    let params: TranslationParams | undefined = { status: response.status };
    try {
      const body: unknown = await response.json();
      if (isErrorBody(body)) {
        message = body.error;
        key = undefined;
        params = undefined;
      }
    } catch {
      // The API did not send a JSON error body; keep the status message.
    }
    throw new ApiError(message, response.status, key, params);
  }

  const text = await response.text();
  if (text === '') {
    return null as T;
  }
  try {
    return JSON.parse(text) as T;
  } catch {
    throw new ApiError(
      'The API returned an invalid response.',
      response.status,
      'error.invalidResponse',
    );
  }
}

export type VehicleKind = 'electric' | 'combustion' | 'hybrid';
export type EnergySource = 'electric' | 'gasoline' | 'ethanol' | 'diesel' | 'cng';

export interface VehicleProfile {
  kind: VehicleKind;
  battery_kwh_usable: number | null;
  reference_consumption_wh_per_km: number | null;
  fuel_l_per_100km: number | null;
  tank_liters: number | null;
  mass_kg: number | null;
  drag_area: number | null;
  battery_soc_percent: number | null;
  energy_sources?: EnergySource[];
  tank_percent?: number | null;
  connector?: 'type2' | 'ccs2' | 'chademo' | 'nacs' | 'schuko' | null;
  connectors?: ConnectorType[];
  consumption_per_source?: Array<{ source: EnergySource; value_per_100km: number }>;
  energy_state_per_source?: Array<{ source: EnergySource; percent: number }>;
  max_charge_power_kw?: number | null;
}

export interface VehicleModel {
  id: string;
  make: string;
  model: string;
  year: number | null;
  kind: VehicleKind;
  battery_kwh_usable: number | null;
  reference_consumption_wh_per_km: number | null;
  fuel_l_per_100km: number | null;
  tank_liters: number | null;
  mass_kg: number;
  drag_area: number;
  source: string | null;
}

export async function searchVehicleModels(
  query: string,
  signal?: AbortSignal,
): Promise<VehicleModel[]> {
  const params = new URLSearchParams({ q: query });
  return requestJson<VehicleModel[]>(`/v1/vehicle-models?${params}`, {}, signal);
}

export async function getVehicle(signal?: AbortSignal): Promise<VehicleProfile | null> {
  try {
    return await requestJson<VehicleProfile>('/v1/vehicle', {}, signal);
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) {
      return null;
    }
    throw error;
  }
}

export function putVehicle(
  profile: VehicleProfile,
  signal?: AbortSignal,
): Promise<VehicleProfile | null> {
  return requestJson<VehicleProfile | null>(
    '/v1/vehicle',
    { method: 'PUT', body: JSON.stringify(profile) },
    signal,
  );
}

export interface TrafficSignal {
  id: string;
  name: string | null;
  lat: number;
  lon: number;
}

export interface UpcomingSignal {
  signal: TrafficSignal;
  distance_m: number;
  status: { signal_id: string; state: string; updated_at_ms: number; source: string };
}

export async function getRouteSignals(
  waypoints: readonly TripPoint[],
  signal?: AbortSignal,
): Promise<UpcomingSignal[]> {
  const result = await requestJson<{ signals: UpcomingSignal[] }>(
    '/v1/route/signals',
    { method: 'POST', body: JSON.stringify({ waypoints }) },
    signal,
  );
  return result.signals;
}

export interface RoutePackPlan {
  bands: Array<{ from_m: number; to_m: number; zoom: number; estimated_tiles: number; estimated_bytes: number }>;
  total_tiles: number;
  total_bytes: number;
  within_limit: boolean;
  max_bytes: number;
}

export async function estimateRoutePack(
  routeDistanceM: number,
  corridorWidthKm: number,
  maxBytes = 2_000_000_000,
  signal?: AbortSignal,
): Promise<RoutePackPlan> {
  return requestJson<RoutePackPlan>(
    '/v1/offline/route-pack',
    {
      method: 'POST',
      body: JSON.stringify({
        route_distance_m: routeDistanceM,
        corridor_width_km: corridorWidthKm,
        max_bytes: maxBytes,
        latitude_deg: -15,
      }),
    },
    signal,
  );
}

export async function planAlternatives(
  waypoints: readonly TripPoint[],
  signal?: AbortSignal,
): Promise<Route[]> {
  const result = await requestJson<{ routes: Route[] }>(
    '/v1/route/alternatives',
    { method: 'POST', body: JSON.stringify({ waypoints }) },
    signal,
  );
  return result.routes;
}

export interface TollPlaza {
  id: string;
  name: string;
  operator: string | null;
  lat: number;
  lon: number;
  country_code: string;
  currency: string;
  prices: Array<{
    class: string;
    axles: number | null;
    amount_cents: number | null;
    currency: string;
  }>;
}

export interface TollEstimate {
  plazas: Array<{ plaza: TollPlaza; distance_m: number }>;
  total_cents: number;
  currency: string | null;
  unknown_count: number;
}

export async function estimateTolls(
  waypoints: readonly TripPoint[],
  tollClass: 'motorcycle' | 'car' | 'truck' | 'bus' = 'car',
  axles?: number,
  signal?: AbortSignal,
): Promise<{ route: Route; tolls: TollEstimate }> {
  return requestJson<{ route: Route; tolls: TollEstimate }>(
    '/v1/route/tolls',
    { method: 'POST', body: JSON.stringify({ waypoints, toll_class: tollClass, axles }) },
    signal,
  );
}

export interface TripPoint {
  lat: number;
  lon: number;
  /** Optional: route geometry may not carry altitude. */
  altitude_m?: number | null;
  timestamp_ms: number;
}

export interface EnergyBreakdown {
  rolling_wh: number;
  aero_wh: number;
  grade_wh: number;
  aux_wh: number;
}

export interface ForecastEnergy {
  source: EnergySource;
  quantity: number | null;
  unit: string;
  unit_price: number | null;
  currency: string | null;
  cost_cents: number | null;
  price_source: 'station' | 'region' | 'unknown' | string;
}

export interface TripForecast {
  distance_m: number;
  duration_s: number;
  energy: ForecastEnergy[];
  total_cost_cents: number | null;
  currency: string | null;
  unknown: EnergySource[];
}

export function forecastTrip(
  distanceM: number,
  durationS: number,
  region = 'BR',
  lat?: number,
  lon?: number,
  signal?: AbortSignal,
): Promise<TripForecast> {
  return requestJson<TripForecast>(
    '/v1/trips/forecast',
    { method: 'POST', body: JSON.stringify({ distance_m: distanceM, duration_s: durationS, region, lat, lon }) },
    signal,
  );
}

export interface TripEstimate {
  distance_m: number;
  duration_s: number;
  average_speed_kmh: number;
  energy_wh: number;
  fuel_liters: number | null;
  breakdown: EnergyBreakdown;
  altitude_gain_m: number;
  /** Estimated state of charge after the trip; computed by the domain. */
  soc_after_percent?: number | null;
}

export function estimateTrip(
  points: readonly TripPoint[],
  signal?: AbortSignal,
): Promise<TripEstimate> {
  return requestJson<TripEstimate>(
    '/v1/trips/estimate',
    { method: 'POST', body: JSON.stringify({ points }) },
    signal,
  );
}

/** A planned route returned by the routing service. */
export type ManeuverKind =
  | 'depart'
  | 'turn'
  | 'continue'
  | 'new_name'
  | 'merge'
  | 'fork'
  | 'roundabout'
  | 'ramp'
  | 'arrive'
  | 'unknown';

export type TurnModifier =
  | 'left'
  | 'right'
  | 'slight_left'
  | 'slight_right'
  | 'sharp_left'
  | 'sharp_right'
  | 'straight'
  | 'u_turn';

export interface RouteStep {
  instruction: string;
  maneuver: ManeuverKind;
  modifier?: TurnModifier | null;
  road_name?: string | null;
  distance_m: number;
  duration_s: number;
}

export interface Route {
  geometry: TripPoint[];
  distance_m: number;
  duration_s: number;
  steps?: RouteStep[];
}

export function planRoute(
  waypoints: readonly TripPoint[],
  signal?: AbortSignal,
): Promise<Route> {
  return requestJson<Route>(
    '/v1/route',
    { method: 'POST', body: JSON.stringify({ waypoints }) },
    signal,
  );
}

export type ConnectorType = 'type2' | 'ccs2' | 'chademo' | 'nacs' | 'schuko';

export interface ChargingStation {
  id: string;
  name: string;
  lat: number;
  lon: number;
  power_kw: number;
  connectors: ConnectorType[];
  price_per_kwh: number | null;
  available: number | null;
  total: number | null;
}

export interface ChargingStop {
  station: ChargingStation;
  /** Distance from the route start, in metres. */
  at_distance_m: number;
  arrival_soc_percent: number;
  departure_soc_percent: number;
  charge_minutes: number;
}

export interface ChargingPlan {
  stops: ChargingStop[];
  total_charge_minutes: number;
  total_distance_m: number;
  feasible: boolean;
}

export interface PlanChargingOptions {
  /** Current state of charge; the service defaults to 80% when omitted. */
  startSocPercent?: number | null;
  signal?: AbortSignal;
}

export function planCharging(
  points: readonly TripPoint[],
  options: PlanChargingOptions = {},
): Promise<ChargingPlan> {
  const body: {
    points: readonly TripPoint[];
    start_soc_percent?: number;
  } = { points };
  if (
    options.startSocPercent !== undefined &&
    options.startSocPercent !== null &&
    Number.isFinite(options.startSocPercent)
  ) {
    body.start_soc_percent = options.startSocPercent;
  }
  return requestJson<ChargingPlan>(
    '/v1/charging/plan',
    { method: 'POST', body: JSON.stringify(body) },
    options.signal,
  );
}

export type HazardKind =
  | 'accident'
  | 'hazard'
  | 'pothole'
  | 'road_closure'
  | 'construction'
  | 'stopped_vehicle'
  | 'flooding'
  | 'debris'
  | 'animal';

export type HazardVote = 'confirm' | 'deny';

export interface Hazard {
  id: string;
  kind: HazardKind;
  lat: number;
  lon: number;
  reported_at_ms: number;
  expires_at_ms: number;
  confidence: number;
  confirmations: number;
  denials: number;
}

export interface HazardReportInput {
  kind: HazardKind;
  lat: number;
  lon: number;
}

export function listHazards(bbox: string, signal?: AbortSignal): Promise<Hazard[]> {
  return requestJson<Hazard[]>(
    `/v1/hazards?bbox=${encodeURIComponent(bbox)}`,
    {},
    signal,
  );
}

export interface ReportHazardOptions {
  idempotencyKey?: string;
  signal?: AbortSignal;
}

export function reportHazard(
  input: HazardReportInput,
  options: ReportHazardOptions = {},
): Promise<Hazard | null> {
  return requestJson<Hazard | null>(
    '/v1/hazards',
    {
      method: 'POST',
      body: JSON.stringify(input),
      ...(options.idempotencyKey === undefined
        ? {}
        : { headers: { 'Idempotency-Key': options.idempotencyKey } }),
    },
    options.signal,
  );
}

export async function voteHazard(
  id: string,
  vote: HazardVote,
  signal?: AbortSignal,
): Promise<void> {
  await requestJson<unknown>(
    `/v1/hazards/${encodeURIComponent(id)}/votes`,
    { method: 'POST', body: JSON.stringify({ vote }) },
    signal,
  );
}

export type TrafficKind =
  | 'jam'
  | 'accident'
  | 'construction'
  | 'road_closure'
  | 'hazard'
  | 'weather';

export interface TrafficIncident {
  id: string;
  kind: TrafficKind;
  lat: number;
  lon: number;
  severity: 1 | 2 | 3;
  delay_s: number | null;
  reported_at_ms: number;
  expires_at_ms: number;
  source: string;
}

export function listTraffic(bbox: string, signal?: AbortSignal): Promise<TrafficIncident[]> {
  return requestJson<TrafficIncident[]>(
    `/v1/traffic?bbox=${encodeURIComponent(bbox)}`,
    {},
    signal,
  );
}

export type PlaceKind =
  | 'fuel'
  | 'charging'
  | 'food'
  | 'parking'
  | 'lodging'
  | 'shop'
  | 'attraction'
  | 'other';

export interface Place {
  id: string;
  name: string;
  kind: PlaceKind;
  lat: number;
  lon: number;
  address: string | null;
}

export function listPlaces(
  query: string,
  bbox?: string,
  signal?: AbortSignal,
): Promise<Place[]> {
  const params = new URLSearchParams({ q: query, limit: '10' });
  if (bbox !== undefined) {
    params.set('bbox', bbox);
  }
  return requestJson<Place[]>(`/v1/search?${params.toString()}`, {}, signal);
}

export type PlaceCategory =
  | 'fuel'
  | 'charging'
  | 'lodging'
  | 'food'
  | 'restroom'
  | 'planned_stop'
  | 'other';

export interface UpcomingPlace {
  id: string;
  name: string;
  category: PlaceCategory;
  lat: number;
  lon: number;
  distance_m: number;
  eta_s?: number | null;
}

export interface UpcomingResponse {
  route: Route;
  places: UpcomingPlace[];
}

/** Next fuel/charging, sleep, food and restroom stops along a route. */
export function fetchUpcomingPlaces(params: {
  waypoints: TripPoint[];
  vehicleKind: VehicleKind;
  travelledM?: number;
  plannedStops?: UpcomingPlace[];
}): Promise<UpcomingResponse> {
  return requestJson<UpcomingResponse>('/v1/route/upcoming', {
    method: 'POST',
    body: JSON.stringify({
      waypoints: params.waypoints,
      vehicle_kind: params.vehicleKind,
      travelled_m: params.travelledM ?? 0,
      planned_stops: (params.plannedStops ?? []).map((place) => ({
        id: place.id,
        name: place.name,
        category: 'planned_stop',
        lat: place.lat,
        lon: place.lon,
      })),
    }),
  });
}

/** Adds a stop after the origin and re-plans without clearing the route. */
export function insertRouteStop(
  waypoints: TripPoint[],
  stop: { lat: number; lon: number },
): Promise<Route> {
  return requestJson<Route>('/v1/route/insert-stop', {
    method: 'POST',
    body: JSON.stringify({
      waypoints,
      stop: { ...stop, altitude_m: null, timestamp_ms: Date.now() },
    }),
  });
}

export interface Bookmark {
  id: string;
  name: string;
  lat: number;
  lon: number;
  created_at_ms: number;
}

export interface KvValue {
  owner: string;
  namespace: string;
  key: string;
  value: string;
  updated_at_ms: number;
}

/** Reads one value from the personal KV store; `null` when it does not exist. */
export async function getKvValue(
  owner: string,
  namespace: string,
  key: string,
): Promise<KvValue | null> {
  try {
    return await requestJson<KvValue>(`/v1/kv/${namespace}/${key}`, {
      headers: { 'x-owner-id': owner },
    });
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) {
      return null;
    }
    throw error;
  }
}

/** Writes one value to the personal KV store. */
export function putKvValue(
  owner: string,
  namespace: string,
  key: string,
  value: string,
): Promise<KvValue> {
  return requestJson<KvValue>(`/v1/kv/${namespace}/${key}`, {
    method: 'PUT',
    headers: { 'x-owner-id': owner },
    body: JSON.stringify({ value }),
  });
}
