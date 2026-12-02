import { isBbox, type Bbox } from '../geo';
import type { OfflineAsset, OfflineAssetKind } from '../wasm';

/**
 * Registry of everything downloaded for offline use.
 *
 * The Rust domain only sees the asset fields in `OfflineAsset`; `meta` stays in this module and
 * holds what deletion needs in the browser (tile bboxes, cache keys, route labels). Entries are
 * persisted as one JSON document and exposed through `useSyncExternalStore`-compatible functions,
 * so every component that lists the library re-renders after a write.
 */
const STORAGE_KEY = 'pekwaab.offline.assets.v1';
const STORAGE_VERSION = 1;

export interface OfflineAssetMeta {
  /** Area covered by a map download, used to regenerate the cached tile URLs. */
  bbox?: Bbox;
  /** Zooms the map download used; a subset of tile zooms for future formats. */
  zooms?: readonly number[];
  tileCount?: number;
  /** Route plan asset: destination shown in the label when a route is recreated. */
  destinationLabel?: string;
  /** Domain coverage of a saved route, used to link it to containing map areas. */
  coverageBbox?: Bbox;
}

/** One registry entry: the domain asset plus browser-only metadata. */
export interface LibraryAsset extends OfflineAsset {
  meta: OfflineAssetMeta;
}

interface LibraryFile {
  version: number;
  assets: LibraryAsset[];
}

type Listener = () => void;

const KINDS: readonly OfflineAssetKind[] = [
  'map_area',
  'route',
  'hazards',
  'traffic',
  'other',
];

const listeners = new Set<Listener>();
let snapshot: readonly LibraryAsset[] | null = null;
let storageListenerAttached = false;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isKind(value: unknown): value is OfflineAssetKind {
  return typeof value === 'string' && (KINDS as readonly string[]).includes(value);
}

function parseMeta(value: unknown): OfflineAssetMeta {
  if (!isRecord(value)) {
    return {};
  }
  const meta: OfflineAssetMeta = {};
  if (isBbox(value.bbox)) {
    meta.bbox = value.bbox;
  }
  if (isBbox(value.coverageBbox)) {
    meta.coverageBbox = value.coverageBbox;
  }
  if (Array.isArray(value.zooms)) {
    const zooms = [
      ...new Set(
        value.zooms.filter(
          (zoom): zoom is number =>
            typeof zoom === 'number' && Number.isInteger(zoom) && zoom >= 0 && zoom <= 24,
        ),
      ),
    ];
    if (zooms.length > 0) {
      meta.zooms = zooms;
    }
  }
  if (typeof value.tileCount === 'number' && Number.isFinite(value.tileCount)) {
    meta.tileCount = Math.max(0, Math.round(value.tileCount));
  }
  if (typeof value.destinationLabel === 'string' && value.destinationLabel.trim() !== '') {
    meta.destinationLabel = value.destinationLabel;
  }
  return meta;
}

function parseAsset(value: unknown): LibraryAsset | null {
  if (!isRecord(value)) {
    return null;
  }
  const { id, kind, label } = value;
  if (typeof id !== 'string' || id.trim() === '') {
    return null;
  }
  if (!isKind(kind)) {
    return null;
  }
  if (typeof label !== 'string' || label.trim() === '') {
    return null;
  }
  const size =
    typeof value.size_bytes === 'number' && Number.isFinite(value.size_bytes)
      ? Math.max(0, Math.round(value.size_bytes))
      : 0;
  const lastUsed =
    typeof value.last_used_at_ms === 'number' && Number.isFinite(value.last_used_at_ms)
      ? Math.max(0, Math.round(value.last_used_at_ms))
      : 0;
  const dependencies = Array.isArray(value.dependencies)
    ? [
        ...new Set(
          value.dependencies.filter(
            (dependency): dependency is string =>
              typeof dependency === 'string' && dependency !== '' && dependency !== id,
          ),
        ),
      ]
    : [];
  return {
    id,
    kind,
    label,
    size_bytes: size,
    last_used_at_ms: lastUsed,
    dependencies,
    meta: parseMeta(value.meta),
  };
}

function readFromStorage(): LibraryAsset[] {
  try {
    if (typeof window === 'undefined') {
      return [];
    }
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (raw === null) {
      return [];
    }
    const parsed: unknown = JSON.parse(raw);
    const entries = Array.isArray(parsed)
      ? parsed
      : isRecord(parsed) && Array.isArray(parsed.assets)
        ? parsed.assets
        : [];
    const assets: LibraryAsset[] = [];
    const seen = new Set<string>();
    for (const entry of entries) {
      const asset = parseAsset(entry);
      if (asset !== null && !seen.has(asset.id)) {
        seen.add(asset.id);
        assets.push(asset);
      }
    }
    return assets;
  } catch {
    return [];
  }
}

function current(): readonly LibraryAsset[] {
  snapshot ??= readFromStorage();
  return snapshot;
}

function persist(assets: readonly LibraryAsset[]): void {
  try {
    if (typeof window === 'undefined') {
      return;
    }
    const file: LibraryFile = { version: STORAGE_VERSION, assets: [...assets] };
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(file));
  } catch {
    // Private browsing or a full quota: the registry still works for this session.
  }
}

function notify(): void {
  for (const listener of [...listeners]) {
    listener();
  }
}

function commit(assets: readonly LibraryAsset[]): void {
  snapshot = [...assets];
  persist(snapshot);
  notify();
}

/** Everything in the library, in insertion order. Subscribe with `subscribeLibrary`. */
export function listAssets(): readonly LibraryAsset[] {
  return current();
}

export function getAsset(id: string): LibraryAsset | null {
  return current().find((asset) => asset.id === id) ?? null;
}

export function totalBytes(): number {
  return current().reduce((sum, asset) => sum + asset.size_bytes, 0);
}

/** Inserts or replaces one asset. Metadata is stored separately from the domain fields. */
export function upsertAsset(asset: OfflineAsset, meta: OfflineAssetMeta = {}): void {
  const normalized: LibraryAsset = {
    id: asset.id,
    kind: asset.kind,
    label: asset.label,
    size_bytes: Math.max(0, Math.round(asset.size_bytes)),
    last_used_at_ms: Math.max(0, Math.round(asset.last_used_at_ms)),
    dependencies: [...new Set(asset.dependencies.filter((dependency) => dependency !== asset.id))],
    meta,
  };
  const existing = current();
  const index = existing.findIndex((entry) => entry.id === asset.id);
  if (index === -1) {
    commit([...existing, normalized]);
    return;
  }
  commit(existing.map((entry) => (entry.id === asset.id ? normalized : entry)));
}

/** Marks one or more assets as used now; missing ids are ignored. */
export function touchAssets(ids: readonly string[], at = Date.now()): void {
  const wanted = new Set(ids);
  if (wanted.size === 0) {
    return;
  }
  let changed = false;
  const next = current().map((asset) => {
    if (!wanted.has(asset.id) || asset.last_used_at_ms === at) {
      return asset;
    }
    changed = true;
    return { ...asset, last_used_at_ms: at };
  });
  if (changed) {
    commit(next);
  }
}

export function touchAsset(id: string, at = Date.now()): void {
  touchAssets([id], at);
}

export function removeAssets(ids: readonly string[]): void {
  const wanted = new Set(ids);
  if (wanted.size === 0) {
    return;
  }
  const next = current().filter((asset) => !wanted.has(asset.id));
  if (next.length !== current().length) {
    commit(next);
  }
}

/**
 * Replaces the dependency list of one asset, writing only when it really changed. Used when a new
 * map area makes a route or a cached hazards/traffic area depend on it.
 */
export function setDependencies(id: string, dependencies: readonly string[]): void {
  const target = getAsset(id);
  if (target === null) {
    return;
  }
  const next = [...new Set(dependencies.filter((dependency) => dependency !== id))];
  if (
    next.length === target.dependencies.length &&
    next.every((dependency, index) => dependency === target.dependencies[index])
  ) {
    return;
  }
  commit(
    current().map((asset) =>
      asset.id === id ? { ...asset, dependencies: next } : asset,
    ),
  );
}

/** Empties the registry. Used by "Clear cache" after Cache Storage has been cleared. */
export function clearLibrary(): void {
  snapshot = [];
  try {
    if (typeof window !== 'undefined') {
      window.localStorage.removeItem(STORAGE_KEY);
    }
  } catch {
    // Nothing to remove when storage is unavailable.
  }
  notify();
}

function handleStorage(event: StorageEvent): void {
  if (event.key !== null && event.key !== STORAGE_KEY) {
    return;
  }
  snapshot = readFromStorage();
  notify();
}

/** Subscribes React (or any caller) to registry changes, including other tabs' writes. */
export function subscribeLibrary(listener: Listener): () => void {
  listeners.add(listener);
  if (typeof window !== 'undefined' && !storageListenerAttached) {
    window.addEventListener('storage', handleStorage);
    storageListenerAttached = true;
  }
  return () => {
    listeners.delete(listener);
    if (listeners.size === 0 && storageListenerAttached) {
      window.removeEventListener('storage', handleStorage);
      storageListenerAttached = false;
    }
  };
}

/** Snapshot for `useSyncExternalStore`; the reference only changes after a write. */
export function getLibrarySnapshot(): readonly LibraryAsset[] {
  return current();
}
