import { useContext } from 'react';
import { I18nContext } from './context';
import type { I18nContextValue } from './types';

export function useI18n(): I18nContextValue {
  const value = useContext(I18nContext);
  if (value === null) {
    throw new Error('useI18n must be used inside I18nProvider');
  }
  return value;
}
