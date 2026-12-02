import type { Hazard, HazardVote } from '../api';
import type { Formatters } from '../format';
import { HAZARD_META } from '../hazards';
import type { Translate } from '../i18n/en';
import { Button } from './ui';

interface HazardPopupProps {
  hazard: Hazard;
  onVote: (id: string, vote: HazardVote) => void;
  t: Translate;
  format: Formatters;
}

export function HazardPopup({ hazard, onVote, t, format }: HazardPopupProps) {
  const meta = HAZARD_META[hazard.kind];
  const Icon = meta.Icon;
  const kindLabel = t(meta.labelKey);

  return (
    <div className="w-[218px] space-y-2.5">
      <div className="flex items-center gap-2">
        <span
          className="grid size-8 shrink-0 place-items-center rounded-full"
          style={{ backgroundColor: `${meta.color}1f`, color: meta.color }}
        >
          <Icon aria-hidden="true" className="size-4" />
        </span>
        <div className="min-w-0">
          <p className="truncate text-sm font-semibold text-slate-900 dark:text-slate-50">
            {kindLabel}
          </p>
          <p className="text-[11px] text-slate-500 dark:text-slate-400">
            {t('hazardPopup.meta', {
              time: format.relativeTime(hazard.reported_at_ms),
              confidence: format.percent(hazard.confidence),
            })}
          </p>
        </div>
      </div>

      <p className="text-xs text-slate-600 dark:text-slate-300">
        {t('hazardPopup.votes', {
          still: hazard.confirmations,
          denied: hazard.denials,
        })}
      </p>

      <div className="flex gap-1.5">
        <Button
          size="sm"
          variant="primary"
          className="flex-1"
          onClick={() => onVote(hazard.id, 'confirm')}
          aria-label={t('hazardPopup.confirmAria', { kind: kindLabel })}
        >
          {t('hazardPopup.stillThere')}
        </Button>
        <Button
          size="sm"
          variant="secondary"
          className="flex-1"
          onClick={() => onVote(hazard.id, 'deny')}
          aria-label={t('hazardPopup.denyAria', { kind: kindLabel })}
        >
          {t('hazardPopup.notThere')}
        </Button>
      </div>
    </div>
  );
}
