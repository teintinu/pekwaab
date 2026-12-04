import maplibregl from "maplibre-gl";
import { offsetMeters, type MapScreenView, ROUTE } from "@pekwaab/ui-domain";

/** The map behind a port so tests and future providers can replace it. */
export interface MapAdapter {
  render(view: MapScreenView, follow: boolean): void;
  project(lng: number, lat: number): { x: number; y: number };
  ready(): boolean;
  destroy(): void;
}

const LIGHT = "#dbeafe";
const DARK = "#0b1220";

export function createMapLibreAdapter(container: HTMLElement): MapAdapter {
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
            geometry: { type: "LineString", coordinates: ROUTE },
          },
        },
      },
      layers: [
        { id: "background", type: "background", paint: { "background-color": LIGHT } },
        { id: "route", type: "line", source: "route", paint: { "line-color": "#0ea5e9", "line-width": 5 } },
      ],
    },
    center: ROUTE[0],
    zoom: 16.5,
    pitch: 50,
    attributionControl: false,
  });

  let loaded = false;
  map.on("load", () => {
    loaded = true;
  });

  return {
    render(view, follow) {
      document.body.classList.toggle("night", view.map.style === "night");
      if (map.getLayer("background")) {
        map.setPaintProperty("background", "background-color", view.map.style === "night" ? DARK : LIGHT);
      }
      if (!loaded) {
        return;
      }
      if (follow) {
        const [lookLng, lookLat] = offsetMeters(
          view.vehicle.lng,
          view.vehicle.lat,
          view.map.bearingDeg,
          view.map.lookAheadMeters,
        );
        map.jumpTo({
          center: [lookLng, lookLat],
          bearing: view.map.bearingDeg,
          pitch: view.map.pitchDeg,
          zoom: 16.5,
        });
      }
    },
    project(lng, lat) {
      if (!loaded) {
        return { x: 0, y: 0 };
      }
      return map.project([lng, lat]);
    },
    ready: () => loaded,
    destroy: () => map.remove(),
  };
}
