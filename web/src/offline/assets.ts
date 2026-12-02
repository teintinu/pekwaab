import { bboxCenter, bboxContains, formatBbox, type Bbox } from '../geo';
import { UiError } from '../i18n/errors';
import {
  coverageForRoute,
  planOfflineRemoval,
  type OfflineAsset,
  type RemovalPlan,
} from '../wasm';
import type { RoutePlan } from './routeCache';
import {
  getAsset,
  listAssets,
  removeAssets,
  setDependencies,
  touchAssets,
  upsertAsset,
  type LibraryAsset,
} from './library';
import { TILE_ZOOMS } from './offlineTiles';

/** There is one cached route plan at a time, so its asset keeps a stable identity. */
export const ROUTE_ASSET_ID = 'route:current';

const encoder = new TextEncoder();

/** UTF-8 size of a value's JSON form, used as the asset size for JSON-only caches. */
export function jsonByteSize(value: unknown): number {
  try {
    return encoder.encode(JSON.stringify(value)).length;
  } catch {
    return 0;
  }
}

export function mapAreaAssetId(bbox: Bbox, zooms: readonly number[] = TILE_ZOOMS): string {
  return `area:${formatBbox(bbox)}:${zooms.join('-')}`;
}

export function cachedAreaAssetId(kind: 'hazards' | 'traffic', bbox: Bbox): string {
  return `${kind}:${formatBbox(bbox)}`;
}

function bboxArea(bbox: Bbox): number {
  return Math.max(0, bbox.maxLat - bbox.minLat) * Math.max(0, bbox.maxLon - bbox.minLon);
}

/** Map areas whose stored bbox fully contains `bbox`, smallest (tightest) first. */
export function mapAreasContaining(bbox: Bbox): LibraryAsset[] {
  return listAssets()
    .filter(
      (asset) =>
        asset.kind === 'map_area' &&
        asset.meta.bbox !== undefined &&
        bboxContains(asset.meta.bbox, bbox),
    )
    .sort(
      (a, b) =>
        bboxArea(a.meta.bbox as Bbox) - bboxArea(b.meta.bbox as Bbox) ||
        b.last_used_at_ms - a.last_used_at_ms,
    );
}

/**
 * Automatic caches (hazards, traffic) use coordinates as their label: cache writers such as the
 * background route preload have no React context, and the library shows the kind next to it.
 */
function cachedAreaLabel(bbox: Bbox): string {
  const center = bboxCenter(bbox);
  return `${center.lat.toFixed(5)}, ${center.lon.toFixed(5)}`;
}

export interface AreaDownloadRegistration {
  bbox: Bbox;
  label: string;
  bytes: number;
  tileCount: number;
  zooms?: readonly number[];
}

/**
 * Registers a finished map download. Re-downloading the same bbox updates the existing entry
 * instead of duplicating it, and existing routes/caches are re-linked to the new area.
 */
export function registerAreaDownload(input: AreaDownloadRegistration): void {
  const zooms = input.zooms ?? TILE_ZOOMS;
  const id = mapAreaAssetId(input.bbox, zooms);
  const existing = getAsset(id);
  const bytes = input.bytes > 0 ? input.bytes : existing?.size_bytes ?? 0;
  upsertAsset(
    {
      id,
      kind: 'map_area',
      label: input.label,
      size_bytes: bytes,
      last_used_at_ms: Date.now(),
      dependencies: [],
    },
    { bbox: input.bbox, zooms: [...zooms], tileCount: input.tileCount },
  );
  relinkDependencies();
}

/**
 * Registers a cached hazards/traffic area, depending on the tightest map area that contains it.
 * Called by the cache writers so every population path (viewport fetch and route preload) counts.
 */
export function registerAreaCache(
  kind: 'hazards' | 'traffic',
  bbox: Bbox,
  sizeBytes: number,
): void {
  const area = mapAreasContaining(bbox)[0];
  upsertAsset(
    {
      id: cachedAreaAssetId(kind, bbox),
      kind,
      label: cachedAreaLabel(bbox),
      size_bytes: Math.max(0, Math.round(sizeBytes)),
      last_used_at_ms: Date.now(),
      dependencies: area === undefined ? [] : [area.id],
    },
    { bbox },
  );
  if (area !== undefined) {
    // Seeing an area again is a best-effort re-use signal for the downloaded map.
    touchAssets([area.id]);
  }
}

/** Removes registry entries for hazard/traffic areas the bounded cache has evicted. */
export function syncCachedAreaAssets(
  kind: 'hazards' | 'traffic',
  bboxKeys: readonly string[],
): void {
  const keep = new Set(bboxKeys);
  const stale = listAssets()
    .filter(
      (asset) =>
        asset.kind === kind &&
        (asset.meta.bbox === undefined || !keep.has(formatBbox(asset.meta.bbox))),
    )
    .map((asset) => asset.id);
  removeAssets(stale);
}

export interface RouteAssetRegistration {
  label: string;
  destinationLabel: string;
}

/**
 * Registers the saved route plan. Dependencies come from the domain coverage bbox (the same rule
 * the tile download uses) and every map area that fully contains it.
 */
export async function registerRoutePlan(
  plan: RoutePlan,
  registration: RouteAssetRegistration,
): Promise<void> {
  const existing = getAsset(ROUTE_ASSET_ID);
  let coverageBbox: Bbox | undefined = existing?.meta.coverageBbox;
  try {
    const coverage = await coverageForRoute(plan.route.geometry);
    coverageBbox = {
      minLat: coverage.minLat,
      minLon: coverage.minLon,
      maxLat: coverage.maxLat,
      maxLon: coverage.maxLon,
    };
  } catch {
    // Without domain coverage, keep the last known coverage so dependency links survive.
  }
  const dependencies =
    coverageBbox === undefined
      ? (existing?.dependencies ?? [])
      : mapAreasContaining(coverageBbox).map((asset) => asset.id);
  upsertAsset(
    {
      id: ROUTE_ASSET_ID,
      kind: 'route',
      label: registration.label,
      size_bytes: jsonByteSize(plan),
      last_used_at_ms: Date.now(),
      dependencies,
    },
    { destinationLabel: registration.destinationLabel, coverageBbox },
  );
}

/** Touches the saved route and the map areas it depends on when the route is opened or planned. */
export function touchRouteUsage(): void {
  const route = listAssets().find((asset) => asset.kind === 'route');
  if (route === undefined) {
    return;
  }
  touchAssets([route.id, ...route.dependencies]);
}

/** Drops route assets when the cached plan itself is cleared. Map areas are kept. */
export function removeRouteAssets(): void {
  const ids = listAssets()
    .filter((asset) => asset.kind === 'route')
    .map((asset) => asset.id);
  removeAssets(ids);
}

/**
 * Recomputes dependencies of routes and cached areas after a map area was added. Uses the same
 * containment rule as registration, so the planner's dependency graph stays the single source of
 * truth.
 */
function relinkDependencies(): void {
  for (const asset of listAssets()) {
    if (asset.kind === 'route' && asset.meta.coverageBbox !== undefined) {
      setDependencies(
        asset.id,
        mapAreasContaining(asset.meta.coverageBbox).map((area) => area.id),
      );
      continue;
    }
    if (
      (asset.kind === 'hazards' || asset.kind === 'traffic') &&
      asset.meta.bbox !== undefined
    ) {
      const area = mapAreasContaining(asset.meta.bbox)[0];
      setDependencies(asset.id, area === undefined ? [] : [area.id]);
    }
  }
}

function toDomainAsset(asset: LibraryAsset): OfflineAsset {
  return {
    id: asset.id,
    kind: asset.kind,
    label: asset.label,
    size_bytes: asset.size_bytes,
    last_used_at_ms: asset.last_used_at_ms,
    dependencies: [...asset.dependencies],
  };
}

/**
 * Asks the Rust domain what a deletion of `targetId` would remove. Browser state never decides
 * this; the plan is only rendered and later executed by `applyRemovalPlan`.
 */
export async function planRemoval(targetId: string): Promise<RemovalPlan> {
  try {
    return await planOfflineRemoval(listAssets().map(toDomainAsset), targetId);
  } catch {
    throw new UiError('offline.library.planFailed');
  }
}
