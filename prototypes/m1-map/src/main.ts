import maplibregl from "maplibre-gl";
import "maplibre-gl/dist/maplibre-gl.css";
import { MODE_LABEL, ROUTE, ROUTE_GEOJSON, type Mode } from "./scenario";
import { SimulatedVehicle, type VehicleState } from "./vehicle";

const DARK_STYLE = "#0b1220";
const LIGHT_STYLE = "#dbeafe";

const START: [number, number] = ROUTE[0];

function pointFeature(state: VehicleState) {
  return {
    type: "Feature" as const,
    properties: {},
    geometry: { type: "Point" as const, coordinates: [state.lng, state.lat] },
  };
}

const vehicle = new SimulatedVehicle("drive");
const initial = vehicle.tick(0);

const map = new maplibregl.Map({
  container: "map",
  style: {
    version: 8,
    sources: {
      route: { type: "geojson", data: ROUTE_GEOJSON },
      vehicle: { type: "geojson", data: pointFeature(initial) },
    },
    layers: [
      { id: "background", type: "background", paint: { "background-color": LIGHT_STYLE } },
      {
        id: "route",
        type: "line",
        source: "route",
        paint: { "line-color": "#0ea5e9", "line-width": 5 },
      },
      {
        id: "vehicle-dot",
        type: "circle",
        source: "vehicle",
        paint: {
          "circle-radius": 8,
          "circle-color": "#f97316",
          "circle-stroke-color": "#ffffff",
          "circle-stroke-width": 3,
        },
      },
    ],
  },
  center: START,
  zoom: 14,
  attributionControl: false,
});

const overlay = document.querySelector<HTMLDivElement>("#vehicle")!;
const speedLabel = document.querySelector<HTMLElement>("#speed")!;
const headingLabel = document.querySelector<HTMLElement>("#heading")!;
const modeLabel = document.querySelector<HTMLElement>("#mode-label")!;
const modeSelect = document.querySelector<HTMLSelectElement>("#mode")!;
const pauseButton = document.querySelector<HTMLButtonElement>("#pause")!;
const followButton = document.querySelector<HTMLButtonElement>("#follow")!;
const nightButton = document.querySelector<HTMLButtonElement>("#night")!;

interface PrototypeState {
  position: { lng: number; lat: number };
  headingDeg: number;
  speedKmh: number;
  follow: boolean;
  paused: boolean;
  mode: Mode;
  ready: boolean;
  night: boolean;
}

const state: PrototypeState = {
  position: { lng: initial.lng, lat: initial.lat },
  headingDeg: initial.headingDeg,
  speedKmh: initial.speedKmh,
  follow: true,
  paused: false,
  mode: "drive",
  ready: false,
  night: false,
};

declare global {
  interface Window {
    __pekwaabProto?: PrototypeState;
  }
}
window.__pekwaabProto = state;

function render(): void {
  speedLabel.textContent = String(Math.round(state.speedKmh));
  headingLabel.textContent = String(Math.round(state.headingDeg));
  modeLabel.textContent = MODE_LABEL[state.mode];
  overlay.style.display = "block";
  if (state.ready) {
    const projected = map.project([state.position.lng, state.position.lat]);
    overlay.style.left = `${projected.x}px`;
    overlay.style.top = `${projected.y}px`;
    if (state.follow) {
      map.setCenter([state.position.lng, state.position.lat]);
    }
    const source = map.getSource("vehicle") as maplibregl.GeoJSONSource | undefined;
    source?.setData(pointFeature(state) as never);
  }
}

map.on("load", () => {
  state.ready = true;
  render();
});

const timer = window.setInterval(() => {
  if (state.paused) {
    return;
  }
  const next = vehicle.tick(0.1);
  state.position = { lng: next.lng, lat: next.lat };
  state.headingDeg = next.headingDeg;
  state.speedKmh = next.speedKmh;
  render();
}, 100);

modeSelect.addEventListener("change", () => {
  state.mode = modeSelect.value as Mode;
  vehicle.setMode(state.mode);
  render();
});

pauseButton.addEventListener("click", () => {
  state.paused = !state.paused;
  pauseButton.textContent = state.paused ? "Resume" : "Pause";
  pauseButton.setAttribute("aria-pressed", String(state.paused));
});

followButton.addEventListener("click", () => {
  state.follow = !state.follow;
  followButton.setAttribute("aria-pressed", String(state.follow));
});

nightButton.addEventListener("click", () => {
  state.night = !state.night;
  nightButton.setAttribute("aria-pressed", String(state.night));
  document.body.classList.toggle("night", state.night);
  const background = map.getLayer("background");
  if (background) {
    map.setPaintProperty(
      "background",
      "background-color",
      state.night ? DARK_STYLE : LIGHT_STYLE,
    );
  }
});

window.addEventListener("beforeunload", () => window.clearInterval(timer));
