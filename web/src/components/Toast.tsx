import { CircleAlert, CircleCheck, X } from 'lucide-react';
import { useI18n } from '../i18n/useI18n';

export type ToastTone = 'success' | 'error';

interface ToastProps {
  message: string;
  tone: ToastTone;
  onDismiss: () => void;
}

const TONE_CLASSES: Record<ToastTone, string> = {
  success:
    'border-emerald-300 bg-emerald-50/95 text-emerald-950 dark:border-emerald-800 dark:bg-emerald-950/95 dark:text-emerald-50',
  error:
    'border-rose-300 bg-rose-50/95 text-rose-950 dark:border-rose-900 dark:bg-rose-950/95 dark:text-rose-50',
};

export function Toast({ message, tone, onDismiss }: ToastProps) {
  const { t } = useI18n();
  const Icon = tone === 'error' ? CircleAlert : CircleCheck;

  return (
    <div
      role={tone === 'error' ? 'alert' : 'status'}
      className={`pointer-events-auto absolute inset-x-3 bottom-6 z-[1100] mx-auto flex w-auto max-w-sm items-start gap-2 rounded-xl border px-3 py-2 text-sm shadow-lg backdrop-blur ${TONE_CLASSES[tone]}`}
    >
      <Icon aria-hidden="true" className="mt-0.5 size-4 shrink-0" />
      <p className="flex-1">{message}</p>
      <button
        type="button"
        onClick={onDismiss}
        aria-label={t('toast.dismiss')}
        className="rounded-md p-0.5 transition hover:bg-black/5 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current dark:hover:bg-white/10"
      >
        <X className="size-4" aria-hidden="true" />
      </button>
    </div>
  );
}
