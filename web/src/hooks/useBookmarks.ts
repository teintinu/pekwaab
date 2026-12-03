import { useCallback, useEffect, useState } from 'react';
import { getKvValue, putKvValue, type Bookmark } from '../api';
import { deviceId } from '../flags';
import { validateBookmark } from '../wasm';
import { newId } from '../id';

const STORAGE_KEY = 'pekwaab.bookmarks.v1';
const NAMESPACE = 'bookmarks';
const KEY = 'index';

function loadLocal(): Bookmark[] {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (raw === null) {
      return [];
    }
    const parsed = JSON.parse(raw) as unknown;
    return Array.isArray(parsed) ? (parsed as Bookmark[]).slice(0, 500) : [];
  } catch {
    return [];
  }
}

function saveLocal(bookmarks: Bookmark[]): void {
  window.localStorage.setItem(STORAGE_KEY, JSON.stringify(bookmarks.slice(0, 500)));
}

export interface BookmarksState {
  bookmarks: Bookmark[];
  syncError: boolean;
  add: (point: { lat: number; lon: number }, name: string) => Promise<boolean>;
  remove: (id: string) => Promise<void>;
}

/** Saved places: local first, synced through the personal KV namespace when online. */
export function useBookmarks(online: boolean): BookmarksState {
  const [bookmarks, setBookmarks] = useState<Bookmark[]>(loadLocal);
  const [syncError, setSyncError] = useState(false);
  const owner = deviceId();

  const persist = useCallback(
    async (next: Bookmark[]) => {
      setBookmarks(next);
      saveLocal(next);
      if (!online) {
        return;
      }
      try {
        await putKvValue(owner, NAMESPACE, KEY, JSON.stringify(next));
        setSyncError(false);
      } catch {
        setSyncError(true);
      }
    },
    [online, owner],
  );

  useEffect(() => {
    if (!online) {
      return;
    }
    let active = true;
    getKvValue(owner, NAMESPACE, KEY)
      .then((remote) => {
        if (!active || remote === null) {
          return;
        }
        const parsed = JSON.parse(remote.value) as unknown;
        if (!Array.isArray(parsed)) {
          return;
        }
        const merged = new Map<string, Bookmark>();
        for (const bookmark of [...(parsed as Bookmark[]), ...loadLocal()]) {
          if (typeof bookmark.id === 'string') {
            merged.set(bookmark.id, bookmark);
          }
        }
        const next = [...merged.values()].sort((a, b) => b.created_at_ms - a.created_at_ms);
        setBookmarks(next);
        saveLocal(next);
      })
      .catch(() => setSyncError(true));
    return () => {
      active = false;
    };
  }, [online, owner]);

  const add = useCallback(
    async (point: { lat: number; lon: number }, name: string) => {
      const bookmark: Bookmark = {
        id: newId(),
        name: name.trim(),
        lat: point.lat,
        lon: point.lon,
        created_at_ms: Date.now(),
      };
      const valid = await validateBookmark(JSON.stringify(bookmark)).catch(() => false);
      if (!valid) {
        return false;
      }
      await persist([bookmark, ...bookmarks].slice(0, 500));
      return true;
    },
    [bookmarks, persist],
  );

  const remove = useCallback(
    async (id: string) => {
      await persist(bookmarks.filter((bookmark) => bookmark.id !== id));
    },
    [bookmarks, persist],
  );

  return { bookmarks, syncError, add, remove };
}
