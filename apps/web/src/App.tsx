import { useEffect, useRef, useState } from "react";
import { MapScreenModel, type Clock, type MapScreenView, type SoundOption } from "@pekwaab/ui-domain";
import { createMapLibreAdapter, type MapAdapter } from "./map/MapPort";

const MAP_ENABLED = import.meta.env.VITE_FLAG_MAP === "1";

const systemClock: Clock = { nowMs: () => Date.now() };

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
  const model = useRef<MapScreenModel | null>(null);
  const [view, setView] = useState<MapScreenView | null>(null);
  const [overlay, setOverlay] = useState({ x: 0, y: 0, visible: false });

  useEffect(() => {
    if (!container.current) {
      return undefined;
    }
    const map = createMapLibreAdapter(container.current);
    adapter.current = map;
    const screen = new MapScreenModel(systemClock);
    model.current = screen;

    const id = window.setInterval(() => {
      const next = screen.update();
      map.render(next, next.flags.follow);
      const point = map.project(next.vehicle.lng, next.vehicle.lat);
      (window as unknown as { __pekwaab: unknown }).__pekwaab = {
        speed: Number(next.speed.value),
        headingDeg: next.vehicle.headingDeg,
        follow: next.flags.follow,
        paused: next.flags.paused,
        mode: next.flags.mode,
        ready: map.ready(),
        x: point.x,
        y: point.y,
        soundVisible: next.sound.visible,
        cost: next.stats.find((stat) => stat.id === "cost")?.value,
      };
      setOverlay({ x: point.x, y: point.y, visible: map.ready() });
      setView(next);
    }, 100);

    return () => {
      window.clearInterval(id);
      map.destroy();
    };
  }, []);

  const dispatch = (intent: Parameters<MapScreenModel["dispatch"]>[0]): void => {
    model.current?.dispatch(intent);
    const next = model.current?.update();
    if (next) {
      setView(next);
      adapter.current?.render(next, next.flags.follow);
    }
  };

  if (!view) {
    return <div ref={container} data-testid="map" style={{ position: "absolute", inset: 0 }} />;
  }

  return (
    <div className="map-root">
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
          <div className="next-distance">{view.instruction.distance}</div>
          <div className="next-street">{view.instruction.street}</div>
        </div>
      </div>

      <div className="speed-badge">
        <strong data-testid="speed">{view.speed.value}</strong>
        <span>{view.speed.unit}</span>
      </div>

      <div className="panel panel-left">
        <select
          aria-label="mode"
          value={view.flags.mode}
          onChange={(event) => dispatch({ type: "set-mode", mode: event.target.value as "drive" | "walk" })}
        >
          {(view.actions.find((action) => action.id === "mode")?.options ?? []).map((option) => (
            <option key={option} value={option}>
              {option === "drive" ? "Drive" : "Walk"}
            </option>
          ))}
        </select>
        {view.actions
          .filter((action) => ["pause", "follow", "night", "sound"].includes(action.id))
          .map((action) => (
            <button
              key={action.id}
              type="button"
              aria-pressed={action.pressed}
              onClick={() => {
                if (action.id === "pause") dispatch({ type: "toggle-pause" });
                if (action.id === "follow") dispatch({ type: "toggle-follow" });
                if (action.id === "night") dispatch({ type: "toggle-night" });
                if (action.id === "sound") dispatch({ type: "open-sound" });
              }}
            >
              {action.label}
            </button>
          ))}
      </div>

      {view.sound.visible ? (
        <div data-testid="sound-menu" className="sound-menu" role="menu">
          {view.sound.options.map((option: SoundOption) => (
            <button
              key={option}
              type="button"
              role="menuitem"
              onClick={() => dispatch({ type: "select-sound", option })}
            >
              {option}
            </button>
          ))}
        </div>
      ) : null}

      <div className="panel panel-right">
        {view.stats.map((stat) => (
          <div key={stat.id}>
            <strong data-testid={stat.id === "cost" ? "cost" : undefined}>{stat.value}</strong>
            <span>{stat.label}</span>
          </div>
        ))}
      </div>
    </div>
  );
}
