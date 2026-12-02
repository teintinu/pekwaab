import { Volume2, VolumeX } from 'lucide-react';
import { HAZARD_META } from '../hazards';
import { useI18n } from '../i18n/useI18n';
import type { HazardAlert } from '../wasm';

interface HazardAlertBannerProps {
  alert: HazardAlert | null;
  muted: boolean;
  onMutedChange: (muted: boolean) => void;
}

export function HazardAlertBanner({ alert, muted, onMutedChange }: HazardAlertBannerProps) {
  const { t, format } = useI18n();
  if (alert === null) {
    return null;
  }
  const meta = HAZARD_META[alert.kind as keyof typeof HAZARD_META];
  const Icon = meta?.Icon;
  const text = t('alerts.ahead', {
    kind: meta === undefined ? alert.kind : t(meta.labelKey),
    distance: format.distance(alert.distance_m),
  });
  return (
    <div
      role="status"
      aria-live="polite"
      className="flex items-center gap-2 rounded-xl border border-amber-300 bg-amber-50 px-3 py-2 text-amber-950 shadow-sm dark:border-amber-500/40 dark:bg-amber-500/10 dark:text-amber-100"
    >
      {Icon === undefined ? null : <Icon className="size-5 shrink-0" aria-hidden="true" />}
      <p className="min-w-0 flex-1 text-sm font-medium">{text}</p>
      <button
        type="button"
        onClick={() => onMutedChange(!muted)}
        aria-label={muted ? t('alerts.unmute') : t('alerts.mute')}
        title={muted ? t('alerts.unmute') : t('alerts.mute')}
        className="rounded-full p-1.5 hover:bg-amber-200/60 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-700 dark:hover:bg-amber-500/20"
      >
        {muted ? (
          <VolumeX className="size-4" aria-hidden="true" />
        ) : (
          <Volume2 className="size-4" aria-hidden="true" />
        )}
      </button>
    </div>
  );
}
