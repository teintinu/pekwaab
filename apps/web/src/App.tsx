import { useEffect, useRef, useState } from "react";
import { createMapLibreAdapter, type MapAdapter } from "./map/MapPort";
import { ROUTE, tripCost, type Mode } from "./map/scenario";
import { offsetMeters, routeLengthMeters, SimulatedVehicle } from "./map/vehicle";

const MAP_ENABLED = import.meta.env.VITE_FLAG_MAP === "1";

interface Snapshot {
  speed: number;
  heading: number;
  remainingMeters: number;
  minutes: number;
  arrival: string;
  cost: number;
}

function formatArrival(minutes: number): string {
  const arrival = new Date(Date.now() + minutes * 60_000);
  return arrival.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
}

export function App() {
  return MAP_ENABLED ? <MapScreen /> : <Disabled />;
}

function Disabled() {
  return (
    <main data-testid="map-disabled" style={{ padding: 24 }}>
      <h1>Map disabled</h1>
      <p>Enable the feature flag VITE_FLAG_MAP=1 to run the M1 map screen.</p>
    </main>
  );
}

function MapScreen() {
  const container = useRef<HTMLDivElement>(null);
  const adapter = useRef<MapAdapter | null>(null);
  const vehicle = useRef(new SimulatedVehicle("drive"));
  const position = useRef({ lng: ROUTE[0][0], lat: ROUTE[0][1] });
  const heading = useRef(0);
  const controls = useRef({ paused: false, follow: true, night: false, mode: "drive" as Mode });
  const tickRef = useRef(0);

  const [snapshot, setSnapshot] = useState<Snapshot>({
    speed: 0,
    heading: 0,
    remainingMeters: 0,
    minutes: 0,
    arrival: "--:--",
    cost: 0,
  });
  const [, forceRender] = useState(0);
  const [overlay, setOverlay] = useState({ x: 0, y: 0, visible: false });

  useEffect(() => {
    if (!container.current) {
      return undefined;
    }
    const map = createMapLibreAdapter(container.current, ROUTE);
    adapter.current = map;

    const id = window.setInterval(() => {
      tickRef.current += 1;
      if (!controls.current.paused) {
        const next = vehicle.current.tick(0.1);
        position.current = { lng: next.lng, lat: next.lat };
        heading.current = next.headingDeg;
      }
      const state = {
        lng: position.current.lng,
        lat: position.current.lat,
        headingDeg: heading.current,
      };
      map.render(state, controls.current.follow, controls.current.night);
      const point = map.project(state);
      setOverlay({ x: point.x, y: point.y, visible: map.ready() });
      const total = routeLengthMeters();
      const remainingMeters = Math.max(total - (vehicle.current.travelledMeters % total), 0);
      const speed = controls.current.mode === "walk" ? 5 : 52;
      const minutes = Math.max(1, Math.round((remainingMeters / 1000 / speed) * 60));
      setSnapshot({
        speed,
        heading: heading.current,
        remainingMeters,
        minutes,
        arrival: formatArrival(minutes),
        cost: tripCost(remainingMeters / 1000),
      });
      (window as unknown as { __pekwaab: unknown }).__pekwaab = {
        speed,
        heading: heading.current,
        remainingMeters,
        cost: tripCost(remainingMeters / 1000),
        x: point.x,
        y: point.y,
        ready: map.ready(),
        paused: controls.current.paused,
        follow: controls.current.follow,
        mode: controls.current.mode,
      };
    }, 100);

    return () => {
      window.clearInterval(id);
      map.destroy();
    };
  }, []);

  const toggle = (key: keyof typeof controls.current): void => {
    if (key === "mode") {
      return;
    }
    controls.current = { ...controls.current, [key]: !controls.current[key] };
    forceRender((value) => value + 1);
  };

  const setMode = (mode: Mode): void => {
    controls.current = { ...controls.current, mode };
    vehicle.current.setMode(mode);
    forceRender((value) => value + 1);
  };

  return (
    <div style={{ position: "relative", height: "100%", overflow: "hidden" }}>
      <div ref={container} data-testid="map" style={{ position: "absolute", inset: 0 }} />
      <div
        data-testid="vehicle"
        style={{
          position: "absolute",
          left: overlay.x,
          top: overlay.y,
          width: 2,
          height: 2,
          display: overlay.visible ? "block" : "none",
          pointerEvents: "none",
          zIndex: 2,
        }}
      >
        <div className="vehicle-disc" />
      </div>
      <div className="instruction">
        <span className="turn">↑</span>
        <div>
          <div className="next-distance">100 m</div>
          <div className="next-street">Alte Jakobstraße</div>
        </div>
      </div>
      <div className="speed-badge">
        <strong data-testid="speed">{Math.round(snapshot.speed)}</strong>
        <span>km/h</span>
      </div>
      <div className="panel panel-left">
        <select aria-label="mode" value={controls.current.mode} onChange={(event) => setMode(event.target.value as Mode)}>
          <option value="drive">Drive</option>
          <option value="walk">Walk</option>
        </select>
        <button type="button" aria-pressed={controls.current.paused} onClick={() => toggle("paused")}>
          {controls.current.paused ? "Resume" : "Pause"}
        </button>
        <button type="button" aria-pressed={controls.current.follow} onClick={() => toggle("follow")}>
          Follow
        </button>
        <button type="button" aria-pressed={controls.current.night} onClick={() => toggle("night")}>
          Night
        </button>
      </div>
      <div className="panel panel-right">
        <div><strong data-testid="arrival">{snapshot.arrival}</strong><span>arrival</span></div>
        <div><strong>{(snapshot.remainingMeters / 1000).toFixed(1)}</strong><span>km</span></div>
        <div><strong>{snapshot.minutes}</strong><span>min</span></div>
        <div><strong data-testid="cost">€ {snapshot.cost.toFixed(2)}</strong><span>fuel</span></div>
      </div>
    </div>
  );
}
