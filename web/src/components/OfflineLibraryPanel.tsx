import {
  HardDrive,
  LoaderCircle,
  Map as MapIcon,
  Package,
  Route as RouteIcon,
  Trash2,
  TriangleAlert,
  TrafficCone,
  X,
  type LucideIcon,
} from 'lucide-react';
import {
  useEffect,
  useId,
  useMemo,
  useRef,
  useState,
  useSyncExternalStore,
  type KeyboardEvent as ReactKeyboardEvent,
} from 'react';
import { errorMessage } from '../api';
import type { SimpleKey } from '../i18n/en';
import { useI18n } from '../i18n/useI18n';
import {
  getLibrarySnapshot,
  listAssets,
  subscribeLibrary,
  type LibraryAsset,
} from '../offline/library';
import { planRemoval } from '../offline/assets';
import { applyRemovalPlan } from '../offline/removal';
import type { OfflineAssetKind, RemovalPlan } from '../wasm';
import { Button, Panel } from './ui';

const KIND_ICON: Record<OfflineAssetKind, LucideIcon> = {
  map_area: MapIcon,
  route: RouteIcon,
  hazards: TriangleAlert,
  traffic: TrafficCone,
  other: Package,
};

const KIND_LABEL: Record<OfflineAssetKind, SimpleKey> = {
  map_area: 'offline.library.kind.mapArea',
  route: 'offline.library.kind.route',
  hazards: 'offline.library.kind.hazards',
  traffic: 'offline.library.kind.traffic',
  other: 'offline.library.kind.other',
};

const FOCUSABLE =
  'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), ' +
  'textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

interface PendingRemoval {
  plan: RemovalPlan;
  items: LibraryAsset[];
}

interface OfflineLibraryPanelProps {
  onNotify: (message: string) => void;
  onRouteRemoved: () => void;
}

interface RemovalDialogProps {
  pending: PendingRemoval;
  removing: boolean;
  error: string | null;
  onCancel: () => void;
  onConfirm: () => void;
}

function RemovalDialog({
  pending,
  removing,
  error,
  onCancel,
  onConfirm,
}: RemovalDialogProps) {
  const { t, format } = useI18n();
  const titleId = useId();
  const descriptionId = useId();
  const dialogRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const previous =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;
    dialogRef.current?.focus();
    return () => previous?.focus();
  }, []);

  const handleKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'Escape') {
      if (!removing) {
        event.preventDefault();
        onCancel();
      }
      return;
    }
    if (event.key !== 'Tab') {
      return;
    }
    const focusable = Array.from(
      dialogRef.current?.querySelectorAll<HTMLElement>(FOCUSABLE) ?? [],
    );
    if (focusable.length === 0) {
      return;
    }
    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    if (
      event.shiftKey &&
      (document.activeElement === first || document.activeElement === dialogRef.current)
    ) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  };

  const targetLabel =
    pending.items.find((asset) => asset.id === pending.plan.target_id)?.label ?? '';

  return (
    <div
      className="fixed inset-0 z-[1200] flex items-end justify-center bg-slate-950/50 p-3 sm:items-center"
      onClick={(event) => {
        if (event.target === event.currentTarget && !removing) {
          onCancel();
        }
      }}
    >
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        aria-describedby={descriptionId}
        tabIndex={-1}
        onKeyDown={handleKeyDown}
        className="max-h-[85dvh] w-full max-w-md overflow-y-auto rounded-2xl border border-slate-200 bg-white p-4 shadow-xl outline-none dark:border-slate-700 dark:bg-slate-900"
      >
        <div className="flex items-start justify-between gap-2">
          <h2
            id={titleId}
            className="text-sm font-semibold text-slate-900 dark:text-slate-50"
          >
            {t('offline.library.deleteTitle', { label: targetLabel })}
          </h2>
          <button
            type="button"
            onClick={onCancel}
            disabled={removing}
            aria-label={t('offline.library.closeAria')}
            className="rounded-lg p-1 text-slate-500 transition hover:bg-slate-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-emerald-600 disabled:opacity-50 dark:text-slate-400 dark:hover:bg-slate-800"
          >
            <X className="size-4" aria-hidden="true" />
          </button>
        </div>

        <p
          id={descriptionId}
          className="mt-1 text-[11px] leading-snug text-slate-500 dark:text-slate-400"
        >
          {t('offline.library.deleteIntro')}
        </p>

        <ul className="mt-2 divide-y divide-slate-200 rounded-xl border border-slate-200 dark:divide-slate-800 dark:border-slate-800">
          {pending.items.map((asset) => {
            const Icon = KIND_ICON[asset.kind];
            return (
              <li key={asset.id} className="flex items-center gap-2 px-2.5 py-2">
                <Icon
                  className="size-4 shrink-0 text-slate-500 dark:text-slate-400"
                  aria-hidden="true"
                />
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-xs font-medium text-slate-800 dark:text-slate-100">
                    {asset.label}
                  </span>
                  <span className="block text-[10px] text-slate-500 dark:text-slate-400">
                    {t(KIND_LABEL[asset.kind])}
                  </span>
                </span>
                <span className="shrink-0 text-[11px] tabular-nums text-slate-600 dark:text-slate-300">
                  {format.fileSize(asset.size_bytes)}
                </span>
              </li>
            );
          })}
        </ul>

        {pending.plan.affected_routes.length > 0 && (
          <section className="mt-3">
            <h3 className="text-[11px] font-semibold tracking-wide text-slate-600 uppercase dark:text-slate-300">
              {t('offline.library.deleteRoutes')}
            </h3>
            <ul className="mt-1 list-inside list-disc text-[11px] text-slate-600 dark:text-slate-300">
              {pending.plan.affected_routes.map((routeLabel, index) => (
                <li key={`${routeLabel}-${index}`}>{routeLabel}</li>
              ))}
            </ul>
          </section>
        )}

        {pending.plan.warnings.length > 0 && (
          <section className="mt-3">
            <h3 className="text-[11px] font-semibold tracking-wide text-slate-600 uppercase dark:text-slate-300">
              {t('offline.library.deleteWarnings')}
            </h3>
            <ul className="mt-1 space-y-1 text-[11px] text-amber-800 dark:text-amber-300">
              {pending.plan.warnings.map((warning, index) => (
                <li key={`${warning}-${index}`}>{warning}</li>
              ))}
            </ul>
          </section>
        )}

        <p className="mt-3 rounded-xl bg-slate-100 px-3 py-2 text-sm font-semibold tabular-nums text-slate-900 dark:bg-slate-950/60 dark:text-slate-50">
          {t('offline.library.deleteTotal', {
            size: format.fileSize(pending.plan.total_bytes),
          })}
        </p>

        {error !== null && (
          <p
            role="alert"
            className="mt-2 text-[11px] font-medium text-rose-700 dark:text-rose-400"
          >
            {error}
          </p>
        )}

        <div className="mt-3 flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
          <Button variant="secondary" onClick={onCancel} disabled={removing}>
            {t('common.cancel')}
          </Button>
          <Button
            variant="danger"
            onClick={onConfirm}
            disabled={removing}
            aria-busy={removing}
          >
            {removing ? (
              <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
            ) : (
              <Trash2 className="size-4" aria-hidden="true" />
            )}
            {removing
              ? t('offline.library.deleting')
              : t('offline.library.deleteConfirm')}
          </Button>
        </div>
      </div>
    </div>
  );
}

export function OfflineLibraryPanel({
  onNotify,
  onRouteRemoved,
}: OfflineLibraryPanelProps) {
  const { t, format } = useI18n();
  const assets = useSyncExternalStore(subscribeLibrary, getLibrarySnapshot);
  const [pending, setPending] = useState<PendingRemoval | null>(null);
  const [planningId, setPlanningId] = useState<string | null>(null);
  const [removing, setRemoving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const sorted = useMemo(
    () =>
      [...assets].sort(
        (a, b) =>
          b.last_used_at_ms - a.last_used_at_ms || a.label.localeCompare(b.label),
      ),
    [assets],
  );

  const total = useMemo(
    () => assets.reduce((sum, asset) => sum + asset.size_bytes, 0),
    [assets],
  );

  const requestRemoval = async (asset: LibraryAsset) => {
    if (planningId !== null || removing) {
      return;
    }
    setError(null);
    setPlanningId(asset.id);
    try {
      const plan = await planRemoval(asset.id);
      const byId = new Map(listAssets().map((entry) => [entry.id, entry]));
      const items = plan.remove_ids
        .map((id) => byId.get(id))
        .filter((entry): entry is LibraryAsset => entry !== undefined);
      setPending({ plan, items });
    } catch (planError) {
      setError(errorMessage(planError, t));
    } finally {
      setPlanningId(null);
    }
  };

  const cancelRemoval = () => {
    if (removing) {
      return;
    }
    setPending(null);
    setError(null);
  };

  const confirmRemoval = async () => {
    if (pending === null || removing) {
      return;
    }
    setRemoving(true);
    setError(null);
    try {
      const removesRoute = pending.items.some((asset) => asset.kind === 'route');
      await applyRemovalPlan(pending.plan);
      setPending(null);
      onNotify(
        t('offline.library.deleted', {
          size: format.fileSize(pending.plan.total_bytes),
        }),
      );
      if (removesRoute) {
        onRouteRemoved();
      }
    } catch (removeError) {
      setError(errorMessage(removeError, t));
    } finally {
      setRemoving(false);
    }
  };

  return (
    <Panel title={t('offline.library.panel')} icon={HardDrive}>
      <p className="text-[11px] leading-snug text-slate-500 dark:text-slate-400">
        {t('offline.library.description')}
      </p>
      <p className="mt-1 text-xs font-semibold tabular-nums text-slate-700 dark:text-slate-200">
        {t('offline.library.total', { size: format.fileSize(total) })}
      </p>

      {sorted.length === 0 ? (
        <div className="mt-3 rounded-xl border border-dashed border-slate-300 px-3 py-4 text-center dark:border-slate-700">
          <HardDrive
            className="mx-auto size-5 text-slate-400 dark:text-slate-500"
            aria-hidden="true"
          />
          <p className="mt-1.5 text-xs font-medium text-slate-700 dark:text-slate-200">
            {t('offline.library.empty')}
          </p>
          <p className="mt-0.5 text-[11px] leading-snug text-slate-500 dark:text-slate-400">
            {t('offline.library.emptyHint')}
          </p>
        </div>
      ) : (
        <ul
          aria-label={t('offline.library.listAria')}
          className="mt-2 divide-y divide-slate-200 dark:divide-slate-800"
        >
          {sorted.map((asset) => {
            const Icon = KIND_ICON[asset.kind];
            const planning = planningId === asset.id;
            return (
              <li key={asset.id} className="flex items-start gap-2 py-2.5">
                <Icon
                  className="mt-0.5 size-4 shrink-0 text-slate-500 dark:text-slate-400"
                  aria-hidden="true"
                />
                <div className="min-w-0 flex-1">
                  <p className="truncate text-xs font-medium text-slate-800 dark:text-slate-100">
                    {asset.label}
                  </p>
                  <p className="text-[10px] text-slate-500 dark:text-slate-400">
                    {asset.kind === 'map_area' && asset.meta.tileCount !== undefined
                      ? `${t(KIND_LABEL[asset.kind])} · ${t('offline.library.tiles', {
                          count: asset.meta.tileCount,
                        })}`
                      : t(KIND_LABEL[asset.kind])}
                  </p>
                  <p className="text-[10px] leading-snug text-slate-500 dark:text-slate-400">
                    {t('offline.library.lastUsed', {
                      relative: format.relativeTime(asset.last_used_at_ms),
                      absolute: format.dateTime(asset.last_used_at_ms),
                    })}
                  </p>
                </div>
                <div className="flex shrink-0 flex-col items-end gap-1">
                  <span className="text-[11px] tabular-nums text-slate-600 dark:text-slate-300">
                    {format.fileSize(asset.size_bytes)}
                  </span>
                  <Button
                    size="sm"
                    variant="ghost"
                    disabled={removing || planningId !== null}
                    aria-label={t('offline.library.deleteAria', { label: asset.label })}
                    onClick={() => void requestRemoval(asset)}
                  >
                    {planning ? (
                      <LoaderCircle className="size-3.5 animate-spin" aria-hidden="true" />
                    ) : (
                      <Trash2 className="size-3.5" aria-hidden="true" />
                    )}
                    {t('offline.library.delete')}
                  </Button>
                </div>
              </li>
            );
          })}
        </ul>
      )}

      {pending === null && error !== null && (
        <p
          role="alert"
          className="mt-2 text-[11px] font-medium text-rose-700 dark:text-rose-400"
        >
          {error}
        </p>
      )}

      {pending !== null && (
        <RemovalDialog
          pending={pending}
          removing={removing}
          error={error}
          onCancel={cancelRemoval}
          onConfirm={() => void confirmRemoval()}
        />
      )}
    </Panel>
  );
}
