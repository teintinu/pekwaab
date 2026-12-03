import { Gauge, Info, Navigation, Settings2, Square } from 'lucide-react';
import { useEffect, useState } from 'react';
import type { Route } from '../api';
import { useI18n } from '../i18n/useI18n';

type Indicator = 'eta' | 'distance' | 'altitude' | 'time' | 'accuracy';
const INDICATORS = [
  { id: 'eta', key: 'hud.eta' },
  { id: 'distance', key: 'common.distance' },
  { id: 'altitude', key: 'common.altitude' },
  { id: 'time', key: 'hud.time' },
  { id: 'accuracy', key: 'common.accuracy' },
] as const;
const STORAGE_KEY = 'pekwaab.hud.indicators.v1';

function loadIndicators(): Indicator[] {
  try {
    const parsed = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '[]') as unknown;
    if (Array.isArray(parsed)) {
      const valid = parsed.filter((id): id is Indicator =>
        INDICATORS.some((item) => item.id === id),
      );
      if (valid.length > 0) return valid.slice(0, 4);
    }
  } catch {
    // malformed settings fall back to defaults
  }
  return ['eta', 'distance', 'altitude'];
}

interface Props {
  tracking: boolean;
  speedKmh: number | null;
  altitudeM: number | null;
  accuracyM: number | null;
  distanceM: number;
  route: Route | null;
  stoppedMs?: number;
  onStart: () => void;
  onStop: () => void;
}

export function DrivingHUD({
  tracking,
  speedKmh,
  altitudeM,
  accuracyM,
  distanceM,
  route,
  stoppedMs = 0,
  onStart,
  onStop,
}: Props) {
  const { t, format } = useI18n();
  const [indicators, setIndicators] = useState<Indicator[]>(loadIndicators);
  const [settings, setSettings] = useState(false);
  const [details, setDetails] = useState(false);

  useEffect(() => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(indicators));
  }, [indicators]);

  const step = route?.steps?.[0] ?? null;
  const eta =
    route === null
      ? '—'
      : new Date(Date.now() + route.duration_s * 1000 + stoppedMs).toLocaleTimeString([], {
          hour: '2-digit',
          minute: '2-digit',
        });
  const values: Record<Indicator, string> = {
    eta,
    distance: route === null ? format.altitude(distanceM) : format.distance(route.distance_m),
    altitude: altitudeM === null ? '—' : format.altitude(altitudeM),
    time: new Date().toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }),
    accuracy: accuracyM === null ? '—' : `±${format.altitude(accuracyM)}`,
  };
  const label = (id: Indicator) => INDICATORS.find((item) => item.id === id)?.key ?? 'hud.settings';

  const toggle = (id: Indicator) =>
    setIndicators((current) =>
      current.includes(id)
        ? current.length > 1
          ? current.filter((item) => item !== id)
          : current
        : [...current, id].slice(-4),
    );

  return (
    <div className="pointer-events-none absolute inset-0 z-[950]">
      <div className="absolute left-3 top-3 max-w-[min(22rem,70vw)] rounded-2xl border border-slate-200/80 bg-white/95 px-3 py-2 shadow-lg backdrop-blur dark:border-slate-700/80 dark:bg-slate-900/95">
        <div className="flex items-center gap-2 text-[10px] font-semibold uppercase tracking-wider text-emerald-700 dark:text-emerald-400">
          <Navigation className="size-3.5" aria-hidden="true" /> {t('hud.next')}
        </div>
        <p className="mt-1 line-clamp-2 text-sm font-semibold leading-snug text-slate-900 dark:text-slate-50">
          {step?.instruction ?? t('hud.noRoute')}
        </p>
        {step !== null && (
          <p className="mt-0.5 text-[11px] text-slate-500 dark:text-slate-400">
            {format.distance(step.distance_m)}
          </p>
        )}
      </div>

      <div className="absolute right-3 top-3 flex flex-col items-end gap-1.5">
        {indicators.map((id) => (
          <div
            key={id}
            className="flex min-w-24 items-center justify-between gap-3 rounded-xl border border-slate-200/80 bg-white/95 px-2.5 py-1.5 text-[11px] shadow-sm backdrop-blur dark:border-slate-700/80 dark:bg-slate-900/95"
          >
            <span className="text-slate-500 dark:text-slate-400">{t(label(id))}</span>
            <span className="font-semibold tabular-nums text-slate-900 dark:text-slate-50">
              {values[id]}
            </span>
          </div>
        ))}
        <button
          type="button"
          onClick={() => setSettings((value) => !value)}
          aria-label={t('hud.settings')}
          aria-expanded={settings}
          className="pointer-events-auto rounded-full border border-slate-200/80 bg-white/95 p-1.5 text-slate-600 shadow-sm backdrop-blur dark:border-slate-700/80 dark:bg-slate-900/95 dark:text-slate-300"
        >
          <Settings2 className="size-3.5" aria-hidden="true" />
        </button>
        {settings && (
          <div className="pointer-events-auto w-48 rounded-xl border border-slate-200 bg-white p-2 shadow-lg dark:border-slate-700 dark:bg-slate-900">
            {INDICATORS.map((indicator) => (
              <label
                key={indicator.id}
                className="flex items-center gap-2 rounded-lg px-1 py-1 text-xs text-slate-700 dark:text-slate-200"
              >
                <input
                  type="checkbox"
                  checked={indicators.includes(indicator.id)}
                  onChange={() => toggle(indicator.id)}
                />
                {t(indicator.key)}
              </label>
            ))}
          </div>
        )}
      </div>

      <div className="absolute bottom-3 left-3 flex items-end gap-2">
        <div className="pointer-events-auto rounded-2xl border border-slate-200/80 bg-white/95 px-3 py-2 text-center shadow-lg backdrop-blur dark:border-slate-700/80 dark:bg-slate-900/95">
          <div className="flex items-baseline justify-center gap-1">
            <span className="text-3xl font-bold leading-none tabular-nums text-slate-900 dark:text-slate-50">
              {speedKmh === null ? '—' : Math.round(speedKmh)}
            </span>
            <span className="text-[10px] text-slate-500 dark:text-slate-400">km/h</span>
          </div>
          <div className="mt-1 flex items-center justify-center gap-1 text-[10px] text-slate-500 dark:text-slate-400">
            <Gauge className="size-3" aria-hidden="true" />
            {tracking ? t('hud.driving') : t('hud.stop')}
          </div>
        </div>
        <button
          type="button"
          onClick={tracking ? onStop : onStart}
          className={`pointer-events-auto flex items-center gap-1.5 rounded-full px-3 py-2 text-xs font-semibold shadow-lg ${
            tracking ? 'bg-rose-600 text-white' : 'bg-emerald-700 text-white dark:bg-emerald-500 dark:text-emerald-950'
          }`}
        >
          {tracking ? <Square className="size-3.5" /> : <Navigation className="size-3.5" />}
          {tracking ? t('hud.stop') : t('hud.start')}
        </button>
      </div>

      <div className="absolute bottom-3 right-3 flex flex-col items-end gap-2">
        {details && (
          <div className="pointer-events-auto w-56 rounded-xl border border-slate-200 bg-white/95 p-2.5 text-xs shadow-lg backdrop-blur dark:border-slate-700 dark:bg-slate-900/95">
            {[
              ['common.accuracy', values.accuracy],
              ['common.altitude', values.altitude],
              ['common.distance', values.distance],
              ['hud.time', values.time],
            ].map(([key, value]) => (
              <div key={key} className="flex justify-between py-0.5 text-slate-500 dark:text-slate-400">
                <span>{t(key as 'common.accuracy')}</span>
                <span className="font-medium text-slate-900 dark:text-slate-100">{value}</span>
              </div>
            ))}
          </div>
        )}
        <button
          type="button"
          onClick={() => setDetails((value) => !value)}
          className="pointer-events-auto flex items-center gap-1.5 rounded-full border border-slate-200/80 bg-white/95 px-3 py-1.5 text-xs font-medium text-slate-700 shadow-sm backdrop-blur dark:border-slate-700/80 dark:bg-slate-900/95 dark:text-slate-200"
        >
          <Info className="size-3.5" aria-hidden="true" />
          {details ? t('hud.hideDetails') : t('hud.details')}
        </button>
      </div>
    </div>
  );
}
