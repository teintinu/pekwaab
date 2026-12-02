import type { TrafficIncident } from '../api';
import { parseBbox } from '../geo';
import { jsonByteSize, registerAreaCache, syncCachedAreaAssets } from './assets';

const STORAGE_KEY = 'pekwaab.traffic.v1';
const MAX_AREAS = 12;

interface TrafficArea {
  incidents: TrafficIncident[];
  updatedAt: number;
}

type TrafficStore = Record<string, TrafficArea>;

function readStore(): TrafficStore {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (raw === null) {
      return {};
    }
    const parsed: unknown = JSON.parse(raw);
    return typeof parsed === 'object' && parsed !== null ? (parsed as TrafficStore) : {};
  } catch {
    return {};
  }
}

export function cacheTraffic(bboxKey: string, incidents: TrafficIncident[]): number {
  const store = readStore();
  const updatedAt = Date.now();
  store[bboxKey] = { incidents, updatedAt };
  const keys = Object.keys(store);
  if (keys.length > MAX_AREAS) {
    for (const key of keys.slice(0, keys.length - MAX_AREAS)) {
      delete store[key];
    }
  }
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(store));
  } catch {
    // Best-effort: this session still has the network response.
  }
  const parsed = parseBbox(bboxKey);
  if (parsed !== null) {
    registerAreaCache('traffic', parsed, jsonByteSize(incidents));
  }
  syncCachedAreaAssets('traffic', Object.keys(store));
  return updatedAt;
}

export function readCachedTraffic(bboxKey: string): TrafficArea | null {
  return readStore()[bboxKey] ?? null;
}

/** Removes one cached traffic area, used when its library asset is deleted. */
export function removeCachedTraffic(bboxKey: string): void {
  const store = readStore();
  if (!(bboxKey in store)) {
    return;
  }
  delete store[bboxKey];
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(store));
  } catch {
    // Best-effort; the entry is gone for this session either way.
  }
}
