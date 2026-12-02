import de from './de';
import en, { type LocaleMessages } from './en';
import es from './es';
import fr from './fr';
import type { Language } from './languages';
import nl from './nl';
import pt from './pt';
import ru from './ru';
import zh from './zh';

/** Every supported language, typed so a missing or extra catalog entry fails the build. */
export const DICTIONARIES: Record<Language, LocaleMessages> = {
  en,
  pt,
  es,
  fr,
  de,
  nl,
  ru,
  zh,
};
