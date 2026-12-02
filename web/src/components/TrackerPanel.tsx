import { LoaderCircle, Navigation, Play, Square, Zap } from 'lucide-react';
import type { TrackPoint } from '../hooks/useGeolocation';
import { useTripEstimate } from '../hooks/useTripEstimate';
import { useI18n } from '../i18n/useI18n';
import { Button, Panel, Stat } from './ui';

function TrackingBadge({ tracking }: { tracking: boolean }) {
  const { t } = useI18n();
  return (
    <span
      className={`inline-flex items-center gap-1.5 rounded-full px-2 py-0.5 text-[11px] font-medium ${
        tracking
          ? 'bg-emerald-100 text-emerald-800 dark:bg-emerald-500/15 dark:text-emerald-300'
          : 'bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-300'
      }`}
    >
      <span
        aria-hidden="true"
        className={`size-1.5 rounded-full ${
          tracking ? 'animate-pulse bg-emerald-500' : 'bg-slate-400'
        }`}
      />
      {tracking ? t('tracker.tracking') : t('tracker.idle')}
    </span>
  );
}

interface TrackerPanelProps {
  tracking: boolean;
  points: readonly TrackPoint[];
  latest: TrackPoint | null;
  distanceM: number;
  error: string | null;
  online: boolean;
  sessionId: number;
  onStart: () => void;
  onStop: () => void;
}

export function TrackerPanel({
  tracking,
  points,
  latest,
  distanceM,
  error,
  online,
  sessionId,
  onStart,
  onStop,
}: TrackerPanelProps) {
  const { t, format } = useI18n();
  const { estimate, status, error: estimateError, updatedAt, source } = useTripEstimate(
    points,
    tracking,
    sessionId,
  );

  const speed = latest?.speedKmh ?? null;
  const altitude = latest?.altitudeM ?? null;
  const accuracy = latest?.accuracyM ?? null;
  const speedValue = speed === null ? '—' : format.speed(speed);
  const altitudeValue = altitude === null ? '—' : format.altitude(altitude);
  const accuracyValue = accuracy === null ? '—' : `±${format.altitude(accuracy)}`;

  const fuelIsPrimary =
    estimate !== null && estimate.fuel_liters !== null && estimate.energy_wh === 0;
  const energyValue =
    estimate === null
      ? null
      : fuelIsPrimary
        ? format.fuelLiters(estimate.fuel_liters ?? 0)
        : format.energyWh(estimate.energy_wh);
  const fuelNote =
    estimate !== null && !fuelIsPrimary && estimate.fuel_liters !== null
      ? t('tracker.fuelNote', { value: format.fuelLiters(estimate.fuel_liters) })
      : null;
  const estimateIsOffline =
    estimate !== null && (source === 'local' || !online || status === 'error');

  return (
    <Panel
      title={t('tracker.panel')}
      icon={Navigation}
      action={<TrackingBadge tracking={tracking} />}
    >
      <Button
        variant={tracking ? 'danger' : 'primary'}
        className="w-full"
        onClick={tracking ? onStop : onStart}
        aria-label={tracking ? t('tracker.stopAria') : t('tracker.startAria')}
      >
        {tracking ? (
          <Square className="size-4" aria-hidden="true" />
        ) : (
          <Play className="size-4" aria-hidden="true" />
        )}
        {tracking ? t('tracker.stop') : t('tracker.start')}
      </Button>

      {error !== null && (
        <p role="alert" className="mt-2 text-xs font-medium text-rose-700 dark:text-rose-400">
          {error}
        </p>
      )}

      {tracking && latest === null && error === null && (
        <p role="status" className="mt-2 text-xs text-slate-500 dark:text-slate-400">
          {t('tracker.waitingFix')}
        </p>
      )}

      <dl className="mt-3 grid grid-cols-2 gap-2">
        <Stat label={t('common.speed')} value={speedValue} />
        <Stat label={t('common.altitude')} value={altitudeValue} />
        <Stat label={t('common.accuracy')} value={accuracyValue} />
        <Stat label={t('common.distance')} value={format.distance(distanceM)} />
      </dl>

      {latest !== null && latest.altitudeM === null && (
        <p className="mt-2 text-[11px] leading-snug text-slate-500 dark:text-slate-400">
          {t('tracker.noAltitude')}
        </p>
      )}

      <div className="mt-3 rounded-xl border border-slate-200 bg-slate-100/70 p-3 dark:border-slate-800 dark:bg-slate-950/50">
        <div className="flex items-center justify-between gap-2">
          <p className="flex items-center gap-1.5 text-[11px] font-medium tracking-wide text-slate-500 uppercase dark:text-slate-400">
            <Zap className="size-3.5 text-emerald-700 dark:text-emerald-400" aria-hidden="true" />
            {t('tracker.liveEnergy')}
          </p>
          {estimateIsOffline ? (
            <span className="rounded-full bg-amber-100 px-1.5 py-0.5 text-[10px] font-semibold tracking-wide text-amber-800 uppercase dark:bg-amber-500/15 dark:text-amber-300">
              {source === 'local' ? t('tracker.onDevice') : t('common.offline')}
            </span>
          ) : (
            status === 'loading' && (
              <span className="inline-flex items-center gap-1 text-[11px] text-slate-500 dark:text-slate-400">
                <LoaderCircle className="size-3 animate-spin" aria-hidden="true" />
                {t('tracker.updating')}
              </span>
            )
          )}
        </div>

        {estimate === null ? (
          <p className="mt-1.5 text-sm text-slate-500 dark:text-slate-400">
            {!online
              ? t('tracker.emptyOffline')
              : tracking
                ? t('tracker.emptyCollecting')
                : t('tracker.emptyIdle')}
          </p>
        ) : (
          <>
            <p className="mt-1 text-2xl font-semibold tabular-nums text-slate-900 dark:text-slate-50">
              {energyValue}
            </p>
            {fuelNote !== null && (
              <p className="text-xs font-medium text-slate-600 dark:text-slate-300">{fuelNote}</p>
            )}
            {estimateIsOffline && updatedAt !== null && (
              <p className="mt-1 text-[11px] font-medium text-amber-700 dark:text-amber-400">
                {t('tracker.cachedEstimate', { time: format.clockTime(updatedAt) })}
              </p>
            )}
            <dl className="mt-2 grid grid-cols-2 gap-2 text-xs">
              <div>
                <dt className="text-slate-500 dark:text-slate-400">
                  {t('tracker.averageSpeed')}
                </dt>
                <dd className="font-semibold tabular-nums text-slate-800 dark:text-slate-100">
                  {format.speed(estimate.average_speed_kmh)}
                </dd>
              </div>
              <div>
                <dt className="text-slate-500 dark:text-slate-400">
                  {t('common.elevationGain')}
                </dt>
                <dd className="font-semibold tabular-nums text-slate-800 dark:text-slate-100">
                  {format.altitude(estimate.altitude_gain_m)}
                </dd>
              </div>
            </dl>
            {estimate.energy_wh > 0 && (
              <p className="mt-2 text-[11px] tabular-nums text-slate-500 dark:text-slate-400">
                {t('tracker.breakdown', {
                  rolling: format.energyWh(estimate.breakdown.rolling_wh),
                  aero: format.energyWh(estimate.breakdown.aero_wh),
                  grade: format.energyWh(estimate.breakdown.grade_wh),
                  aux: format.energyWh(estimate.breakdown.aux_wh),
                })}
              </p>
            )}
          </>
        )}

        {status === 'error' && estimateError !== null && (
          <p role="alert" className="mt-2 text-xs font-medium text-rose-700 dark:text-rose-400">
            {estimateError}
          </p>
        )}
      </div>
    </Panel>
  );
}
