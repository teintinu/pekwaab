export interface MoneySettings {
  currency: string;
  /** How many units of the reference currency one BRL is worth. */
  brlRate: number;
  updatedAt?: number;
}

const KEY = 'pekwaab.money.v1';

export const CURRENCIES = ['BRL', 'USD', 'EUR', 'GBP', 'ARS', 'CLP', 'PYG', 'UYU'] as const;

export function loadMoney(): MoneySettings {
  try {
    const parsed = JSON.parse(localStorage.getItem(KEY) ?? '') as Partial<MoneySettings>;
    if (typeof parsed.currency === 'string' && typeof parsed.brlRate === 'number' && parsed.brlRate > 0) {
      return { currency: parsed.currency, brlRate: parsed.brlRate, updatedAt: typeof parsed.updatedAt === 'number' ? parsed.updatedAt : undefined };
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

/** Fetches a fresh BRL→currency rate. Returns null when no trusted endpoint is reachable. */
export async function fetchBrlRate(currency: string): Promise<number | null> {
  if (currency === 'BRL') return 1;
  const sources = [
    `https://open.er-api.com/v6/latest/BRL`,
    `https://api.frankfurter.app/latest?from=BRL&to=${encodeURIComponent(currency)}`,
  ];
  for (const url of sources) {
    try {
      const response = await fetch(url, { headers: { accept: 'application/json' } });
      if (!response.ok) continue;
      const data = (await response.json()) as { rates?: Record<string, number> };
      const rate = data.rates?.[currency];
      if (typeof rate === 'number' && Number.isFinite(rate) && rate > 0) return rate;
    } catch {
      // try the next source
    }
  }
  return null;
}

export const RATE_MAX_AGE_MS = 24 * 60 * 60 * 1000;
