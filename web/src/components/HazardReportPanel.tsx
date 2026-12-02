import { LoaderCircle, Send, X } from 'lucide-react';
import { useId, useState, type FormEvent } from 'react';
import { errorMessage, type HazardKind } from '../api';
import { HAZARD_KINDS, HAZARD_META, isHazardKind } from '../hazards';
import { useI18n } from '../i18n/useI18n';
import type { LatLon } from '../geo';
import { Button, FIELD_CLASS } from './ui';

interface HazardReportPanelProps {
  point: LatLon;
  onClose: () => void;
  onSubmit: (kind: HazardKind) => Promise<void>;
}

export function HazardReportPanel({ point, onClose, onSubmit }: HazardReportPanelProps) {
  const { t, format } = useI18n();
  const headingId = useId();
  const [kind, setKind] = useState<HazardKind>('hazard');
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleKindChange = (value: string) => {
    if (isHazardKind(value)) {
      setKind(value);
    }
  };

  const handleSubmit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setSubmitting(true);
    setError(null);
    try {
      await onSubmit(kind);
    } catch (requestError) {
      setError(errorMessage(requestError, t));
      setSubmitting(false);
    }
  };

  return (
    <section
      role="dialog"
      aria-modal="false"
      aria-labelledby={headingId}
      className="pointer-events-auto w-[min(92vw,20rem)] rounded-2xl border border-slate-200 bg-white p-4 shadow-xl dark:border-slate-700 dark:bg-slate-900"
    >
      <div className="flex items-start justify-between gap-2">
        <div>
          <h2 id={headingId} className="text-sm font-semibold text-slate-900 dark:text-slate-50">
            {t('hazardReport.title')}
          </h2>
          <p className="mt-0.5 text-[11px] tabular-nums text-slate-500 dark:text-slate-400">
            {format.coordinates(point)}
          </p>
        </div>
        <button
          type="button"
          onClick={onClose}
          aria-label={t('hazardReport.closeAria')}
          className="rounded-lg p-1 text-slate-500 transition hover:bg-slate-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-emerald-600 dark:text-slate-400 dark:hover:bg-slate-800"
        >
          <X className="size-4" aria-hidden="true" />
        </button>
      </div>

      <form onSubmit={handleSubmit} className="mt-3 space-y-3">
        <div className="space-y-1">
          <label
            htmlFor="hazard-kind"
            className="text-xs font-medium text-slate-600 dark:text-slate-300"
          >
            {t('hazardReport.kind')}
          </label>
          <select
            id="hazard-kind"
            value={kind}
            onChange={(event) => handleKindChange(event.target.value)}
            disabled={submitting}
            className={FIELD_CLASS}
          >
            {HAZARD_KINDS.map((hazardKind) => (
              <option key={hazardKind} value={hazardKind}>
                {t(HAZARD_META[hazardKind].labelKey)}
              </option>
            ))}
          </select>
        </div>

        {error !== null && (
          <p role="alert" className="text-xs font-medium text-rose-700 dark:text-rose-400">
            {error}
          </p>
        )}

        <div className="flex gap-2">
          <Button type="submit" variant="primary" className="flex-1" disabled={submitting}>
            {submitting ? (
              <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
            ) : (
              <Send className="size-4" aria-hidden="true" />
            )}
            {submitting ? t('hazardReport.sending') : t('hazardReport.send')}
          </Button>
          <Button variant="secondary" onClick={onClose} disabled={submitting}>
            {t('common.cancel')}
          </Button>
        </div>
      </form>
    </section>
  );
}
