import { Wifi, WifiOff } from 'lucide-react';
import { useI18n } from '../i18n/useI18n';

interface ConnectionBadgeProps {
  online: boolean;
}

export function ConnectionBadge({ online }: ConnectionBadgeProps) {
  const { t } = useI18n();
  const Icon = online ? Wifi : WifiOff;
  const label = online ? t('common.online') : t('common.offline');
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-medium ${
        online
          ? 'bg-emerald-100 text-emerald-800 dark:bg-emerald-500/15 dark:text-emerald-300'
          : 'bg-amber-100 text-amber-900 dark:bg-amber-500/15 dark:text-amber-300'
      }`}
      aria-label={label}
    >
      <Icon className="size-3" aria-hidden="true" />
      {label}
    </span>
  );
}
