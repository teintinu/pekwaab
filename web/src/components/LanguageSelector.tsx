import { Languages } from 'lucide-react';
import { isLanguage, LANGUAGE_OPTIONS } from '../i18n/languages';
import { useI18n } from '../i18n/useI18n';

export function LanguageSelector() {
  const { language, setLanguage, t } = useI18n();

  return (
    <div className="flex shrink-0 items-center gap-1 rounded-xl border border-slate-200 bg-white px-2 py-1 shadow-sm dark:border-slate-700 dark:bg-slate-900">
      <Languages className="size-3.5 text-slate-500 dark:text-slate-400" aria-hidden="true" />
      <label htmlFor="language-select" className="sr-only">
        {t('common.language')}
      </label>
      <select
        id="language-select"
        aria-label={t('common.language')}
        value={language}
        onChange={(event) => {
          if (isLanguage(event.target.value)) {
            setLanguage(event.target.value);
          }
        }}
        title={t('common.language')}
        className="max-w-[7.5rem] cursor-pointer bg-transparent text-xs font-medium text-slate-700 outline-none dark:text-slate-200"
      >
        {LANGUAGE_OPTIONS.map((option) => (
          <option key={option.code} value={option.code}>
            {option.name}
          </option>
        ))}
      </select>
    </div>
  );
}
