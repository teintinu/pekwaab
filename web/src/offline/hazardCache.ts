import type { Hazard } from '../api';
import { parseBbox } from '../geo';
import { isHazardKind } from '../hazards';
import { jsonByteSize, registerAreaCache, syncCachedAreaAssets } from './assets';

const STORAGE_KEY = 'pekwaab.hazard-cache.v1';
const MAX_AREAS = 8;

export interface CachedHazardArea {
  bbox: string;
  hazards: Hazard[];
  updatedAt: number;
}

interface HazardCacheFile {
  areas: CachedHazardArea[];
}

function isHazard(value: unknown): value is Hazard {
  if (typeof value !== 'object' || value === null) {
    return false;
  }
  const hazard = value as Record<string, unknown>;
  return (
    typeof hazard.id === 'string' &&
    typeof hazard.kind === 'string' &&
    isHazardKind(hazard.kind) &&
    typeof hazard.lat === 'number' &&
    typeof hazard.lon === 'number' &&
    typeof hazard.reported_at_ms === 'number' &&
    typeof hazard.expires_at_ms === 'number' &&
    typeof hazard.confidence === 'number' &&
    typeof hazard.confirmations === 'number' &&
    typeof hazard.denials === 'number'
  );
}

function isCachedArea(value: unknown): value is CachedHazardArea {
  if (typeof value !== 'object' || value === null) {
    return false;
  }
  const area = value as Record<string, unknown>;
  return (
    typeof area.bbox === 'string' &&
    typeof area.updatedAt === 'number' &&
    Array.isArray(area.hazards) &&
    area.hazards.every(isHazard)
  );
}

function readFile(): HazardCacheFile {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (raw === null) {
      return { areas: [] };
    }
    const parsed: unknown = JSON.parse(raw);
    if (typeof parsed !== 'object' || parsed === null) {
      return { areas: [] };
    }
    const areas = (parsed as Record<string, unknown>).areas;
    if (!Array.isArray(areas)) {
      return { areas: [] };
    }
    return { areas: areas.filter(isCachedArea) };
  } catch {
    return { areas: [] };
  }
}

function writeFile(file: HazardCacheFile): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(file));
  } catch {
    // Storage may be full or unavailable; caching is best-effort.
  }
}

export function cacheHazards(bbox: string, hazards: Hazard[]): number {
  const updatedAt = Date.now();
  const file = readFile();
  const areas = file.areas.filter((area) => area.bbox !== bbox);
  areas.unshift({ bbox, hazards, updatedAt });
  const kept = areas.slice(0, MAX_AREAS);
  writeFile({ areas: kept });
  const parsed = parseBbox(bbox);
  if (parsed !== null) {
    registerAreaCache('hazards', parsed, jsonByteSize(hazards));
  }
  syncCachedAreaAssets('hazards', kept.map((area) => area.bbox));
  return updatedAt;
}

export function readCachedHazards(bbox: string): CachedHazardArea | null {
  const areas = readFile().areas;
  const exact = areas.find((area) => area.bbox === bbox);
  if (exact !== undefined) {
    return exact;
  }
  return areas.reduce<CachedHazardArea | null>(
    (latest, area) => (latest === null || area.updatedAt > latest.updatedAt ? area : latest),
    null,
  );
}


/** Removes the cached hazards of one area, used when its library asset is deleted. */
export function removeCachedHazards(bbox: string): void {
  const file = readFile();
  const areas = file.areas.filter((area) => area.bbox !== bbox);
  if (areas.length !== file.areas.length) {
    writeFile({ areas });
  }
}

export function clearHazardCache(): void {
  try {
    window.localStorage.removeItem(STORAGE_KEY);
  } catch {
    // Nothing to clear if storage is unavailable.
  }
}
