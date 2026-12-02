import { formatBbox, type Bbox } from '../geo';
import type { RemovalPlan } from '../wasm';
import { removeCachedHazards } from './hazardCache';
import { listAssets, removeAssets } from './library';
import {
  TILE_ZOOMS,
  deleteCachedAreaTiles,
  tileUrlsForBbox,
} from './offlineTiles';
import { clearCachedRoute } from './routeCache';
import { removeCachedTraffic } from './trafficCache';

/**
 * Executes a plan produced by the Rust domain. Tiles shared with a surviving map area are kept, so
 * deleting one area does not silently break another. Cache cleanup is best-effort; the registry
 * entries are always removed last so the library reflects the user's decision.
 */
export async function applyRemovalPlan(plan: RemovalPlan): Promise<void> {
  const removedIds = new Set(plan.remove_ids);
  const assets = listAssets();
  const removed = assets.filter((asset) => removedIds.has(asset.id));
  const survivors = assets.filter((asset) => !removedIds.has(asset.id));

  const removedAreas: { bbox: Bbox; zooms: readonly number[] }[] = [];
  const keepUrls = new Set<string>();
  for (const asset of removed) {
    if (asset.kind === 'map_area' && asset.meta.bbox !== undefined) {
      removedAreas.push({ bbox: asset.meta.bbox, zooms: asset.meta.zooms ?? TILE_ZOOMS });
    }
  }
  for (const asset of survivors) {
    if (asset.kind === 'map_area' && asset.meta.bbox !== undefined) {
      for (const url of tileUrlsForBbox(asset.meta.bbox, asset.meta.zooms ?? TILE_ZOOMS)) {
        keepUrls.add(url);
      }
    }
  }
  if (removedAreas.length > 0) {
    try {
      await deleteCachedAreaTiles(removedAreas, keepUrls);
    } catch {
      // The Cache API may be unavailable; the registry still drops the entries.
    }
  }

  if (removed.some((asset) => asset.kind === 'route')) {
    clearCachedRoute();
  }

  for (const asset of removed) {
    if (asset.meta.bbox === undefined) {
      continue;
    }
    const bboxKey = formatBbox(asset.meta.bbox);
    if (asset.kind === 'hazards') {
      removeCachedHazards(bboxKey);
    } else if (asset.kind === 'traffic') {
      removeCachedTraffic(bboxKey);
    }
  }

  removeAssets(plan.remove_ids);
}
