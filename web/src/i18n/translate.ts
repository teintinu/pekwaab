import {
  PLURAL_CATEGORIES,
  type PluralCategory,
  type PluralKey,
  type TranslationParams,
} from './en';

const PLACEHOLDER_PATTERN = /\{([a-zA-Z0-9_]+)\}/g;

/**
 * Replaces `{name}` placeholders. Numbers go through Intl so grouping and decimal separators
 * follow the selected language.
 */
export function interpolate(
  template: string,
  params: TranslationParams | undefined,
  formatNumber: (value: number) => string,
): string {
  if (params === undefined) {
    return template;
  }
  return template.replace(PLACEHOLDER_PATTERN, (match: string, name: string) => {
    if (!Object.prototype.hasOwnProperty.call(params, name)) {
      return match;
    }
    const value = params[name];
    return typeof value === 'number' ? formatNumber(value) : value;
  });
}

export function toPluralCategory(category: Intl.LDMLPluralRule): PluralCategory {
  return (PLURAL_CATEGORIES as readonly string[]).includes(category)
    ? (category as PluralCategory)
    : 'other';
}

export function toPluralKey(base: string, category: PluralCategory): PluralKey {
  return `${base}.${category}` as PluralKey;
}
