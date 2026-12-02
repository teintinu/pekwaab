import type { Hazard, HazardVote } from '../api';
import { formatPercent, formatRelativeTime } from '../format';
import { HAZARD_META } from '../hazards';
import { Button } from './ui';

interface HazardPopupProps {
  hazard: Hazard;
  onVote: (id: string, vote: HazardVote) => void;
}

export function HazardPopup({ hazard, onVote }: HazardPopupProps) {
  const meta = HAZARD_META[hazard.kind];
  const Icon = meta.Icon;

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
            {meta.label}
          </p>
          <p className="text-[11px] text-slate-500 dark:text-slate-400">
            {formatRelativeTime(hazard.reported_at_ms)} ·{' '}
            {formatPercent(hazard.confidence)} confidence
          </p>
        </div>
      </div>

      <p className="text-xs text-slate-600 dark:text-slate-300">
        {hazard.confirmations} still there · {hazard.denials} not there
      </p>

      <div className="flex gap-1.5">
        <Button
          size="sm"
          variant="primary"
          className="flex-1"
          onClick={() => onVote(hazard.id, 'confirm')}
          aria-label={`Confirm this ${meta.label.toLowerCase()} is still there`}
        >
          Still there
        </Button>
        <Button
          size="sm"
          variant="secondary"
          className="flex-1"
          onClick={() => onVote(hazard.id, 'deny')}
          aria-label={`Report this ${meta.label.toLowerCase()} is not there`}
        >
          Not there
        </Button>
      </div>
    </div>
  );
}
