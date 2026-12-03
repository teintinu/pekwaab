import { Download } from 'lucide-react';
import { useEffect, useState } from 'react';
import { estimateRoutePack, type RoutePackPlan } from '../api';
import { useI18n } from '../i18n/useI18n';
import { Panel } from './ui';

interface Props {
  routeDistanceM: number;
  online: boolean;
}

/** X km corridor selector; the estimate is served by the domain policy. */
export function RoutePackPanel({ routeDistanceM, online }: Props) {
  const { t, format } = useI18n();
  const [widthKm, setWidthKm] = useState(0);
  const [plan, setPlan] = useState<RoutePackPlan | null>(null);
  const [error, setError] = useState(false);

  useEffect(() => {
    if (!online || widthKm === 0 || routeDistanceM <= 0) {
      setPlan(null);
      return;
    }
    const controller = new AbortController();
    setError(false);
    estimateRoutePack(routeDistanceM, widthKm, 2_000_000_000, controller.signal)
      .then((next) => {
        if (!controller.signal.aborted) setPlan(next);
      })
      .catch(() => {
        if (!controller.signal.aborted) setError(true);
      });
    return () => controller.abort();
  }, [online, routeDistanceM, widthKm]);

  return (
    <Panel title="Mapa offline da rota" icon={Download}>
      <label className="block text-xs text-slate-600 dark:text-slate-300">
        Largura do corredor
        <select
          value={widthKm}
          onChange={(event) => setWidthKm(Number(event.target.value))}
          className="mt-1 w-full rounded-lg border border-slate-200 bg-white px-2 py-1.5 text-sm dark:border-slate-700 dark:bg-slate-900"
        >
          <option value={0}>0 km — somente online</option>
          <option value={10}>10 km</option>
          <option value={30}>30 km</option>
          <option value={50}>50 km</option>
        </select>
      </label>
      {widthKm === 0 ? (
        <p className="mt-2 text-[11px] text-slate-500 dark:text-slate-400">
          A rota funciona apenas com internet.
        </p>
      ) : plan === null ? (
        <p className="mt-2 text-[11px] text-slate-500 dark:text-slate-400">
          {error ? t('error.network') : 'Calculando…'}
        </p>
      ) : (
        <div className="mt-2 space-y-1 text-xs">
          <div className="flex justify-between">
            <span className="text-slate-500 dark:text-slate-400">Tamanho estimado</span>
            <span className="font-semibold">{format.fileSize(plan.total_bytes)}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-slate-500 dark:text-slate-400">Tiles</span>
            <span>{format.integer(plan.total_tiles)}</span>
          </div>
          <p className={`text-[11px] ${plan.within_limit ? 'text-emerald-700 dark:text-emerald-400' : 'text-rose-700 dark:text-rose-400'}`}>
            {plan.within_limit ? 'Cabe no limite de 2 GB.' : 'Acima do limite de 2 GB; reduza a largura.'}
          </p>
        </div>
      )}
    </Panel>
  );
}
