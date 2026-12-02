import L from 'leaflet';
import { Crosshair } from 'lucide-react';
import { useEffect, useRef , useState} from 'react';
import { createRoot, type Root } from 'react-dom/client';
import type {
  Hazard,
  HazardKind,
  HazardVote,
  Route,
  TrafficIncident,
  TrafficKind,
} from '../api';
import { boundsToBbox, type Bbox, type LatLon } from '../geo';
import { HAZARD_META } from '../hazards';
import type { TrackPoint } from '../hooks/useGeolocation';
import { useLatest } from '../hooks/useLatest';
import type { SimpleKey } from '../i18n/en';
import { useI18n } from '../i18n/useI18n';
import { HazardPopup } from './HazardPopup';

const TILE_URL =
  import.meta.env.VITE_TILE_URL ?? 'https://tile.openstreetmap.org/{z}/{x}/{y}.png';

const DEFAULT_CENTER: L.LatLngTuple = [-23.5505, -46.6333];
const DEFAULT_ZOOM = 13;
const FIRST_FIX_ZOOM = 16;
const RECENTER_ZOOM = 16;
const ATTRIBUTION_PREFIX =
  '&copy; <a href="https://www.openstreetmap.org/copyright" target="_blank" rel="noreferrer">OpenStreetMap</a>';
const TRAFFIC_KIND_KEYS: Record<TrafficKind, SimpleKey> = {
  jam: 'traffic.kind.jam',
  accident: 'hazard.kind.accident',
  construction: 'hazard.kind.construction',
  road_closure: 'hazard.kind.road_closure',
  hazard: 'hazard.kind.hazard',
  weather: 'traffic.kind.weather',
};

function hazardIcon(kind: HazardKind): L.DivIcon {
  return L.divIcon({
    className: 'pekwaab-marker',
    html: `<span class="hazard-dot" style="background-color:${HAZARD_META[kind].color}"></span>`,
    iconSize: [18, 18],
    iconAnchor: [9, 9],
    popupAnchor: [0, -10],
  });
}

function reportIcon(): L.DivIcon {
  return L.divIcon({
    className: 'pekwaab-marker',
    html: '<span class="report-dot"></span>',
    iconSize: [22, 22],
    iconAnchor: [11, 11],
  });
}

interface MapCanvasProps {
  hazards: readonly Hazard[];
  traffic: readonly TrafficIncident[];
  track: readonly TrackPoint[];
  route: Route | null;
  focus: { lat: number; lon: number; label: string } | null;
  latest: TrackPoint | null;
  tracking: boolean;
  locationPermission: 'granted' | 'denied' | 'prompt' | 'unknown';
  locationError: string | null;
  onRequestLocation: () => void;
  reportPoint: LatLon | null;
  onBoundsChange: (bbox: Bbox) => void;
  onMapClick: (point: LatLon) => void;
  onVote: (id: string, vote: HazardVote) => void;
}

export function MapCanvas({
  hazards,
  traffic,
  track,
  route,
  focus,
  latest,
  tracking,
  locationPermission,
  locationError,
  onRequestLocation,
  reportPoint,
  onBoundsChange,
  onMapClick,
  onVote,
}: MapCanvasProps) {
  const { t, format } = useI18n();
  const tRef = useLatest(t);
  const containerRef = useRef<HTMLDivElement | null>(null);
  const mapRef = useRef<L.Map | null>(null);
  const handlersRef = useRef({ onBoundsChange, onMapClick });
  const voteRef = useRef(onVote);
  const attributionRef = useRef('');

  useEffect(() => {
    handlersRef.current = { onBoundsChange, onMapClick };
  }, [onBoundsChange, onMapClick]);

  useEffect(() => {
    voteRef.current = onVote;
  }, [onVote]);

  useEffect(() => {
    const container = containerRef.current;
    if (container === null) {
      return;
    }
    const map = L.map(container, {
      center: DEFAULT_CENTER,
      zoom: DEFAULT_ZOOM,
      zoomControl: false,
      worldCopyJump: true,
    });
    mapRef.current = map;
    map.getContainer().setAttribute('aria-label', tRef.current('map.ariaLabel'));

    const attribution = `${ATTRIBUTION_PREFIX} ${tRef.current('map.attribution')}`;
    attributionRef.current = attribution;
    L.tileLayer(TILE_URL, { maxZoom: 19, attribution }).addTo(map);
    L.control.zoom({
      position: 'topright',
      zoomInTitle: tRef.current('map.zoomIn'),
      zoomOutTitle: tRef.current('map.zoomOut'),
    }).addTo(map);

    map.on('popupopen', (event: L.PopupEvent) => {
      const button = event.popup
        .getElement()
        ?.querySelector<HTMLElement>('.leaflet-popup-close-button');
      const label = tRef.current('map.closePopup');
      button?.setAttribute('aria-label', label);
      button?.setAttribute('title', label);
    });

    const emitBounds = () => {
      handlersRef.current.onBoundsChange(boundsToBbox(map.getBounds()));
    };
    const handleClick = (event: L.LeafletMouseEvent) => {
      handlersRef.current.onMapClick({ lat: event.latlng.lat, lon: event.latlng.lng });
    };

    map.on('moveend', emitBounds);
    map.on('click', handleClick);
    emitBounds();

    const observer = new ResizeObserver(() => map.invalidateSize());
    observer.observe(container);

    return () => {
      observer.disconnect();
      map.off();
      map.remove();
      mapRef.current = null;
    };
  }, [tRef]);

  useEffect(() => {
    const map = mapRef.current;
    if (map === null) {
      return;
    }
    const container = map.getContainer();
    container.setAttribute('aria-label', t('map.ariaLabel'));

    const zoomIn = container.querySelector<HTMLAnchorElement>('.leaflet-control-zoom-in');
    const zoomOut = container.querySelector<HTMLAnchorElement>('.leaflet-control-zoom-out');
    if (zoomIn !== null) {
      zoomIn.title = t('map.zoomIn');
      zoomIn.setAttribute('aria-label', t('map.zoomIn'));
    }
    if (zoomOut !== null) {
      zoomOut.title = t('map.zoomOut');
      zoomOut.setAttribute('aria-label', t('map.zoomOut'));
    }

    const closeButton = container.querySelector<HTMLElement>(
      '.leaflet-popup-close-button',
    );
    if (closeButton !== null) {
      closeButton.setAttribute('aria-label', t('map.closePopup'));
      closeButton.setAttribute('title', t('map.closePopup'));
    }

    const attribution = `${ATTRIBUTION_PREFIX} ${t('map.attribution')}`;
    if (attributionRef.current !== attribution) {
      map.attributionControl.removeAttribution(attributionRef.current);
      map.attributionControl.addAttribution(attribution);
      attributionRef.current = attribution;
    }
  }, [t]);

  useEffect(() => {
    const map = mapRef.current;
    if (map === null) {
      return;
    }
    const layer = L.layerGroup().addTo(map);
    const roots = new Map<string, Root>();

    for (const hazard of hazards) {
      const meta = HAZARD_META[hazard.kind];
      const markerLabel = t('map.hazardMarker', { kind: t(meta.labelKey) });
      const marker = L.marker([hazard.lat, hazard.lon], {
        icon: hazardIcon(hazard.kind),
        keyboard: true,
        title: markerLabel,
        alt: markerLabel,
        bubblingMouseEvents: false,
      });
      const content = document.createElement('div');
      marker.bindPopup(content, {
        maxWidth: 260,
        closeButton: true,
        autoPanPadding: [24, 24],
      });
      marker.on('popupopen', () => {
        let root = roots.get(hazard.id);
        if (root === undefined) {
          root = createRoot(content);
          roots.set(hazard.id, root);
        }
        root.render(
          <HazardPopup
            hazard={hazard}
            onVote={(id, vote) => voteRef.current(id, vote)}
            t={t}
            format={format}
          />,
        );
      });
      marker.on('popupclose', () => {
        const root = roots.get(hazard.id);
        if (root !== undefined) {
          root.unmount();
          roots.delete(hazard.id);
        }
      });
      marker.addTo(layer);
    }

    return () => {
      for (const root of roots.values()) {
        root.unmount();
      }
      roots.clear();
      layer.remove();
    };
  }, [hazards, t, format]);

  useEffect(() => {
    const map = mapRef.current;
    if (map === null) {
      return;
    }
    const layer = L.layerGroup().addTo(map);
    for (const incident of traffic) {
      const color =
        incident.severity >= 3 ? '#dc2626' : incident.severity === 2 ? '#f97316' : '#eab308';
      const label = t(TRAFFIC_KIND_KEYS[incident.kind]);
      const delay =
        incident.delay_s === null
          ? ''
          : `<br/>+${format.minutes(incident.delay_s / 60)}`;
      L.circleMarker([incident.lat, incident.lon], {
        radius: 8,
        color,
        weight: 2,
        fillColor: color,
        fillOpacity: 0.3,
      })
        .bindPopup(`<strong>${label}</strong>${delay}`)
        .addTo(layer);
    }
    return () => {
      layer.remove();
    };
  }, [traffic, t, format]);

  useEffect(() => {
    const map = mapRef.current;
    if (map === null || focus === null) {
      return;
    }
    map.flyTo([focus.lat, focus.lon], 15, { duration: 0.8 });
    const layer = L.layerGroup().addTo(map);
    L.circleMarker([focus.lat, focus.lon], {
      radius: 8,
      color: '#0f766e',
      weight: 3,
      fillColor: '#14b8a6',
      fillOpacity: 0.9,
    })
      .bindPopup(focus.label)
      .addTo(layer);
    return () => {
      layer.remove();
    };
  }, [focus]);

  useEffect(() => {
    const map = mapRef.current;
    if (map === null) {
      return;
    }
    const layer = L.layerGroup().addTo(map);

    if (track.length >= 2) {
      L.polyline(
        track.map((point): L.LatLngTuple => [point.lat, point.lon]),
        {
          color: '#059669',
          weight: 5,
          opacity: 0.9,
          lineCap: 'round',
          lineJoin: 'round',
          interactive: false,
        },
      ).addTo(layer);
    }

    if (latest !== null) {
      if (latest.accuracyM !== null && latest.accuracyM > 0) {
        L.circle([latest.lat, latest.lon], {
          radius: latest.accuracyM,
          color: '#0284c7',
          weight: 1,
          opacity: 0.45,
          fillColor: '#0ea5e9',
          fillOpacity: 0.08,
          interactive: false,
        }).addTo(layer);
      }
      L.circleMarker([latest.lat, latest.lon], {
        radius: 7,
        color: '#ffffff',
        weight: 3,
        fillColor: '#0284c7',
        fillOpacity: 1,
        interactive: false,
      }).addTo(layer);
    }

    return () => {
      layer.remove();
    };
  }, [track, latest]);

  useEffect(() => {
    const map = mapRef.current;
    if (map === null || route === null || route.geometry.length < 2) {
      return;
    }
    const layer = L.layerGroup().addTo(map);
    const positions = route.geometry.map(
      (point): L.LatLngTuple => [point.lat, point.lon],
    );
    L.polyline(positions, {
      color: '#4f46e5',
      weight: 5,
      opacity: 0.9,
      lineCap: 'round',
      lineJoin: 'round',
      interactive: false,
    }).addTo(layer);

    const first = positions[0];
    const last = positions[positions.length - 1];
    L.circleMarker(first, {
      radius: 6,
      color: '#ffffff',
      weight: 2,
      fillColor: '#4f46e5',
      fillOpacity: 1,
      interactive: false,
    }).addTo(layer);
    L.circleMarker(last, {
      radius: 6,
      color: '#ffffff',
      weight: 2,
      fillColor: '#4338ca',
      fillOpacity: 1,
      interactive: false,
    }).addTo(layer);

    map.fitBounds(L.latLngBounds(positions), {
      padding: [32, 32],
      maxZoom: 15,
    });

    return () => {
      layer.remove();
    };
  }, [route]);

  useEffect(() => {
    const map = mapRef.current;
    if (map === null || !tracking || track.length === 0) {
      return;
    }
    if (track.length === 1) {
      const first = track[0];
      map.setView([first.lat, first.lon], FIRST_FIX_ZOOM);
    }
  }, [track, tracking]);

  useEffect(() => {
    const map = mapRef.current;
    if (map === null || reportPoint === null) {
      return;
    }
    const marker = L.marker([reportPoint.lat, reportPoint.lon], {
      icon: reportIcon(),
      interactive: false,
      keyboard: false,
    }).addTo(map);
    return () => {
      marker.remove();
    };
  }, [reportPoint]);

  const [helpOpen, setHelpOpen] = useState(false);
  const [waiting, setWaiting] = useState(false);

  useEffect(() => {
    if (latest !== null) {
      setWaiting(false);
      setHelpOpen(false);
    }
  }, [latest]);

  const handleRecenter = () => {
    const map = mapRef.current;
    if (map !== null && latest !== null) {
      map.setView([latest.lat, latest.lon], Math.max(map.getZoom(), RECENTER_ZOOM));
      return;
    }
    if (locationPermission === 'denied') {
      setHelpOpen(true);
      return;
    }
    onRequestLocation();
    setWaiting(true);
    setHelpOpen(true);
  };

  const locationHelp =
    locationPermission === 'denied'
      ? t('map.locationDeniedHelp')
      : locationError !== null
        ? locationError
        : t('map.locationWaiting');

  return (
    <div className="relative h-full w-full">
      <div ref={containerRef} className="absolute inset-0 z-0" />
      <button
        type="button"
        onClick={handleRecenter}
        aria-label={t('map.locationAria')}
        title={latest === null ? t('map.locationAria') : t('map.recenter')}
        className="absolute bottom-6 left-3 z-[900] grid size-10 place-items-center rounded-full border border-slate-200 bg-white text-slate-700 shadow-md transition hover:bg-slate-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-emerald-600 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:bg-slate-800"
      >
        <Crosshair className="size-5" aria-hidden="true" />
      </button>
      {helpOpen ? (
        <div
          className="absolute inset-0 z-[1000] grid place-items-center bg-slate-950/40 p-4"
          onClick={() => setHelpOpen(false)}
          role="presentation"
        >
          <div
            role="dialog"
            aria-modal="true"
            aria-labelledby="location-help-title"
            className="w-full max-w-sm rounded-2xl border border-slate-200 bg-white p-4 shadow-xl dark:border-slate-700 dark:bg-slate-900"
            onClick={(event) => event.stopPropagation()}
          >
            <h2
              id="location-help-title"
              className="text-sm font-semibold text-slate-900 dark:text-slate-100"
            >
              {t('map.locationUnavailable')}
            </h2>
            <p className="mt-2 text-xs leading-relaxed text-slate-600 dark:text-slate-300">
              {waiting && locationPermission !== 'denied' && locationError === null
                ? t('map.locationWaiting')
                : locationHelp}
            </p>
            <div className="mt-4 flex justify-end gap-2">
              <button
                type="button"
                onClick={() => setHelpOpen(false)}
                className="rounded-lg px-3 py-1.5 text-xs font-medium text-slate-600 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800"
              >
                {t('map.close')}
              </button>
              <button
                type="button"
                onClick={() => {
                  onRequestLocation();
                  setWaiting(true);
                }}
                className="rounded-lg bg-emerald-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-700"
              >
                {t('map.tryAgain')}
              </button>
            </div>
          </div>
        </div>
      ) : null}
    </div>
  );
}
