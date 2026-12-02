import { CloudUpload, Download, LoaderCircle, RefreshCw, Settings, Trash2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { errorMessage } from '../api';
import type { Bbox } from '../geo';
import type { HazardDataSource } from '../hooks/useHazards';
import { useI18n } from '../i18n/useI18n';
import { registerAreaDownload } from '../offline/assets';
import { mapAreaLabel, routeCorridorLabel } from '../offline/assetLabels';
import { MAX_UPLOAD_ATTEMPTS } from '../offline/hazardQueue';
import {
  downloadAreaTiles,
  downloadRouteTiles,
  tileCountForBbox,
  TILE_ZOOMS,
  type TileProgress,
} from '../offline/offlineTiles';
import { readCachedRoute } from '../offline/routeCache';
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
  const { t, tn, format } = useI18n();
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
      setAreaError(t('offline.noArea'));
      return;
    }
    setAreaStatus('downloading');
    setAreaError(null);
    setAreaTiles(null);
    try {
      const result = await downloadAreaTiles(bbox, setAreaTiles);
      setAreaTiles(result);
      setAreaStatus('done');
      registerAreaDownload({
        bbox,
        zooms: TILE_ZOOMS,
        tileCount: result.total,
        bytes: result.bytes,
        label: mapAreaLabel(bbox, format, t),
      });
    } catch (error) {
      setAreaStatus('error');
      setAreaError(errorMessage(error, t));
    }
  };

  const downloadOfflineMap = async () => {
    const plan = readCachedRoute();
    if (plan === null) {
      setTilesStatus('error');
      setTilesError(t('offline.planRouteFirst'));
      return;
    }
    setTilesStatus('downloading');
    setTilesError(null);
    setTiles(null);
    try {
      const result = await downloadRouteTiles(plan.route.geometry, setTiles);
      setTiles(result);
      setTilesStatus('done');
      registerAreaDownload({
        bbox: result.bbox,
        zooms: TILE_ZOOMS,
        tileCount: result.total,
        bytes: result.bytes,
        label: routeCorridorLabel(plan, format, t),
      });
    } catch (error) {
      setTilesStatus('error');
      setTilesError(errorMessage(error, t));
    }
  };
  const hazardsState =
    hazardsSource === 'live'
      ? t('common.live')
      : hazardsSource === 'cached'
        ? t('common.cached')
        : t('offline.stateNotLoaded');

  return (
    <Panel title={t('offline.panel')} icon={Settings}>
      <div className="space-y-3">
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <CloudUpload
              className="size-4 text-slate-500 dark:text-slate-400"
              aria-hidden="true"
            />
            <div>
              <p className="text-xs font-medium text-slate-700 dark:text-slate-200">
                {t('offline.hazardReports')}
              </p>
              <p className="text-[11px] text-slate-500 dark:text-slate-400">
                {pendingCount === 0
                  ? t('offline.nothingWaiting')
                  : t('offline.waiting', { count: pendingCount })}
              </p>
            </div>
          </div>
          <span
            aria-label={t('app.pendingAria', { count: pendingCount })}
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
            <p className="text-xs font-medium text-slate-700 dark:text-slate-200">
              {t('offline.offlineMap')}
            </p>
          </div>
          <p className="text-[11px] text-slate-500 dark:text-slate-400">
            {areaEstimate === 0
              ? t('offline.moveMap')
              : t('offline.areaEstimate', { count: areaEstimate, max: 2_000 })}
          </p>
          <Button
            variant="secondary"
            disabled={!online || bbox === null || areaStatus === 'downloading'}
            onClick={() => void downloadCurrentArea()}
          >
            {areaStatus === 'downloading' ? (
              <>
                <LoaderCircle className="size-3.5 animate-spin" aria-hidden="true" />
                {t('offline.downloadingArea')}
              </>
            ) : (
              t('offline.downloadArea')
            )}
          </Button>
          {areaTiles !== null ? (
            <p className="text-[11px] text-slate-500 dark:text-slate-400">
              {t('offline.tilesProgress', {
                done: areaTiles.done,
                total: areaTiles.total,
                size: format.megabytes(areaTiles.bytes),
              })}
            </p>
          ) : null}
          {storage !== null && storage.quota > 0 ? (
            <p className="text-[11px] text-slate-500 dark:text-slate-400">
              {t('offline.storageUsed', {
                used: format.megabytes(storage.usage),
                quota: format.gigabytes(storage.quota),
              })}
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
            <p className="text-xs font-medium text-slate-700 dark:text-slate-200">
              {t('offline.routeMap')}
            </p>
          </div>
          <p className="text-[11px] text-slate-500 dark:text-slate-400">
            {t('offline.routeMapDescription', { max: 1_500 })}
          </p>
          <Button
            variant="secondary"
            disabled={!online || tilesStatus === 'downloading'}
            onClick={() => void downloadOfflineMap()}
          >
            {tilesStatus === 'downloading' ? (
              <>
                <LoaderCircle className="size-3.5 animate-spin" aria-hidden="true" />
                {t('offline.downloading')}
              </>
            ) : (
              t('offline.downloadRoute')
            )}
          </Button>
          {tiles !== null ? (
            <p className="text-[11px] text-slate-500 dark:text-slate-400">
              {t('offline.tilesProgress', {
                done: tiles.done,
                total: tiles.total,
                size: format.megabytes(tiles.bytes),
              })}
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
              {t('offline.hazardsState', { state: hazardsState })}
              {hazardsUpdatedAt !== null ? ` · ${format.clockTime(hazardsUpdatedAt)}` : ''}
            </p>
            <p>
              {lastSyncedAt === null
                ? t('offline.noSyncYet')
                : t('offline.lastSync', { time: format.clockTime(lastSyncedAt) })}
            </p>
          </div>
          <Button
            size="sm"
            variant="secondary"
            onClick={onSyncNow}
            disabled={!online || pendingCount === 0 || syncing}
            aria-label={t('offline.syncAria')}
          >
            {syncing ? (
              <LoaderCircle className="size-3.5 animate-spin" aria-hidden="true" />
            ) : (
              <RefreshCw className="size-3.5" aria-hidden="true" />
            )}
            {syncing ? t('offline.syncing') : t('offline.syncNow')}
          </Button>
        </div>

        {failedCount > 0 && (
          <p className="text-[11px] font-medium text-amber-700 dark:text-amber-400">
            {tn('offline.failedReports', failedCount, { attempts: MAX_UPLOAD_ATTEMPTS })}
          </p>
        )}

        <div className="border-t border-slate-200 pt-2 dark:border-slate-800">
          <div className="flex items-center justify-between gap-2">
            <p className="text-[11px] text-slate-500 dark:text-slate-400">
              {t('offline.cachedDescription')}
            </p>
            <Button
              size="sm"
              variant="ghost"
              onClick={onClearCachedData}
              aria-label={t('offline.clearCacheAria')}
            >
              <Trash2 className="size-3.5" aria-hidden="true" />
              {t('offline.clearCache')}
            </Button>
          </div>
          <p className="mt-1 text-[10px] leading-snug text-slate-400 dark:text-slate-500">
            {t('offline.pendingKept')}
          </p>
        </div>
      </div>
    </Panel>
  );
}
