import {
  BedDouble,
  Fuel,
  Landmark,
  LoaderCircle,
  MapPin,
  ParkingCircle,
  Search,
  ShoppingBag,
  Utensils,
  Zap,
} from 'lucide-react';
import { useEffect, useState, type ComponentType } from 'react';
import { errorMessage, listPlaces, type Bookmark, type Place, type PlaceKind } from '../api';
import type { Bbox, LatLon } from '../geo';
import { formatBbox } from '../geo';
import { useI18n } from '../i18n/useI18n';
import { Button, Panel } from './ui';

const KIND_ICON: Record<PlaceKind, ComponentType<{ className?: string }>> = {
  fuel: Fuel,
  charging: Zap,
  food: Utensils,
  parking: ParkingCircle,
  lodging: BedDouble,
  shop: ShoppingBag,
  attraction: Landmark,
  other: MapPin,
};

interface SearchPanelProps {
  bbox: Bbox | null;
  bookmarks?: readonly Bookmark[];
  origin?: LatLon | null;
  onSelect: (place: Place) => void;
}

/** Debounced place search over the backend; selecting a result centres the map. */
export function SearchPanel({ bbox, bookmarks = [], origin = null, onSelect }: SearchPanelProps) {
  const { t } = useI18n();
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<Place[]>([]);
  const [geoResults, setGeoResults] = useState<Place[]>([]);
  const [status, setStatus] = useState<'idle' | 'loading' | 'error'>('idle');
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const trimmed = query.trim();
    if (trimmed.length < 2) {
      setResults([]);
      setStatus('idle');
      setError(null);
      return;
    }
    const controller = new AbortController();
    const timer = window.setTimeout(() => {
      setStatus('loading');
      listPlaces(trimmed, bbox === null ? undefined : formatBbox(bbox), controller.signal)
        .then((places) => {
          setResults(places);
          setError(null);
          setStatus('idle');
        })
        .catch((requestError: unknown) => {
          if (controller.signal.aborted) {
            return;
          }
          setStatus('error');
          setError(errorMessage(requestError, t));
        });
    }, 400);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [query, bbox, t]);

  const centre = origin ?? (bbox === null ? null : { lat: (bbox.minLat + bbox.maxLat) / 2, lon: (bbox.minLon + bbox.maxLon) / 2 });
  const distanceKm = (lat: number, lon: number) => {
    if (centre === null) return null;
    const dLat = (lat - centre.lat) * 111.32;
    const dLon = (lon - centre.lon) * 111.32 * Math.cos((centre.lat * Math.PI) / 180);
    return Math.round(Math.hypot(dLat, dLon) * 10) / 10;
  };
  const savedMatches = query.trim().length < 1 ? [] : bookmarks
    .filter((bookmark) => bookmark.name.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase()))
    .map((bookmark) => ({ bookmark, km: distanceKm(bookmark.lat, bookmark.lon) }))
    .sort((a, b) => (a.km ?? Infinity) - (b.km ?? Infinity));


  useEffect(() => {
    const trimmed = query.trim();
    if (trimmed.length < 2) {
      setGeoResults([]);
      return;
    }
    const controller = new AbortController();
    const timer = window.setTimeout(() => {
      fetch(
        `https://nominatim.openstreetmap.org/search?format=jsonv2&limit=5&accept-language=${encodeURIComponent(navigator.language)}&q=${encodeURIComponent(trimmed)}`,
        { signal: controller.signal, headers: { Accept: 'application/json' } },
      )
        .then((response) => (response.ok ? response.json() : []))
        .then((items: Array<{ place_id: number; display_name: string; lat: string; lon: string }>) => {
          if (controller.signal.aborted) return;
          setGeoResults(
            items.map((item) => ({
              id: `osm-${item.place_id}`,
              name: item.display_name.split(',')[0]?.trim() || item.display_name,
              kind: 'other' as PlaceKind,
              lat: Number(item.lat),
              lon: Number(item.lon),
              address: item.display_name,
            })),
          );
        })
        .catch(() => undefined);
    }, 450);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [query]);

  const allResults = [
    ...geoResults,
    ...results.filter((place) => !geoResults.some((geo) => geo.id === place.id)),
  ];

  return (
    <Panel title={t('search.panel')} icon={Search}>
      <label className="block">
        <span className="sr-only">{t('search.label')}</span>
        <input
          type="search"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder={t('search.placeholder')}
          className="w-full rounded-xl border border-slate-200 bg-white px-3 py-2 text-sm text-slate-800 outline-none focus:border-emerald-500 focus:ring-2 focus:ring-emerald-500/30 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100"
        />
      </label>

      {status === 'loading' ? (
        <p className="mt-2 flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400">
          <LoaderCircle className="size-3.5 animate-spin" aria-hidden="true" />
          {t('search.searching')}
        </p>
      ) : null}
      {error !== null ? (
        <p className="mt-2 text-xs text-rose-700 dark:text-rose-400" role="alert">
          {error}
        </p>
      ) : null}

      {savedMatches.length > 0 ? (
        <ul className="mt-2 space-y-1 border-b border-slate-200 pb-2 dark:border-slate-700">
          {savedMatches.map(({ bookmark, km }) => (
            <li key={`saved-${bookmark.id}`}>
              <button
                type="button"
                onClick={() =>
                  onSelect({
                    id: `saved-${bookmark.id}`,
                    name: bookmark.name,
                    kind: 'other',
                    lat: bookmark.lat,
                    lon: bookmark.lon,
                    address: null,
                  })
                }
                className="flex w-full items-center gap-2 rounded-xl px-2 py-2 text-left hover:bg-slate-100 dark:hover:bg-slate-800"
              >
                <MapPin className="size-4 shrink-0 text-emerald-700 dark:text-emerald-400" />
                <span className="min-w-0 flex-1 truncate text-sm font-medium text-slate-800 dark:text-slate-100">{bookmark.name}</span>
                {km !== null && <span className="text-[11px] text-slate-500 dark:text-slate-400">{km} km</span>}
              </button>
            </li>
          ))}
        </ul>
      ) : null}
      {allResults.length > 0 ? (
        <ul className="mt-2 space-y-1">
          {allResults.map((place) => {
            const Icon = KIND_ICON[place.kind];
            return (
              <li key={place.id}>
                <button
                  type="button"
                  onClick={() => onSelect(place)}
                  className="flex w-full items-start gap-2 rounded-xl px-2 py-2 text-left hover:bg-slate-100 focus:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 dark:hover:bg-slate-800"
                >
                  <Icon className="mt-0.5 size-4 shrink-0 text-emerald-700 dark:text-emerald-400" />
                  <span className="min-w-0">
                    <span className="block truncate text-sm font-medium text-slate-800 dark:text-slate-100">
                      {place.name}
                    </span>
                    {place.address !== null ? (
                      <span className="block truncate text-[11px] text-slate-500 dark:text-slate-400">
                        {place.address}
                      </span>
                    ) : null}
                  </span>
                </button>
              </li>
            );
          })}
        </ul>
      ) : query.trim().length >= 2 && status === 'idle' ? (
        <p className="mt-2 text-xs text-slate-500 dark:text-slate-400">
          {t('search.empty')}
        </p>
      ) : null}

      {allResults.length > 0 ? (
        <Button variant="ghost" onClick={() => { setResults([]); setGeoResults([]); }}>
          {t('search.clear')}
        </Button>
      ) : null}
    </Panel>
  );
}
