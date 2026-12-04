import maplibregl from "maplibre-gl";

export interface MapView {
  lng: number;
  lat: number;
  headingDeg: number;
}

/** The map behind a port so tests and future providers can replace it. */
export interface MapAdapter {
  render(view: MapView, follow: boolean, night: boolean): void;
  project(view: MapView): { x: number; y: number };
  ready(): boolean;
  destroy(): void;
}

const LIGHT = "#dbeafe";
const DARK = "#0b1220";

export function createMapLibreAdapter(container: HTMLElement, route: [number, number][]): MapAdapter {
  const map = new maplibregl.Map({
    container,
    style: {
      version: 8,
      sources: {
        route: {
          type: "geojson",
          data: {
            type: "Feature",
            properties: {},
            geometry: { type: "LineString", coordinates: route },
          },
        },
      },
      layers: [
        { id: "background", type: "background", paint: { "background-color": LIGHT } },
        { id: "route", type: "line", source: "route", paint: { "line-color": "#0ea5e9", "line-width": 5 } },
      ],
    },
    center: route[0],
    zoom: 16.5,
    pitch: 50,
    attributionControl: false,
  });

  let loaded = false;
  map.on("load", () => {
    loaded = true;
  });

  return {
    render(view, follow, night) {
      if (night) {
        document.body.classList.add("night");
        if (map.getLayer("background")) {
          map.setPaintProperty("background", "background-color", DARK);
        }
      } else {
        document.body.classList.remove("night");
        if (map.getLayer("background")) {
          map.setPaintProperty("background", "background-color", LIGHT);
        }
      }
      if (!loaded) {
        return;
      }
      if (follow) {
        const [lookLng, lookLat] = offset(view, followMeters(view.headingDeg));
        map.jumpTo({ center: [lookLng, lookLat], bearing: view.headingDeg, pitch: 50, zoom: 16.5 });
      }
    },
    project(view) {
      if (!loaded) {
        return { x: 0, y: 0 };
      }
      return map.project([view.lng, view.lat]);
    },
    ready: () => loaded,
    destroy: () => map.remove(),
  };
}

function followMeters(_heading: number): number {
  return 130;
}

function offset(view: MapView, meters: number): [number, number] {
  const angular = meters / 6_371_000;
  const bearing = (view.headingDeg * Math.PI) / 180;
  const lat1 = (view.lat * Math.PI) / 180;
  const lng1 = (view.lng * Math.PI) / 180;
  const lat2 = Math.asin(
    Math.sin(lat1) * Math.cos(angular) + Math.cos(lat1) * Math.sin(angular) * Math.cos(bearing),
  );
  const lng2 =
    lng1 +
    Math.atan2(
      Math.sin(bearing) * Math.sin(angular) * Math.cos(lat1),
      Math.cos(angular) - Math.sin(lat1) * Math.sin(lat2),
    );
  return [(lng2 * 180) / Math.PI, (lat2 * 180) / Math.PI];
}
