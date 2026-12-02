import type { Formatters } from '../format';
import type { PluralBase, SimpleKey, TranslationParams } from './en';
import type { Language } from './languages';

export interface I18nContextValue {
  language: Language;
  setLanguage: (language: Language) => void;
  t: (key: SimpleKey, params?: TranslationParams) => string;
  /** Selects the CLDR plural form for `count` and formats the number with the locale. */
  tn: (base: PluralBase, count: number, params?: TranslationParams) => string;
  format: Formatters;
}
