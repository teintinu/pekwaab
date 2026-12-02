import { useCallback, useEffect, useRef, useState } from 'react';
import { reportHazard, type HazardKind } from '../api';
import {
  addPendingHazardReport,
  deletePendingHazardReport,
  listPendingHazardReports,
  MAX_UPLOAD_ATTEMPTS,
  putPendingHazardReport,
  retryDelayMs,
  type PendingHazardReport,
} from '../offline/hazardQueue';
import { createIdempotencyKey } from '../offline/idempotency';

export interface HazardQueue {
  pendingCount: number;
  failedCount: number;
  syncing: boolean;
  lastSyncedAt: number | null;
  enqueue: (
    kind: HazardKind,
    lat: number,
    lon: number,
    idempotencyKey?: string,
  ) => Promise<void>;
  syncNow: () => void;
}

/**
 * TODO(wasm): this queue policy (oldest-first replay, 5-attempt cap, backoff) is a
 * temporary TypeScript implementation. Move it to `crates/domain-wasm`
 * (`Hazard::new_with_key`, `SyncOfflineHazards`) when the package is integrated.
 */
function isDue(report: PendingHazardReport, now: number): boolean {
  if (report.lastAttemptAt === null) {
    return true;
  }
  return now >= report.lastAttemptAt + retryDelayMs(report.attempts);
}

export function useHazardQueue(
  online: boolean,
  onSynced: (count: number) => void,
): HazardQueue {
  const [pending, setPending] = useState<PendingHazardReport[]>([]);
  const [syncing, setSyncing] = useState(false);
  const [lastSyncedAt, setLastSyncedAt] = useState<number | null>(null);
  const syncingRef = useRef(false);
  const onSyncedRef = useRef(onSynced);

  useEffect(() => {
    onSyncedRef.current = onSynced;
  }, [onSynced]);

  const refresh = useCallback(async () => {
    try {
      setPending(await listPendingHazardReports());
    } catch {
      setPending([]);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const flush = useCallback(
    async (force: boolean) => {
      if (syncingRef.current || !navigator.onLine) {
        return;
      }
      syncingRef.current = true;
      setSyncing(true);
      let synced = 0;
      try {
        const queued = await listPendingHazardReports();
        for (const report of queued) {
          if (!force && report.attempts >= MAX_UPLOAD_ATTEMPTS) {
            continue;
          }
          if (!force && !isDue(report, Date.now())) {
            break;
          }
          try {
            await reportHazard(
              { kind: report.kind, lat: report.lat, lon: report.lon },
              { idempotencyKey: report.idempotencyKey },
            );
            await deletePendingHazardReport(report.idempotencyKey);
            synced += 1;
          } catch {
            await putPendingHazardReport({
              ...report,
              attempts: report.attempts + 1,
              lastAttemptAt: Date.now(),
            });
            break;
          }
        }
      } catch {
        // IndexedDB is unavailable; the next refresh leaves the current state intact.
      } finally {
        await refresh();
        if (synced > 0) {
          setLastSyncedAt(Date.now());
          onSyncedRef.current(synced);
        }
        syncingRef.current = false;
        setSyncing(false);
      }
    },
    [refresh],
  );

  const nextAutoReport = pending.find((report) => report.attempts < MAX_UPLOAD_ATTEMPTS);

  useEffect(() => {
    if (!online || nextAutoReport === undefined) {
      return;
    }
    const delay = nextAutoReport.lastAttemptAt === null
      ? 0
      : nextAutoReport.lastAttemptAt + retryDelayMs(nextAutoReport.attempts) - Date.now();
    if (delay <= 0) {
      void flush(false);
      return;
    }
    const timer = window.setTimeout(() => {
      void flush(false);
    }, delay);
    return () => window.clearTimeout(timer);
  }, [online, nextAutoReport, flush]);

  const enqueue = useCallback(
    async (
      kind: HazardKind,
      lat: number,
      lon: number,
      idempotencyKey: string = createIdempotencyKey(),
    ) => {
      const report: PendingHazardReport = {
        idempotencyKey,
        createdAt: Date.now(),
        kind,
        lat,
        lon,
        attempts: 0,
        lastAttemptAt: null,
      };
      await addPendingHazardReport(report);
      setPending((current) =>
        [...current, report].sort((a, b) => a.createdAt - b.createdAt),
      );
    },
    [],
  );

  const syncNow = useCallback(() => {
    void flush(true);
  }, [flush]);

  return {
    pendingCount: pending.length,
    failedCount: pending.filter((report) => report.attempts >= MAX_UPLOAD_ATTEMPTS).length,
    syncing,
    lastSyncedAt,
    enqueue,
    syncNow,
  };
}
