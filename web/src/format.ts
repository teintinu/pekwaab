import type { SimpleKey } from './i18n/en';
import type { Language } from './i18n/languages';
import type { UnitSettings } from './units';

const EM_DASH = '—';

export interface Formatters {
  /** Localized integer, used for counts and whole units. */
  integer(value: number): string;
  /** Metres below 1 km, otherwise kilometres with up to two decimals. */
  distance(meters: number): string;
  speed(kmh: number): string;
  altitude(meters: number): string;
  energyWh(wh: number): string;
  fuelLiters(liters: number): string;
  minutes(minutes: number): string;
  /** A fraction such as 0.72 becomes 72%. */
  percent(fraction: number): string;
  /** A value already in percent, such as state of charge 72, becomes 72%. */
  percentValue(value: number): string;
  coordinates(point: { lat: number; lon: number }): string;
  relativeTime(timestampMs: number): string;
  clockTime(timestampMs: number): string;
  dateTime(timestampMs: number): string;
  megabytes(bytes: number): string;
  gigabytes(bytes: number): string;
  /** Adaptive byte size: B, kB, MB or GB with locale-aware units. */
  fileSize(bytes: number): string;
}

type TranslateUnit = (key: SimpleKey) => string;

function isUsable(value: number): boolean {
  return Number.isFinite(value) && value >= 0;
}

/**
 * Builds the Intl formatters once per language. Units that Intl.NumberFormat supports (km, m,
 * km/h, L, min, MB, GB, %) are formatted with the selected locale; Wh-family units are symbols
 * from the translation catalog.
 */
export function createFormatters(
  language: Language,
  t: TranslateUnit,
  units: UnitSettings = { distance: 'auto', consumption: 'l_per_100km' },
): Formatters {
  const imperial = units.distance === 'mi';
  const integer = new Intl.NumberFormat(language, { maximumFractionDigits: 0 });
  const coordinate = new Intl.NumberFormat(language, {
    minimumFractionDigits: 5,
    maximumFractionDigits: 5,
    useGrouping: false,
  });
  const meter = new Intl.NumberFormat(language, {
    style: 'unit',
    unit: 'meter',
    unitDisplay: 'short',
    maximumFractionDigits: 0,
  });
  const kilometer = new Intl.NumberFormat(language, {
    style: 'unit',
    unit: 'kilometer',
    unitDisplay: 'short',
    minimumFractionDigits: 1,
    maximumFractionDigits: 2,
  });
  const mile = new Intl.NumberFormat(language, {
    style: 'unit',
    unit: 'mile',
    unitDisplay: 'short',
    minimumFractionDigits: 1,
    maximumFractionDigits: 2,
  });
  const foot = new Intl.NumberFormat(language, {
    style: 'unit',
    unit: 'foot',
    unitDisplay: 'short',
    maximumFractionDigits: 0,
  });
  const speed = new Intl.NumberFormat(language, {
    style: 'unit',
    unit: imperial ? 'mile-per-hour' : 'kilometer-per-hour',
    unitDisplay: 'short',
    maximumFractionDigits: 0,
  });
  const liter = new Intl.NumberFormat(language, {
    style: 'unit',
    unit: 'liter',
    unitDisplay: 'short',
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  });
  const minute = new Intl.NumberFormat(language, {
    style: 'unit',
    unit: 'minute',
    unitDisplay: 'short',
    maximumFractionDigits: 0,
  });
  const percent = new Intl.NumberFormat(language, {
    style: 'percent',
    maximumFractionDigits: 0,
  });
  const megabyte = new Intl.NumberFormat(language, {
    style: 'unit',
    unit: 'megabyte',
    unitDisplay: 'short',
    minimumFractionDigits: 1,
    maximumFractionDigits: 1,
  });
  const gigabyte = new Intl.NumberFormat(language, {
    style: 'unit',
    unit: 'gigabyte',
    unitDisplay: 'short',
    minimumFractionDigits: 1,
    maximumFractionDigits: 1,
  });
  const byte = new Intl.NumberFormat(language, {
    style: 'unit',
    unit: 'byte',
    unitDisplay: 'short',
    maximumFractionDigits: 0,
  });
  const kilobyte = new Intl.NumberFormat(language, {
    style: 'unit',
    unit: 'kilobyte',
    unitDisplay: 'short',
    maximumFractionDigits: 1,
  });
  const relative = new Intl.RelativeTimeFormat(language, {
    numeric: 'auto',
    style: 'short',
  });
  const clock = new Intl.DateTimeFormat(language, {
    hour: '2-digit',
    minute: '2-digit',
  });
  const dateTime = new Intl.DateTimeFormat(language, {
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });

  return {
    integer: (value) => (Number.isFinite(value) ? integer.format(value) : EM_DASH),
    distance(meters) {
      if (!isUsable(meters)) {
        return EM_DASH;
      }
      if (imperial) {
        const feet = meters * 3.28084;
        return feet < 1000 ? foot.format(feet) : mile.format(meters / 1609.344);
      }
      return meters < 1_000 ? meter.format(Math.round(meters)) : kilometer.format(meters / 1_000);
    },
    speed: (kmh) => (isUsable(kmh) ? speed.format(kmh) : EM_DASH),
    altitude: (meters) =>
      Number.isFinite(meters) ? meter.format(Math.round(meters)) : EM_DASH,
    energyWh: (wh) => (Number.isFinite(wh) ? `${integer.format(wh)} ${t('unit.wh')}` : EM_DASH),
    fuelLiters: (liters) => (isUsable(liters) ? liter.format(liters) : EM_DASH),
    minutes: (value) => (isUsable(value) ? minute.format(value) : EM_DASH),
    percent: (fraction) =>
      Number.isFinite(fraction) ? percent.format(fraction) : EM_DASH,
    percentValue: (value) =>
      Number.isFinite(value) ? percent.format(value / 100) : EM_DASH,
    coordinates: (point) => `${coordinate.format(point.lat)}, ${coordinate.format(point.lon)}`,
    relativeTime(timestampMs) {
      if (!Number.isFinite(timestampMs)) {
        return EM_DASH;
      }
      const seconds = Math.round((Date.now() - timestampMs) / 1_000);
      if (seconds < 60) {
        return relative.format(-seconds, 'second');
      }
      const minutes = Math.round(seconds / 60);
      if (minutes < 60) {
        return relative.format(-minutes, 'minute');
      }
      const hours = Math.round(minutes / 60);
      if (hours < 24) {
        return relative.format(-hours, 'hour');
      }
      return relative.format(-Math.round(hours / 24), 'day');
    },
    clockTime: (timestampMs) =>
      Number.isFinite(timestampMs) ? clock.format(new Date(timestampMs)) : EM_DASH,
    dateTime: (timestampMs) =>
      Number.isFinite(timestampMs) ? dateTime.format(new Date(timestampMs)) : EM_DASH,
    megabytes: (bytes) =>
      isUsable(bytes) ? megabyte.format(bytes / (1_024 * 1_024)) : EM_DASH,
    gigabytes: (bytes) =>
      isUsable(bytes) ? gigabyte.format(bytes / (1_024 * 1_024 * 1_024)) : EM_DASH,
    fileSize(bytes) {
      if (!isUsable(bytes)) {
        return EM_DASH;
      }
      if (bytes < 1_024) {
        return byte.format(Math.round(bytes));
      }
      if (bytes < 1_024 * 1_024) {
        return kilobyte.format(bytes / 1_024);
      }
      if (bytes < 1_024 * 1_024 * 1_024) {
        return megabyte.format(bytes / (1_024 * 1_024));
      }
      return gigabyte.format(bytes / (1_024 * 1_024 * 1_024));
    },
  };
}
