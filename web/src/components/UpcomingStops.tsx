import { BedDouble, Fuel, Flag, Toilet, UtensilsCrossed, Zap } from 'lucide-react';
import { useEffect, useState, type ComponentType } from 'react';
import {
  fetchUpcomingPlaces,
  insertRouteStop,
  type PlaceCategory,
  type Route,
  type UpcomingPlace,
  type VehicleKind,
} from '../api';
import { useI18n } from '../i18n/useI18n';
import { loadCachedVehicleProfile } from '../offline/vehicleCache';
import { Panel } from './ui';

const ICONS: Record<PlaceCategory, ComponentType<{ className?: string }>> = {
  fuel: Fuel,
  charging: Zap,
  lodging: BedDouble,
  food: UtensilsCrossed,
  restroom: Toilet,
  planned_stop: Flag,
  other: Flag,
};

const LABEL_KEYS = {
  fuel: 'upcoming.fuel',
  charging: 'upcoming.charging',
  lodging: 'upcoming.lodging',
  food: 'upcoming.food',
  restroom: 'upcoming.restroom',
  planned_stop: 'upcoming.planned',
  other: 'upcoming.planned',
} as const;

interface UpcomingStopsProps {
  route: Route;
  onInserted: (route: Route) => void;
}

export function UpcomingStops({ route, onInserted }: UpcomingStopsProps) {
  const { t, format: fmt } = useI18n();
  const [places, setPlaces] = useState<UpcomingPlace[]>([]);
  const [status, setStatus] = useState<'idle' | 'loading' | 'error'>('idle');
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    const first = route.geometry[0];
    const last = route.geometry[route.geometry.length - 1];
    if (first === undefined || last === undefined) {
      return;
    }
    const profile = loadCachedVehicleProfile();
    const cachedKind = profile?.profile.kind;
    const kind: VehicleKind =
      cachedKind === 'electric' || cachedKind === 'hybrid' || cachedKind === 'combustion'
        ? cachedKind
        : 'combustion';
    let active = true;
    setStatus('loading');
    fetchUpcomingPlaces({
      waypoints: [
        { lat: first.lat, lon: first.lon, altitude_m: null, timestamp_ms: 0 },
        { lat: last.lat, lon: last.lon, altitude_m: null, timestamp_ms: 0 },
      ],
      vehicleKind: kind,
    })
      .then((response) => {
        if (active) {
          setPlaces(response.places);
          setStatus('idle');
        }
      })
      .catch(() => {
        if (active) {
          setStatus('error');
        }
      });
    return () => {
      active = false;
    };
  }, [route]);

  const addStop = async (place: UpcomingPlace) => {
    const first = route.geometry[0];
    const last = route.geometry[route.geometry.length - 1];
    if (first === undefined || last === undefined) {
      return;
    }
    try {
      const updated = await insertRouteStop(
        [
          { lat: first.lat, lon: first.lon, altitude_m: null, timestamp_ms: 0 },
          { lat: last.lat, lon: last.lon, altitude_m: null, timestamp_ms: 0 },
        ],
        { lat: place.lat, lon: place.lon },
      );
      setMessage(t('upcoming.added', { name: place.name }));
      onInserted(updated);
    } catch {
      setMessage(t('upcoming.empty'));
    }
  };

  return (
    <Panel title={t('upcoming.title')} icon={Flag}>
      {status === 'loading' ? (
        <p className="text-xs text-slate-500 dark:text-slate-400">{t('common.loading')}</p>
      ) : places.length === 0 ? (
        <p className="text-xs text-slate-500 dark:text-slate-400">{t('upcoming.empty')}</p>
      ) : (
        <ul className="space-y-1">
          {places.map((place) => {
            const Icon = ICONS[place.category];
            return (
              <li key={place.id}>
                <button
                  type="button"
                  onClick={() => void addStop(place)}
                  className="flex w-full items-center gap-2 rounded-lg px-1.5 py-1.5 text-left hover:bg-slate-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-600 dark:hover:bg-slate-800"
                  aria-label={t('upcoming.add', { name: place.name })}
                >
                  <Icon className="size-4 shrink-0 text-indigo-600 dark:text-indigo-400" />
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-sm text-slate-800 dark:text-slate-100">
                      {place.name}
                    </span>
                    <span className="block text-[11px] text-slate-500 dark:text-slate-400">
                      {t(LABEL_KEYS[place.category])}
                    </span>
                  </span>
                  <span className="shrink-0 text-xs tabular-nums text-slate-600 dark:text-slate-300">
                    {fmt.distance(place.distance_m)}
                  </span>
                </button>
              </li>
            );
          })}
        </ul>
      )}
      {message === null ? null : (
        <p className="mt-1 text-[11px] text-emerald-700 dark:text-emerald-400">{message}</p>
      )}
    </Panel>
  );
}
