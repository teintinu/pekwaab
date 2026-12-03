import {
  CloudUpload,
  LoaderCircle,
  Radio,
  RefreshCw,
  TriangleAlert,
} from 'lucide-react';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  errorMessage,
  isRetryableApiError,
  planRoute,
  putVehicle,
  reportHazard,
  voteHazard,
  type HazardKind,
  type HazardVote,
  type Route,
} from './api';
import { ConnectionBadge } from './components/ConnectionBadge';
import { HazardReportPanel } from './components/HazardReportPanel';
import { LanguageSelector } from './components/LanguageSelector';
import { MapCanvas } from './components/MapCanvas';
import { OfflineLibraryPanel } from './components/OfflineLibraryPanel';
import { OfflinePanel } from './components/OfflinePanel';
import { HazardAlertBanner } from './components/HazardAlertBanner';
import { RoutePlannerPanel } from './components/RoutePlannerPanel';
import { Toast, type ToastTone } from './components/Toast';
import { VehicleForm } from './components/VehicleForm';
import { DrivingHUD } from './components/DrivingHUD';
import { TollsPanel } from './components/TollsPanel';
import { VehicleGlyph } from './components/VehicleGlyph';
import { activeVehicle, loadGarage, saveGarage, selectVehicle, upsertVehicle, type Garage } from './garage';
import { CURRENCIES, fetchBrlRate, loadMoney, saveMoney, RATE_MAX_AGE_MS, type MoneySettings } from './money';
import { loadUnits, saveUnits, type UnitSettings } from './units';
import {
  pathDistanceMeters,
  pointsBbox,
  type Bbox,
  type LatLon,
} from './geo';
import { useGeolocation, type TrackPoint } from './hooks/useGeolocation';
import { useI18n } from './i18n/useI18n';
import { deviceId } from './flags';
import { useHazardQueue } from './hooks/useHazardQueue';
import { useFeatureFlags } from './hooks/useFeatureFlags';
import { useHazardAlerts } from './hooks/useHazardAlerts';
import type { Hazard } from './api';
import { useBookmarks } from './hooks/useBookmarks';
import { useHazards } from './hooks/useHazards';
import { usePeerSwarm } from './hooks/usePeerSwarm';
import type { SwarmMessage } from './swarm/PeerSwarm';
import { isHazardKind } from './hazards';
import { useTraffic } from './hooks/useTraffic';
import { useOnlineStatus } from './hooks/useOnlineStatus';
import { clearCachedData } from './offline/clearCachedData';
import { createIdempotencyKey } from './offline/idempotency';
import { preloadRoute } from './offline/preload';

const ROUTE_PRELOAD_BUCKET = 20;
const APP_VERSION = '0.0.1';

interface ToastState {
  message: string;
  tone: ToastTone;
}

export default function App() {
  const { t, tn, format } = useI18n();
  const online = useOnlineStatus();
  const tracker = useGeolocation();
  const distanceM = useMemo(() => pathDistanceMeters(tracker.points), [tracker.points]);

  const [bbox, setBbox] = useState<Bbox | null>(null);
  const featureFlags = useFeatureFlags();
  const {
    hazards,
    status: hazardsStatus,
    error: hazardsError,
    source: hazardsSource,
    updatedAt: hazardsUpdatedAt,
    reload: reloadHazards,
  } = useHazards(bbox, online);
  const traffic = useTraffic(bbox, online);
  const [peerHazards, setPeerHazards] = useState<Hazard[]>([]);
  const handlePeerMessage = useCallback((message: SwarmMessage) => {
    if (message.kind !== 'hazard') {
      return;
    }
    const candidate = message.payload as Partial<Hazard> | null;
    if (
      candidate === null ||
      typeof candidate.id !== 'string' ||
      typeof candidate.kind !== 'string' ||
      !isHazardKind(candidate.kind) ||
      typeof candidate.lat !== 'number' ||
      typeof candidate.lon !== 'number'
    ) {
      return;
    }
    setPeerHazards((current) =>
      current.some((hazard) => hazard.id === candidate.id)
        ? current
        : [...current, candidate as Hazard].slice(-50),
    );
  }, []);
  const bookmarks = useBookmarks(online);
  const swarm = usePeerSwarm(
    tracker.latest,
    tracker.tracking,
    online,
    deviceId(),
    handlePeerMessage,
  );
  const shownHazards = useMemo(() => {
    const known = new Set(hazards.map((hazard) => hazard.id));
    return [...hazards, ...peerHazards.filter((hazard) => !known.has(hazard.id))];
  }, [hazards, peerHazards]);
  const hazardAlerts = useHazardAlerts(shownHazards, tracker.points, tracker.latest, tracker.tracking);

  const [reportPoint, setReportPoint] = useState<LatLon | null>(null);
  const [plannedRoute, setPlannedRoute] = useState<Route | null>(null);
  const [mainRoute, setMainRoute] = useState<Route | null>(null);
  const [placeInfo, setPlaceInfo] = useState<{ lat: number; lon: number; name: string; address: string } | null>(null);
  const [simulatedPoint, setSimulatedPoint] = useState<TrackPoint | null>(null);
  const [travelMode, setTravelMode] = useState<'car' | 'walk' | 'bike'>(
    () => (localStorage.getItem('pekwaab.travelMode.v1') as 'car' | 'walk' | 'bike') ?? 'car',
  );
  const stopSpeed = travelMode === 'walk' ? 0.8 : travelMode === 'bike' ? 1.5 : 3;
  const [stoppedMs, setStoppedMs] = useState(0);
  const displayLatest = simulatedPoint ?? tracker.latest;

  useEffect(() => {
    if (!tracker.tracking && simulatedPoint === null) return;
    const timer = window.setInterval(() => {
      if ((displayLatest?.speedKmh ?? 0) < stopSpeed) {
        setStoppedMs((current) => current + 1000);
      }
    }, 1000);
    return () => window.clearInterval(timer);
  }, [tracker.tracking, simulatedPoint, displayLatest, stopSpeed]);
  const [cacheEpoch, setCacheEpoch] = useState(0);
  const [toast, setToast] = useState<ToastState | null>(null);
  const [garage, setGarage] = useState<Garage>(() => loadGarage());
  const [vehicleSetup, setVehicleSetup] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [languageChosen, setLanguageChosen] = useState(() => localStorage.getItem('pekwaab.lang') !== null);
  const [money, setMoney] = useState<MoneySettings>(loadMoney);
  const [units, setUnits] = useState<UnitSettings>(loadUnits);
  const [offlineWidthKm, setOfflineWidthKm] = useState(() => Number(localStorage.getItem('pekwaab.offlineWidthKm') ?? 0));
  const [rateStatus, setRateStatus] = useState<'idle' | 'loading' | 'error'>('idle');
  const [settingsTab, setSettingsTab] = useState<'general' | 'vehicles' | 'offline' | 'advanced'>('general');
  const [editingVehicleId, setEditingVehicleId] = useState<string | null>(null);
  const [addingVehicle, setAddingVehicle] = useState(false);
  const [showInternal, setShowInternal] = useState(
    () => localStorage.getItem('pekwaab.internal.v1') === 'true',
  );
  const isAlpha = window.location.hostname.startsWith('alpha.');
  const toastTimerRef = useRef<number | null>(null);

  const showToast = useCallback((message: string, tone: ToastTone = 'success') => {
    if (toastTimerRef.current !== null) {
      window.clearTimeout(toastTimerRef.current);
    }
    setToast({ message, tone });
    toastTimerRef.current = window.setTimeout(() => {
      setToast(null);
      toastTimerRef.current = null;
    }, 4_500);
  }, []);

  const dismissToast = useCallback(() => {
    if (toastTimerRef.current !== null) {
      window.clearTimeout(toastTimerRef.current);
      toastTimerRef.current = null;
    }
    setToast(null);
  }, []);

  useEffect(
    () => () => {
      if (toastTimerRef.current !== null) {
        window.clearTimeout(toastTimerRef.current);
      }
    },
    [],
  );

  const handleQueueSynced = useCallback(
    (count: number) => {
      reloadHazards();
      showToast(tn('app.synced', count));
    },
    [reloadHazards, showToast, tn],
  );

  const {
    pendingCount,
    failedCount,
    syncing,
    lastSyncedAt,
    enqueue,
    syncNow,
  } = useHazardQueue(online, handleQueueSynced);

  const handleBoundsChange = useCallback((next: Bbox) => setBbox(next), []);
  const handleMapClick = useCallback((point: LatLon) => {
    setPlaceInfo({ ...point, name: 'Local selecionado', address: '' });
    fetch(
      `https://nominatim.openstreetmap.org/reverse?format=jsonv2&lat=${point.lat}&lon=${point.lon}&accept-language=${encodeURIComponent(navigator.language)}`,
      { headers: { Accept: 'application/json' } },
    )
      .then((response) => (response.ok ? response.json() : null))
      .then((result: { display_name?: string } | null) => {
        if (result?.display_name) {
          setPlaceInfo((current) =>
            current === null ? current : { ...current, name: result.display_name ?? current.name, address: result.display_name ?? '' },
          );
        }
      })
      .catch(() => undefined);
  }, []);
  const handleCloseReport = useCallback(() => setReportPoint(null), []);
  const handleDetour = useCallback((route: Route) => {
    setPlannedRoute(route);
  }, []);

  const handleRouteChange = useCallback((route: Route | null) => {
    setPlannedRoute(route);
    setMainRoute(route);
  }, []);

  const addPlaceAsStop = useCallback(async () => {
    if (placeInfo === null) return;
    const from = tracker.latest ?? plannedRoute?.geometry[0];
    if (from === undefined) return;
    try {
      const route = await planRoute([
        { lat: from.lat, lon: from.lon, timestamp_ms: Date.now() },
        { lat: placeInfo.lat, lon: placeInfo.lon, timestamp_ms: Date.now() + 1000 },
      ]);
      setPlannedRoute(route);
      setPlaceInfo(null);
      showToast('Parada adicionada. A rota principal continua guardada.', 'success');
    } catch (requestError) {
      showToast(errorMessage(requestError, t), 'error');
    }
  }, [placeInfo, plannedRoute, tracker.latest, showToast, t]);

  const handleVote = useCallback(
    async (id: string, vote: HazardVote) => {
      try {
        await voteHazard(id, vote);
        reloadHazards();
        showToast(
          vote === 'confirm' ? t('app.hazardConfirmed') : t('app.hazardDenied'),
        );
      } catch (requestError) {
        showToast(errorMessage(requestError, t), 'error');
      }
    },
    [reloadHazards, showToast, t],
  );

  const handleReportSubmit = useCallback(
    async (kind: HazardKind) => {
      if (reportPoint === null) {
        return;
      }
      const idempotencyKey = createIdempotencyKey();
      if (!online) {
        await enqueue(kind, reportPoint.lat, reportPoint.lon, idempotencyKey);
        setReportPoint(null);
        showToast(t('app.hazardQueuedOffline'));
        return;
      }
      try {
        const created = await reportHazard(
          { kind, lat: reportPoint.lat, lon: reportPoint.lon },
          { idempotencyKey },
        );
        if (created !== null) {
          swarm.broadcast({
            id: `hazard-${created.id}`,
            kind: 'hazard',
            payload: created,
            ttlMs: 3_600_000,
          });
        }
        setReportPoint(null);
        reloadHazards();
        showToast(t('app.hazardReported'));
      } catch (requestError) {
        if (isRetryableApiError(requestError)) {
          await enqueue(kind, reportPoint.lat, reportPoint.lon, idempotencyKey);
          setReportPoint(null);
          showToast(t('app.hazardQueuedApi'));
          return;
        }
        throw requestError;
      }
    },
    [enqueue, online, reloadHazards, reportPoint, showToast, swarm, t],
  );

  const handleClearCachedData = useCallback(() => {
    void clearCachedData()
      .then(() => {
        reloadHazards();
        setCacheEpoch((current) => current + 1);
        showToast(t('app.cacheCleared'));
      })
      .catch(() => showToast(t('app.cacheClearFailed'), 'error'));
  }, [reloadHazards, showToast, t]);

  const routeBbox = useMemo(() => pointsBbox(tracker.points), [tracker.points]);
  const routeBucket = Math.floor(tracker.points.length / ROUTE_PRELOAD_BUCKET);
  const lastRouteBucketRef = useRef(-1);

  useEffect(() => {
    if (!tracker.tracking) {
      return;
    }
    reloadHazards();
  }, [tracker.tracking, reloadHazards]);

  useEffect(() => {
    if (!online || !tracker.tracking || routeBbox === null) {
      return;
    }
    if (lastRouteBucketRef.current === routeBucket) {
      return;
    }
    lastRouteBucketRef.current = routeBucket;
    void preloadRoute(tracker.points);
  }, [online, routeBbox, routeBucket, tracker.points, tracker.tracking]);

  useEffect(() => {
    if (!online || tracker.tracking || routeBbox === null) {
      return;
    }
    void preloadRoute(tracker.points);
  }, [online, routeBbox, tracker.points, tracker.tracking]);

  const hazardsBusy = hazardsStatus === 'idle' || hazardsStatus === 'loading';
  const hazardsLabel = hazardsBusy
    ? t('hazards.loading')
    : hazardsStatus === 'error' || hazardsSource === null
      ? t('hazards.unavailable')
      : hazards.length === 0
        ? t('hazards.none')
        : tn('hazards.count', hazards.length);
  const hazardsFreshness =
    hazardsUpdatedAt === null
      ? null
      : hazardsSource === 'cached'
        ? t('hazards.cachedAt', { time: format.clockTime(hazardsUpdatedAt) })
        : t('hazards.updatedAt', { time: format.clockTime(hazardsUpdatedAt) });

  useEffect(() => {
    if (money.currency === 'BRL') return;
    const stale = money.updatedAt === undefined || Date.now() - money.updatedAt > RATE_MAX_AGE_MS;
    if (!stale) return;
    let cancelled = false;
    setRateStatus('loading');
    void fetchBrlRate(money.currency).then((rate) => {
      if (cancelled || rate === null) { if (!cancelled) setRateStatus('error'); return; }
      const next = { ...money, brlRate: rate, updatedAt: Date.now() };
      setMoney(next);
      saveMoney(next);
      setRateStatus('idle');
    });
    return () => { cancelled = true; };
  }, [money.currency]);

  const activeGarageVehicle = activeVehicle(garage);
  if (activeGarageVehicle === null && !languageChosen) {
    return (
      <div className="flex min-h-dvh items-center justify-center bg-slate-100 px-4 py-8 text-slate-900 dark:bg-slate-950 dark:text-slate-100">
        <div className="w-full max-w-sm space-y-5 text-center">
          <img src="/icon.svg" alt="" width={56} height={56} className="mx-auto size-14 rounded-2xl shadow-sm" />
          <div>
            <h1 className="text-xl font-semibold tracking-tight">{t('common.language')}</h1>
            <p className="mt-1 text-sm text-slate-600 dark:text-slate-300">{t('app.tagline')}</p>
          </div>
          <div className="flex justify-center">
            <LanguageSelector onChosen={() => setLanguageChosen(true)} />
          </div>
        </div>
      </div>
    );
  }
  if (activeGarageVehicle === null || vehicleSetup) {
    return (
      <div className="min-h-dvh bg-slate-100 px-4 py-8 text-slate-900 dark:bg-slate-950 dark:text-slate-100">
        <div className="mx-auto max-w-xl space-y-4">
          <div className="flex items-center justify-between gap-3">
            <img src="/icon.svg" alt="" width={44} height={44} className="size-11 rounded-2xl" />
            <LanguageSelector />
          </div>
          <h1 className="text-2xl font-semibold tracking-tight">{t('vehicle.onboardingTitle')}</h1>
          <p className="text-sm text-slate-600 dark:text-slate-300">{t('vehicle.onboardingLead')}</p>
          <VehicleForm
            online={online}
            onSaved={(profile, label, style) => {
              setGarage((current) => upsertVehicle(current, profile, label, style));
              setVehicleSetup(false);
            }}
          />
          {activeGarageVehicle !== null && (
            <button
              type="button"
              onClick={() => setVehicleSetup(false)}
              className="text-xs font-medium text-slate-500 underline-offset-2 hover:underline dark:text-slate-400"
            >
              {t('common.cancel')}
            </button>
          )}
        </div>
      </div>
    );
  }

  return (
    <div className="flex min-h-dvh flex-col bg-slate-100 text-slate-900 md:h-dvh md:flex-row md:overflow-hidden dark:bg-slate-950 dark:text-slate-100">
      <aside className="order-2 w-full shrink-0 border-t border-slate-200 bg-slate-50 px-4 py-5 md:order-1 md:h-full md:w-[360px] md:overflow-y-auto md:border-t-0 md:border-r lg:w-[400px] dark:border-slate-800 dark:bg-slate-900/70">
        <header className="mb-4 flex items-center gap-2">
          <button
            type="button"
            onClick={() => setSettingsOpen(true)}
            aria-label="Configurações"
            className="shrink-0 rounded-2xl focus:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600"
          >
            <img src="/icon.svg" alt="" width={40} height={40} className="size-10 rounded-2xl shadow-sm" />
          </button>
          <ConnectionBadge online={online} />
          {pendingCount > 0 && (
            <span
              aria-label={t('app.pendingAria', { count: pendingCount })}
              className="inline-flex items-center gap-1 rounded-full bg-amber-100 px-2 py-0.5 text-[11px] font-medium text-amber-900 dark:bg-amber-500/15 dark:text-amber-300"
            >
              <CloudUpload className="size-3" aria-hidden="true" />
              {t('app.pendingBadge', { count: pendingCount })}
            </span>
          )}
          <div className="ml-auto">
            <LanguageSelector />
          </div>
        </header>

        <div className="space-y-4">
          <HazardAlertBanner
            alert={hazardAlerts.alert}
            muted={hazardAlerts.muted}
            onMutedChange={hazardAlerts.setMuted}
          />
          <RoutePlannerPanel
            online={online}
            tracking={tracker.tracking}
            latest={tracker.latest}
            cacheEpoch={cacheEpoch}
            bookmarks={bookmarks.bookmarks}
            garage={garage}
            onGarageChange={setGarage}
            onAddVehicle={() => setVehicleSetup(true)}
            travelMode={travelMode}
            onTravelModeChange={(mode) => {
              setTravelMode(mode);
              localStorage.setItem('pekwaab.travelMode.v1', mode);
            }}
            onRouteChange={handleRouteChange}
            onDetour={handleDetour}
            onSimulatedPoint={setSimulatedPoint}
          />
          <TollsPanel route={plannedRoute} online={online} />
        </div>

        <footer className="mt-5 space-y-1 text-[11px] leading-snug text-slate-500 dark:text-slate-400">
          <p>{t('app.mapCredit')}</p>
          <p>{t('app.footerVersion', { version: APP_VERSION })}</p>
        </footer>
      </aside>

      <main className="relative order-1 h-[60dvh] min-h-[360px] w-full md:order-2 md:h-full md:min-h-0 md:flex-1">
        <MapCanvas
          hazards={shownHazards}
          traffic={traffic.incidents}
          track={tracker.points}
          route={plannedRoute}
          focus={null}
          latest={tracker.latest}
          tracking={tracker.tracking}
          locationPermission={tracker.permission}
          locationError={tracker.error}
          onRequestLocation={tracker.start}
          reportPoint={reportPoint}
          onBoundsChange={handleBoundsChange}
          onMapClick={handleMapClick}
          onVote={handleVote}
        />

        {placeInfo !== null && (
          <div className="absolute inset-x-3 bottom-24 z-[960] mx-auto max-w-md rounded-2xl border border-slate-200 bg-white/95 p-3 shadow-xl backdrop-blur dark:border-slate-700 dark:bg-slate-900/95">
            <p className="text-sm font-semibold text-slate-900 dark:text-slate-50">{placeInfo.name}</p>
            {placeInfo.address !== '' && (
              <p className="mt-0.5 line-clamp-2 text-[11px] text-slate-500 dark:text-slate-400">{placeInfo.address}</p>
            )}
            <div className="mt-2 flex flex-wrap gap-2">
              <button type="button" onClick={() => void addPlaceAsStop()} className="rounded-full bg-emerald-700 px-3 py-1.5 text-xs font-semibold text-white dark:bg-emerald-500 dark:text-emerald-950">
                Adicionar como próxima parada
              </button>
              <button
                type="button"
                onClick={() => {
                  setReportPoint({ lat: placeInfo.lat, lon: placeInfo.lon });
                  setPlaceInfo(null);
                }}
                className="rounded-full border border-slate-300 px-3 py-1.5 text-xs dark:border-slate-700"
              >
                Reportar perigo
              </button>
              <button type="button" onClick={() => setPlaceInfo(null)} className="ml-auto text-xs text-slate-500">
                {t('common.cancel')}
              </button>
            </div>
          </div>
        )}

        {mainRoute !== null && plannedRoute !== mainRoute && (
          <button
            type="button"
            onClick={() => setPlannedRoute(mainRoute)}
            className="absolute left-1/2 top-20 z-[960] -translate-x-1/2 rounded-full bg-white/95 px-3 py-1.5 text-xs font-semibold text-emerald-800 shadow-lg dark:bg-slate-900/95 dark:text-emerald-300"
          >
            Voltar à rota principal
          </button>
        )}

        <DrivingHUD
          tracking={tracker.tracking}
          speedKmh={displayLatest?.speedKmh ?? null}
          altitudeM={displayLatest?.altitudeM ?? null}
          accuracyM={displayLatest?.accuracyM ?? null}
          distanceM={distanceM}
          route={plannedRoute}
          stoppedMs={stoppedMs}
          onStart={tracker.start}
          onStop={tracker.stop}
        />

        <div className="pointer-events-none absolute inset-x-0 top-0 z-[900] flex items-start justify-between gap-2 p-3">
          <div
            role="status"
            aria-live="polite"
            className="pointer-events-auto flex items-center gap-2 rounded-full border border-slate-200/80 bg-white/90 px-3 py-1.5 text-xs font-medium text-slate-700 shadow-sm backdrop-blur dark:border-slate-700/80 dark:bg-slate-900/90 dark:text-slate-200"
          >
            {hazardsBusy ? (
              <LoaderCircle
                className="size-3.5 animate-spin text-emerald-700 dark:text-emerald-400"
                aria-hidden="true"
              />
            ) : (
              <TriangleAlert
                className="size-3.5 text-amber-600 dark:text-amber-400"
                aria-hidden="true"
              />
            )}
            <span className="flex flex-col leading-tight">
              <span>{hazardsLabel}</span>
              {hazardsFreshness !== null && (
                <span
                  className={`text-[10px] font-normal ${
                    hazardsSource === 'cached'
                      ? 'text-amber-700 dark:text-amber-400'
                      : 'text-slate-500 dark:text-slate-400'
                  }`}
                >
                  {hazardsFreshness}
                </span>
              )}
            </span>
            {hazardsError !== null && (
              <button
                type="button"
                onClick={reloadHazards}
                aria-label={t('hazards.retryAria')}
                title={hazardsError ?? t('hazards.retryAria')}
                className="rounded-full p-0.5 text-slate-500 transition hover:bg-slate-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-emerald-600 dark:text-slate-400 dark:hover:bg-slate-800"
              >
                <RefreshCw className="size-3.5" aria-hidden="true" />
              </button>
            )}
          </div>
          {swarm.peers > 0 && (
            <div
              className="pointer-events-auto flex items-center gap-1.5 rounded-full border border-emerald-200/80 bg-emerald-50/90 px-2.5 py-1 text-[11px] font-medium text-emerald-800 shadow-sm backdrop-blur dark:border-emerald-500/30 dark:bg-emerald-500/10 dark:text-emerald-200"
              title={swarm.cell ?? undefined}
            >
              <Radio className="size-3.5" aria-hidden="true" />
              {t('p2p.peers', { count: swarm.peers })}
            </div>
          )}
        </div>

        {reportPoint !== null && (
          <div className="absolute top-14 left-3 z-[1000]">
            <HazardReportPanel
              point={reportPoint}
              onClose={handleCloseReport}
              onSubmit={handleReportSubmit}
            />
          </div>
        )}

        {toast !== null && (
          <Toast message={toast.message} tone={toast.tone} onDismiss={dismissToast} />
        )}
      </main>
      {settingsOpen && (
        <div className="fixed inset-0 z-[1200] flex items-start justify-center overflow-y-auto bg-slate-950/50 p-4 backdrop-blur-sm">
          <div className="mt-8 w-full max-w-2xl rounded-2xl bg-slate-100 shadow-2xl dark:bg-slate-950">
            <div className="flex items-center justify-between border-b border-slate-200 px-4 py-3 dark:border-slate-800">
              <h2 className="text-lg font-semibold">Configurações</h2>
              <button type="button" onClick={() => { setSettingsOpen(false); setAddingVehicle(false); setEditingVehicleId(null); }} className="rounded-full border border-slate-300 px-3 py-1 text-xs dark:border-slate-700">{t('common.cancel')}</button>
            </div>
            <div className="flex gap-1 overflow-x-auto border-b border-slate-200 px-3 py-2 text-xs dark:border-slate-800">
              {([['general', 'Geral'], ['vehicles', 'Veículos'], ['offline', 'Offline'], ['advanced', 'Avançado']] as const).map(([tab, label]) => (
                <button key={tab} type="button" onClick={() => setSettingsTab(tab)} className={`rounded-full px-3 py-1.5 font-medium ${settingsTab === tab ? 'bg-emerald-700 text-white' : 'text-slate-600 hover:bg-slate-200 dark:text-slate-300 dark:hover:bg-slate-800'}`}>{label}</button>
              ))}
            </div>
            <div className="max-h-[70vh] space-y-3 overflow-y-auto p-4">
              {settingsTab === 'general' && (
                <>
                  <div className="flex items-center justify-between rounded-xl border border-slate-200 bg-white p-3 text-xs dark:border-slate-700 dark:bg-slate-900"><span className="font-semibold">Idioma</span><LanguageSelector /></div>
                  <div className="space-y-2 rounded-xl border border-slate-200 bg-white p-3 text-xs dark:border-slate-700 dark:bg-slate-900">
                    <p className="font-semibold">Unidades de medida</p>
                    <div className="grid grid-cols-2 gap-2">
                      <label>Distância<select value={units.distance} onChange={(event) => { const next = { ...units, distance: event.target.value as UnitSettings['distance'] }; setUnits(next); saveUnits(next); }} className="mt-1 w-full rounded-lg border border-slate-200 bg-white px-2 py-1.5 dark:border-slate-700 dark:bg-slate-950"><option value="auto">Automático</option><option value="km">Quilômetros</option><option value="mi">Milhas</option></select></label>
                      <label>Consumo<select value={units.consumption} onChange={(event) => { const next = { ...units, consumption: event.target.value as UnitSettings['consumption'] }; setUnits(next); saveUnits(next); }} className="mt-1 w-full rounded-lg border border-slate-200 bg-white px-2 py-1.5 dark:border-slate-700 dark:bg-slate-950"><option value="l_per_100km">L/100 km</option><option value="l_per_km">L/km</option><option value="km_per_l">km/L</option></select></label>
                    </div>
                  </div>
                  <div className="space-y-2 rounded-xl border border-slate-200 bg-white p-3 text-xs dark:border-slate-700 dark:bg-slate-900">
                    <p className="font-semibold">Moeda de referência</p>
                    <div className="grid grid-cols-2 gap-2">
                      <label>Moeda<select value={money.currency} onChange={(event) => { const next = { ...money, currency: event.target.value }; setMoney(next); saveMoney(next); }} className="mt-1 w-full rounded-lg border border-slate-200 bg-white px-2 py-1.5 dark:border-slate-700 dark:bg-slate-950">{CURRENCIES.map((currency) => <option key={currency} value={currency}>{currency}</option>)}</select></label>
                      <label>Taxa (1 BRL =)<input type="number" min="0.0001" step="0.0001" value={money.brlRate} onChange={(event) => { const rate = Number(event.target.value); if (!Number.isFinite(rate) || rate <= 0) return; const next = { ...money, brlRate: rate }; setMoney(next); saveMoney(next); }} className="mt-1 w-full rounded-lg border border-slate-200 bg-white px-2 py-1.5 dark:border-slate-700 dark:bg-slate-950" /></label>
                    </div>
                    <p className="text-[11px] text-slate-500 dark:text-slate-400">Indicador: 1 BRL = {money.brlRate} {money.currency}.</p>
                    <button
                      type="button"
                      disabled={rateStatus === 'loading'}
                      onClick={() => {
                        setRateStatus('loading');
                        void fetchBrlRate(money.currency).then((rate) => {
                          if (rate === null) { setRateStatus('error'); return; }
                          const next = { ...money, brlRate: rate, updatedAt: Date.now() };
                          setMoney(next); saveMoney(next); setRateStatus('idle');
                        });
                      }}
                      className="rounded-full border border-slate-300 px-2 py-1 text-[11px] disabled:opacity-50 dark:border-slate-700"
                    >
                      {rateStatus === 'loading' ? 'Atualizando…' : 'Atualizar taxa agora'}
                    </button>
                    <p className="text-[10px] text-slate-500 dark:text-slate-400">
                      {rateStatus === 'error' ? 'Não foi possível atualizar; usando a taxa manual.' : money.updatedAt ? `Taxa atualizada em ${new Date(money.updatedAt).toLocaleString()}.` : 'Taxa manual.'}
                    </p>
                  </div>
                  <div className="space-y-2 rounded-xl border border-slate-200 bg-white p-3 text-xs dark:border-slate-700 dark:bg-slate-900">
                    <p className="font-semibold">Mapa offline da rota</p>
                    <label>Largura do corredor<select value={offlineWidthKm} onChange={(event) => { const value = Number(event.target.value); setOfflineWidthKm(value); localStorage.setItem('pekwaab.offlineWidthKm', String(value)); }} className="mt-1 w-full rounded-lg border border-slate-200 bg-white px-2 py-1.5 dark:border-slate-700 dark:bg-slate-950"><option value={0}>0 km — somente online</option><option value={10}>10 km</option><option value={30}>30 km</option><option value={50}>50 km</option></select></label>
                  </div>
                </>
              )}
              {settingsTab === 'vehicles' && (
                <>
                  <div className="space-y-2">
                    {garage.vehicles.map((vehicle) => (
                      <div key={vehicle.id} className={`flex items-center gap-2 rounded-xl border bg-white p-2.5 text-xs dark:bg-slate-900 ${vehicle.id === garage.activeId ? 'border-emerald-500' : 'border-slate-200 dark:border-slate-700'}`}>
                        <span className="size-3 rounded-full" style={{ backgroundColor: vehicle.color ?? '#0f766e' }} />
                        <VehicleGlyph icon={vehicle.icon} />
                        <span className="min-w-0 flex-1 truncate font-medium text-slate-800 dark:text-slate-100">{vehicle.label}</span>
                        {vehicle.id !== garage.activeId && <button type="button" className="rounded-full bg-emerald-700 px-2 py-1 text-[11px] text-white" onClick={async () => { if (online) await putVehicle(vehicle.profile).catch(() => null); setGarage(selectVehicle(garage, vehicle.id)); }}>Usar</button>}
                        <button type="button" className="rounded-full border border-slate-300 px-2 py-1 text-[11px]" onClick={async () => { if (online) await putVehicle(vehicle.profile).catch(() => null); setEditingVehicleId(vehicle.id); setAddingVehicle(false); }}>Editar</button>
                        <button type="button" className="rounded-full border border-rose-300 px-2 py-1 text-[11px] text-rose-700" onClick={() => { const next = { ...garage, vehicles: garage.vehicles.filter((item) => item.id !== vehicle.id) }; if (next.activeId === vehicle.id) next.activeId = next.vehicles[0]?.id ?? null; setGarage(next); saveGarage(next); }}>Remover</button>
                      </div>
                    ))}
                  </div>
                  {!addingVehicle && editingVehicleId === null && <button type="button" className="w-full rounded-xl border border-dashed border-emerald-600 px-3 py-2 text-xs font-medium text-emerald-700" onClick={() => { setAddingVehicle(true); setEditingVehicleId(null); }}>+ Adicionar veículo</button>}
                  {(addingVehicle || editingVehicleId !== null) && <VehicleForm key={editingVehicleId ?? 'new'} online={online} initialLabel={garage.vehicles.find((item) => item.id === editingVehicleId)?.label} initialIcon={garage.vehicles.find((item) => item.id === editingVehicleId)?.icon} initialModel={garage.vehicles.find((item) => item.id === editingVehicleId)?.model} onSaved={(profile, label, style) => { setGarage((current) => upsertVehicle(current, profile, label, style, editingVehicleId ?? undefined)); setAddingVehicle(false); setEditingVehicleId(null); }} />}
                </>
              )}
              {settingsTab === 'offline' && <OfflinePanel online={online} bbox={bbox} showOfflineMap={featureFlags.flags.offline_map_download !== false} pendingCount={pendingCount} failedCount={failedCount} syncing={syncing} lastSyncedAt={lastSyncedAt} hazardsSource={hazardsSource} hazardsUpdatedAt={hazardsUpdatedAt} onSyncNow={syncNow} onClearCachedData={handleClearCachedData} />}
              {settingsTab === 'advanced' && (
                <>
                  {isAlpha && <label className="flex items-center gap-2 rounded-xl border border-slate-200 bg-white px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"><input type="checkbox" checked={showInternal} onChange={(event) => { setShowInternal(event.target.checked); localStorage.setItem('pekwaab.internal.v1', String(event.target.checked)); }} />Mostrar dados internos (alfa)</label>}
                  {isAlpha && showInternal && <OfflineLibraryPanel onNotify={showToast} onRouteRemoved={() => setCacheEpoch((current) => current + 1)} />}
                </>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
