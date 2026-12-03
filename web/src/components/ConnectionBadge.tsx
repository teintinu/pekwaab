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
      title={label}
      aria-label={label}
      className={`inline-grid size-7 place-items-center rounded-full ${
        online
          ? 'bg-emerald-100 text-emerald-800 dark:bg-emerald-500/15 dark:text-emerald-300'
          : 'bg-amber-100 text-amber-900 dark:bg-amber-500/15 dark:text-amber-300'
      }`}
    >
      <Icon className="size-3.5" aria-hidden="true" />
    </span>
  );
}
