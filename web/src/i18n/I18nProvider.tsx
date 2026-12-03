import { useCallback, useEffect, useLayoutEffect, useMemo, useState, type ReactNode } from 'react';
import { createFormatters } from '../format';
import { loadUnits, type UnitSettings } from '../units';
import { DICTIONARIES } from './catalog';
import type { PluralBase, SimpleKey, TranslationParams } from './en';
import { I18nContext } from './context';
import {
  browserLanguages,
  readStoredLanguage,
  resolveInitialLanguage,
  storeLanguage,
  urlHasLanguage,
  type Language,
} from './languages';
import { interpolate, toPluralCategory, toPluralKey } from './translate';
import type { I18nContextValue } from './types';

interface I18nProviderProps {
  children: ReactNode;
}

function initialLanguage(): Language {
  return resolveInitialLanguage(
    window.location.search,
    readStoredLanguage(),
    browserLanguages(),
  );
}

/**
 * Points the Web App Manifest at the build-generated copy for the selected language, so an
 * installed app reports the right `lang` and description.
 */
function applyPwaManifestLanguage(language: Language): void {
  if (!import.meta.env.PROD) {
    return;
  }
  const link = document.querySelector<HTMLLinkElement>('link[rel="manifest"]');
  if (link === null) {
    return;
  }
  const href = `/manifest.${language}.webmanifest`;
  if (link.getAttribute('href') !== href) {
    link.setAttribute('href', href);
  }
}

export function I18nProvider({ children }: I18nProviderProps) {
  const [language, setLanguageState] = useState<Language>(initialLanguage);
  const messages = DICTIONARIES[language];

  const numberFormat = useMemo(() => new Intl.NumberFormat(language), [language]);
  const pluralRules = useMemo(() => new Intl.PluralRules(language), [language]);

  const t = useCallback(
    (key: SimpleKey, params?: TranslationParams): string =>
      interpolate(messages[key], params, numberFormat.format),
    [messages, numberFormat],
  );

  const tn = useCallback(
    (base: PluralBase, count: number, params?: TranslationParams): string => {
      const category = toPluralCategory(pluralRules.select(count));
      const template = messages[toPluralKey(base, category)] ?? messages[toPluralKey(base, 'other')];
      return interpolate(template, { ...params, count }, numberFormat.format);
    },
    [messages, numberFormat, pluralRules],
  );

  const [units, setUnits] = useState<UnitSettings>(loadUnits);
  useEffect(() => {
    const update = () => setUnits(loadUnits());
    window.addEventListener('pekwaab-units', update);
    return () => window.removeEventListener('pekwaab-units', update);
  }, []);
  const format = useMemo(() => createFormatters(language, t, units), [language, t, units]);

  const setLanguage = useCallback((next: Language) => {
    storeLanguage(next);
    setLanguageState(next);
  }, []);

  useLayoutEffect(() => {
    document.documentElement.lang = language;

    const description = document.querySelector<HTMLMetaElement>('meta[name="description"]');
    if (description !== null) {
      description.content = messages['app.description'];
    }

    applyPwaManifestLanguage(language);

    if (urlHasLanguage(window.location.search)) {
      storeLanguage(language);
    }

    try {
      const url = new URL(window.location.href);
      if (url.searchParams.has('lang')) {
        url.searchParams.set('lang', language);
        window.history.replaceState(null, '', url.toString());
      }
    } catch {
      // Sandboxed or read-only locations cannot rewrite the URL; the stored choice still applies.
    }
  }, [language, messages]);

  const value = useMemo<I18nContextValue>(
    () => ({ language, setLanguage, t, tn, format }),
    [format, language, setLanguage, t, tn],
  );

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}
