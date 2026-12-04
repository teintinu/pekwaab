import maplibregl from "maplibre-gl";
import "maplibre-gl/dist/maplibre-gl.css";
import { MODE_LABEL, ROUTE, ROUTE_GEOJSON, ROUTE_STREETS, tripCost, type Mode } from "./scenario";
import { offsetMeters, routeLengthMeters, SimulatedVehicle, type VehicleState } from "./vehicle";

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
  zoom: 16.5,
  bearing: initial.headingDeg,
  pitch: 50,
  attributionControl: false,
});

const overlay = document.querySelector<HTMLDivElement>("#vehicle")!;
const speedLabel = document.querySelector<HTMLElement>("#speed")!;
const nextStreet = document.querySelector<HTMLElement>("#next-street")!;
const arrivalLabel = document.querySelector<HTMLElement>("#arrival")!;
const remainingLabel = document.querySelector<HTMLElement>("#remaining")!;
const minutesLabel = document.querySelector<HTMLElement>("#minutes")!;
const costLabel = document.querySelector<HTMLElement>("#cost")!;
const headingLabel = document.querySelector<HTMLElement>("#heading")!;
const modeLabel = document.querySelector<HTMLElement>("#mode-label")!;
const modeSelect = document.querySelector<HTMLSelectElement>("#mode")!;
const pauseButton = document.querySelector<HTMLButtonElement>("#pause")!;
const followButton = document.querySelector<HTMLButtonElement>("#follow")!;
const nightButton = document.querySelector<HTMLButtonElement>("#night")!;

interface PrototypeState {
  position: { lng: number; lat: number };
  screen: { x: number; y: number };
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
  screen: { x: 0, y: 0 },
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

const LOOK_AHEAD_M = 130;

function streetFor(segment: number): string {
  return ROUTE_STREETS[segment % ROUTE_STREETS.length] ?? "Continue";
}

function render(): void {
  speedLabel.textContent = String(Math.round(state.speedKmh));
  headingLabel.textContent = String(Math.round(state.headingDeg));
  modeLabel.textContent = MODE_LABEL[state.mode];
  overlay.style.display = "block";

  const total = routeLengthMeters();
  const remaining = Math.max(total - (vehicle.travelledMeters % total), 0);
  const minutes = state.speedKmh > 0 ? Math.max(1, Math.round((remaining / 1000 / state.speedKmh) * 60)) : 0;
  const arrival = new Date(Date.now() + minutes * 60_000);
  arrivalLabel.textContent = arrival.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  remainingLabel.textContent = (remaining / 1000).toFixed(1);
  minutesLabel.textContent = String(minutes);
  costLabel.textContent = `€ ${tripCost(remaining / 1000).toFixed(2)}`;
  nextStreet.textContent = streetFor(0);

  if (state.ready) {
    if (state.follow) {
      const [lookLng, lookLat] = offsetMeters(
        state.position.lng,
        state.position.lat,
        state.headingDeg,
        LOOK_AHEAD_M,
      );
      map.jumpTo({
        center: [lookLng, lookLat],
        bearing: state.headingDeg,
        pitch: 50,
        zoom: 16.5,
      });
    }
    const projected = map.project([state.position.lng, state.position.lat]);
    state.screen = { x: projected.x, y: projected.y };
    overlay.style.left = `${projected.x}px`;
    overlay.style.top = `${projected.y}px`;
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
