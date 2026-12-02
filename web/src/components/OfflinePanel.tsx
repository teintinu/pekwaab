import { CloudUpload, Download, LoaderCircle, RefreshCw, Settings, Trash2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { downloadAreaTiles, downloadRouteTiles, tileCountForBbox, type TileProgress } from '../offline/offlineTiles';
import { readCachedRoute } from '../offline/routeCache';
import type { Bbox } from '../geo';
import { formatClockTime } from '../format';
import type { HazardDataSource } from '../hooks/useHazards';
import { MAX_UPLOAD_ATTEMPTS } from '../offline/hazardQueue';
import { Button, Panel } from './ui';

interface OfflinePanelProps {
  online: boolean;
  bbox: Bbox | null;
  showOfflineMap: boolean;
  pendingCount: number;
  failedCount: number;
  syncing: boolean;
  lastSyncedAt: number | null;
  hazardsSource: HazardDataSource | null;
  hazardsUpdatedAt: number | null;
  onSyncNow: () => void;
  onClearCachedData: () => void;
}

export function OfflinePanel({
  online,
  bbox,
  showOfflineMap,
  pendingCount,
  failedCount,
  syncing,
  lastSyncedAt,
  hazardsSource,
  hazardsUpdatedAt,
  onSyncNow,
  onClearCachedData,
}: OfflinePanelProps) {
  const [tiles, setTiles] = useState<TileProgress | null>(null);
  const [tilesStatus, setTilesStatus] = useState<'idle' | 'downloading' | 'done' | 'error'>('idle');
  const [tilesError, setTilesError] = useState<string | null>(null);
  const [areaTiles, setAreaTiles] = useState<TileProgress | null>(null);
  const [areaStatus, setAreaStatus] = useState<'idle' | 'downloading' | 'done' | 'error'>('idle');
  const [areaError, setAreaError] = useState<string | null>(null);
  const [storage, setStorage] = useState<{ usage: number; quota: number } | null>(null);

  useEffect(() => {
    let active = true;
    if (!('storage' in navigator) || navigator.storage.estimate === undefined) {
      return undefined;
    }
    navigator.storage
      .estimate()
      .then((estimate) => {
        if (active) {
          setStorage({ usage: estimate.usage ?? 0, quota: estimate.quota ?? 0 });
        }
      })
      .catch(() => undefined);
    return () => {
      active = false;
    };
  }, [tiles, areaTiles]);

  const areaEstimate = bbox === null ? 0 : Math.min(tileCountForBbox(bbox), 2_000);

  const downloadCurrentArea = async () => {
    if (bbox === null) {
      setAreaStatus('error');
      setAreaError('Move the map to the area you want to keep.');
      return;
    }
    setAreaStatus('downloading');
    setAreaError(null);
    setAreaTiles(null);
    try {
      const result = await downloadAreaTiles(bbox, setAreaTiles);
      setAreaTiles(result);
      setAreaStatus('done');
    } catch (error) {
      setAreaStatus('error');
      setAreaError(error instanceof Error ? error.message : 'Download failed.');
    }
  };

  const downloadOfflineMap = async () => {
    const plan = readCachedRoute();
    if (plan === null) {
      setTilesStatus('error');
      setTilesError('Plan and save a route first.');
      return;
    }
    setTilesStatus('downloading');
    setTilesError(null);
    setTiles(null);
    try {
      const result = await downloadRouteTiles(plan.route.geometry, setTiles);
      setTiles(result);
      setTilesStatus('done');
    } catch (error) {
      setTilesStatus('error');
      setTilesError(error instanceof Error ? error.message : 'Download failed.');
    }
  };
  const hazardsState =
    hazardsSource === 'live'
      ? 'Live'
      : hazardsSource === 'cached'
        ? 'Cached'
        : 'Not loaded';

  return (
    <Panel title="Offline and sync" icon={Settings}>
      <div className="space-y-3">
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <CloudUpload
              className="size-4 text-slate-500 dark:text-slate-400"
              aria-hidden="true"
            />
            <div>
              <p className="text-xs font-medium text-slate-700 dark:text-slate-200">
                Hazard reports
              </p>
              <p className="text-[11px] text-slate-500 dark:text-slate-400">
                {pendingCount === 0
                  ? 'Nothing waiting to sync'
                  : `${pendingCount} waiting to sync`}
              </p>
            </div>
          </div>
          <span
            aria-label={`${pendingCount} pending hazard reports`}
            className={`grid min-w-6 place-items-center rounded-full px-1.5 py-0.5 text-[11px] font-semibold tabular-nums ${
              pendingCount > 0
                ? 'bg-amber-100 text-amber-900 dark:bg-amber-500/15 dark:text-amber-300'
                : 'bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-300'
            }`}
          >
            {pendingCount}
          </span>
        </div>

        {showOfflineMap ? (
        <div className="space-y-1.5 rounded-xl border border-slate-200 p-3 dark:border-slate-800">
          <div className="flex items-center gap-2">
            <Download className="size-4 text-slate-500 dark:text-slate-400" aria-hidden="true" />
            <p className="text-xs font-medium text-slate-700 dark:text-slate-200">Offline map</p>
          </div>
          <p className="text-[11px] text-slate-500 dark:text-slate-400">
            {areaEstimate === 0
              ? 'Move the map to choose an area.'
              : `Current area: up to ${areaEstimate} tiles (zooms 11–15, max 2,000).`}
          </p>
          <Button
            variant="secondary"
            disabled={!online || bbox === null || areaStatus === 'downloading'}
            onClick={() => void downloadCurrentArea()}
          >
            {areaStatus === 'downloading' ? (
              <>
                <LoaderCircle className="size-3.5 animate-spin" aria-hidden="true" />
                Downloading area…
              </>
            ) : (
              'Download the visible area'
            )}
          </Button>
          {areaTiles !== null ? (
            <p className="text-[11px] text-slate-500 dark:text-slate-400">
              {areaTiles.done}/{areaTiles.total} tiles ·{' '}
              {(areaTiles.bytes / (1024 * 1024)).toFixed(1)} MB
            </p>
          ) : null}
          {storage !== null && storage.quota > 0 ? (
            <p className="text-[11px] text-slate-500 dark:text-slate-400">
              Storage used: {(storage.usage / (1024 * 1024)).toFixed(1)} MB of{' '}
              {(storage.quota / (1024 * 1024 * 1024)).toFixed(1)} GB
            </p>
          ) : null}
          {areaStatus === 'error' && areaError !== null ? (
            <p className="text-[11px] text-rose-700 dark:text-rose-400" role="alert">
              {areaError}
            </p>
          ) : null}
        </div>
        ) : null}
        {showOfflineMap ? (
        <div className="space-y-1.5 rounded-xl border border-slate-200 p-3 dark:border-slate-800">
          <div className="flex items-center gap-2">
            <Download className="size-4 text-slate-500 dark:text-slate-400" aria-hidden="true" />
            <p className="text-xs font-medium text-slate-700 dark:text-slate-200">Route map</p>
          </div>
          <p className="text-[11px] text-slate-500 dark:text-slate-400">
            Downloads tiles for the saved route corridor (zooms 11–15, up to 1,500 tiles).
          </p>
          <Button
            variant="secondary"
            disabled={!online || tilesStatus === 'downloading'}
            onClick={() => void downloadOfflineMap()}
          >
            {tilesStatus === 'downloading' ? (
              <>
                <LoaderCircle className="size-3.5 animate-spin" aria-hidden="true" />
                Downloading…
              </>
            ) : (
              'Download map for saved route'
            )}
          </Button>
          {tiles !== null ? (
            <p className="text-[11px] text-slate-500 dark:text-slate-400">
              {tiles.done}/{tiles.total} tiles · {(tiles.bytes / (1024 * 1024)).toFixed(1)} MB
            </p>
          ) : null}
          {tilesStatus === 'error' && tilesError !== null ? (
            <p className="text-[11px] text-rose-700 dark:text-rose-400" role="alert">
              {tilesError}
            </p>
          ) : null}
        </div>
        ) : null}

        <div className="flex items-center justify-between gap-2 rounded-xl bg-slate-100 px-3 py-2 dark:bg-slate-950/60">
          <div className="space-y-0.5 text-[11px] text-slate-500 dark:text-slate-400">
            <p>
              Hazards: <span className="font-medium">{hazardsState}</span>
              {hazardsUpdatedAt !== null ? ` · ${formatClockTime(hazardsUpdatedAt)}` : ''}
            </p>
            <p>
              {lastSyncedAt === null
                ? 'No reports synced yet'
                : `Last sync ${formatClockTime(lastSyncedAt)}`}
            </p>
          </div>
          <Button
            size="sm"
            variant="secondary"
            onClick={onSyncNow}
            disabled={!online || pendingCount === 0 || syncing}
            aria-label="Sync pending hazard reports now"
          >
            {syncing ? (
              <LoaderCircle className="size-3.5 animate-spin" aria-hidden="true" />
            ) : (
              <RefreshCw className="size-3.5" aria-hidden="true" />
            )}
            {syncing ? 'Syncing…' : 'Sync now'}
          </Button>
        </div>

        {failedCount > 0 && (
          <p className="text-[11px] font-medium text-amber-700 dark:text-amber-400">
            {failedCount} report{failedCount === 1 ? '' : 's'} stopped after{' '}
            {MAX_UPLOAD_ATTEMPTS} attempts. Use Sync now to retry manually.
          </p>
        )}

        <div className="border-t border-slate-200 pt-2 dark:border-slate-800">
          <div className="flex items-center justify-between gap-2">
            <p className="text-[11px] text-slate-500 dark:text-slate-400">
              Cached map, hazards, route and vehicle profile.
            </p>
            <Button
              size="sm"
              variant="ghost"
              onClick={onClearCachedData}
              aria-label="Clear cached data"
            >
              <Trash2 className="size-3.5" aria-hidden="true" />
              Clear cache
            </Button>
          </div>
          <p className="mt-1 text-[10px] leading-snug text-slate-400 dark:text-slate-500">
            Pending hazard reports are kept.
          </p>
        </div>
      </div>
    </Panel>
  );
}
