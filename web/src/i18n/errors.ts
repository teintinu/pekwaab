import type { SimpleKey, TranslationParams } from './en';

/**
 * An error whose user-facing text is one of the translation keys. `errorMessage()` turns it into
 * the selected language; plain `Error` instances keep their text.
 */
export class UiError extends Error {
  readonly key: SimpleKey;
  readonly params?: TranslationParams;

  constructor(key: SimpleKey, params?: TranslationParams) {
    super(key);
    this.name = 'UiError';
    this.key = key;
    this.params = params;
  }
}
