export interface MoneySettings {
  currency: string;
  /** How many units of the reference currency one BRL is worth. */
  brlRate: number;
}

const KEY = 'pekwaab.money.v1';

export const CURRENCIES = ['BRL', 'USD', 'EUR', 'GBP', 'ARS', 'CLP', 'PYG', 'UYU'] as const;

export function loadMoney(): MoneySettings {
  try {
    const parsed = JSON.parse(localStorage.getItem(KEY) ?? '') as Partial<MoneySettings>;
    if (typeof parsed.currency === 'string' && typeof parsed.brlRate === 'number' && parsed.brlRate > 0) {
      return { currency: parsed.currency, brlRate: parsed.brlRate };
    }
  } catch {
    // ignore malformed storage
  }
  return { currency: 'BRL', brlRate: 1 };
}

export function saveMoney(settings: MoneySettings): void {
  localStorage.setItem(KEY, JSON.stringify(settings));
}

/** Converts a BRL amount to the driver's reference currency. */
export function convertBrl(amount: number, settings: MoneySettings): number {
  return amount * settings.brlRate;
}
