import { CircleDollarSign } from 'lucide-react';
import { useEffect, useState } from 'react';
import { estimateTolls, type Route, type TollEstimate } from '../api';
import { useI18n } from '../i18n/useI18n';
import { Panel } from './ui';

interface Props {
  route: Route | null;
  online: boolean;
}

/** Estimated toll plazas for the current route; the vehicle category defaults to car in v0.0.1. */
export function TollsPanel({ route, online }: Props) {
  const { t } = useI18n();
  const [estimate, setEstimate] = useState<TollEstimate | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (route === null || route.geometry.length < 2 || !online) {
      setEstimate(null);
      return;
    }
    const controller = new AbortController();
    setLoading(true);
    estimateTolls(
      [route.geometry[0], route.geometry[route.geometry.length - 1]],
      'car',
      undefined,
      controller.signal,
    )
      .then((result) => {
        if (!controller.signal.aborted) setEstimate(result.tolls);
      })
      .catch(() => undefined)
      .finally(() => {
        if (!controller.signal.aborted) setLoading(false);
      });
    return () => controller.abort();
  }, [route, online]);

  if (route === null || (estimate === null && !loading)) return null;
  const total =
    estimate === null
      ? null
      : estimate.total_cents === 0
        ? null
        : new Intl.NumberFormat(undefined, {
            style: 'currency',
            currency: estimate.currency ?? 'BRL',
          }).format(estimate.total_cents / 100);

  return (
    <Panel title={t('route.tolls')} icon={CircleDollarSign}>
      {loading ? (
        <p className="text-xs text-slate-500 dark:text-slate-400">…</p>
      ) : estimate === null ? null : (
        <div className="space-y-1.5 text-xs">
          <div className="flex justify-between gap-2">
            <span className="text-slate-500 dark:text-slate-400">
              {estimate.plazas.length} {t('route.tollPlazas')}
            </span>
            <span className="font-semibold text-slate-900 dark:text-slate-50">
              {total ?? t('route.tollUnknown')}
            </span>
          </div>
          {estimate.unknown_count > 0 && (
            <p className="text-[11px] text-amber-700 dark:text-amber-400">
              {estimate.unknown_count} {t('route.tollUnknownHint')}
            </p>
          )}
          <ul className="max-h-40 space-y-1 overflow-y-auto">
            {estimate.plazas.map(({ plaza, distance_m }) => (
              <li key={plaza.id} className="flex items-center justify-between gap-2">
                <span className="truncate text-slate-700 dark:text-slate-200">{plaza.name}</span>
                <span className="shrink-0 text-slate-400">{Math.round(distance_m / 1000)} km</span>
              </li>
            ))}
          </ul>
        </div>
      )}
    </Panel>
  );
}
