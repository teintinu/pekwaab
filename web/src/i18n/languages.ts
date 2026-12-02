export const LANGUAGES = ['en', 'pt', 'es', 'fr', 'de', 'nl', 'ru', 'zh'] as const;

export type Language = (typeof LANGUAGES)[number];

export interface LanguageOption {
  code: Language;
  /** Endonym: language names are proper nouns and stay identical in every locale. */
  name: string;
}

const LANGUAGE_NAMES: Record<Language, string> = {
  en: 'English',
  pt: 'Português',
  es: 'Español',
  fr: 'Français',
  de: 'Deutsch',
  nl: 'Nederlands',
  ru: 'Русский',
  zh: '中文',
};

/** Language names are endonyms and stay identical in every locale. */
export const LANGUAGE_OPTIONS: readonly LanguageOption[] = LANGUAGES.map((code) => ({
  code,
  name: LANGUAGE_NAMES[code],
}));

export const LANGUAGE_STORAGE_KEY = 'pekwaab.lang';

export function isLanguage(value: string): value is Language {
  return (LANGUAGES as readonly string[]).includes(value);
}

/**
 * Accepts a BCP 47 tag such as `pt-BR`, `zh-Hans-CN` or `en_US` and returns the supported base
 * language, or null when the app has no translation for it.
 */
export function normalizeLanguage(tag: string | null | undefined): Language | null {
  if (tag === null || tag === undefined) {
    return null;
  }
  const base = tag.trim().toLowerCase().split(/[-_]/)[0];
  return isLanguage(base) ? base : null;
}

/** `?lang=` → stored choice (`pekwaab.lang`) → browser languages → English. */
export function resolveInitialLanguage(
  search: string,
  stored: string | null,
  browserLanguages: readonly string[],
): Language {
  const fromUrl = normalizeLanguage(new URLSearchParams(search).get('lang'));
  if (fromUrl !== null) {
    return fromUrl;
  }
  const fromStorage = normalizeLanguage(stored);
  if (fromStorage !== null) {
    return fromStorage;
  }
  for (const tag of browserLanguages) {
    const fromBrowser = normalizeLanguage(tag);
    if (fromBrowser !== null) {
      return fromBrowser;
    }
  }
  return 'en';
}

export function readStoredLanguage(): string | null {
  try {
    return window.localStorage.getItem(LANGUAGE_STORAGE_KEY);
  } catch {
    return null;
  }
}

export function storeLanguage(language: Language): void {
  try {
    window.localStorage.setItem(LANGUAGE_STORAGE_KEY, language);
  } catch {
    // Private browsing or a full quota: the in-memory choice still works for this session.
  }
}

export function browserLanguages(): readonly string[] {
  if (typeof navigator === 'undefined') {
    return [];
  }
  return navigator.languages.length > 0 ? navigator.languages : [navigator.language];
}

export function urlHasLanguage(search: string): boolean {
  return normalizeLanguage(new URLSearchParams(search).get('lang')) !== null;
}
