import { useEffect, useRef, useState } from 'react';
import { isLanguage, LANGUAGE_OPTIONS, type Language } from '../i18n/languages';
import { useI18n } from '../i18n/useI18n';

const FLAGS: Record<Language, string> = {
  en: '🇬🇧',
  pt: '🇧🇷',
  es: '🇪🇸',
  fr: '🇫🇷',
  de: '🇩🇪',
  nl: '🇳🇱',
  ru: '🇷🇺',
  zh: '🇨🇳',
};

interface Props {
  onChosen?: () => void;
}

export function LanguageSelector({ onChosen }: Props) {
  const { language, setLanguage, t } = useI18n();
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const close = (event: MouseEvent) => {
      if (!root.current?.contains(event.target as Node)) setOpen(false);
    };
    document.addEventListener('mousedown', close);
    return () => document.removeEventListener('mousedown', close);
  }, [open]);

  const localizedName = (code: Language): string => {
    try {
      return new Intl.DisplayNames([language], { type: 'language' }).of(code) ?? code;
    } catch {
      return code;
    }
  };

  const choose = (code: Language) => {
    if (isLanguage(code)) setLanguage(code);
    setOpen(false);
    onChosen?.();
  };

  return (
    <div ref={root} className="relative shrink-0">
      <button
        type="button"
        onClick={() => setOpen((value) => !value)}
        aria-label={t('common.language')}
        aria-expanded={open}
        title={t('common.language')}
        className="grid size-8 place-items-center rounded-full border border-slate-200 bg-white text-base shadow-sm dark:border-slate-700 dark:bg-slate-900"
      >
        <span aria-hidden="true">{FLAGS[language]}</span>
      </button>
      {open && (
        <div className="absolute right-0 z-40 mt-1 w-64 rounded-xl border border-slate-200 bg-white p-1 shadow-lg dark:border-slate-700 dark:bg-slate-900">
          {LANGUAGE_OPTIONS.map((option) => (
            <button
              key={option.code}
              type="button"
              onClick={() => choose(option.code)}
              className={`flex w-full items-center gap-2 rounded-lg px-2 py-1.5 text-left text-xs hover:bg-slate-100 dark:hover:bg-slate-800 ${
                option.code === language ? 'font-semibold text-emerald-800 dark:text-emerald-300' : 'text-slate-700 dark:text-slate-200'
              }`}
            >
              <span className="text-base" aria-hidden="true">{FLAGS[option.code]}</span>
              <span>{option.name}</span>
              <span className="ml-auto text-[10px] text-slate-400">{localizedName(option.code)}</span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
