import { useEffect, useRef } from "react";
import { useAtomValue, useSetAtom } from "jotai";
import { offsetMeters, type MapScreenView, type SoundOption } from "@pekwaab/ui-domain";
import { AutoDismissButton } from "@pekwaab/ui-web";
import { createMapLibreAdapter, type MapAdapter } from "./map/MapPort";
import {
  intentAtom,
  mapViewAtom,
  store,
  tickAtom,
  vehicleScreenAtom,
} from "./state/map";

const MAP_ENABLED = import.meta.env.VITE_FLAG_MAP === "1";

const SOUND_LABEL: Record<SoundOption, string> = {
  mute: "Mute",
  alerts: "Alerts",
  all: "All",
};

function SoundIcon() {
  return (
    <svg width="16" height="16" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
      <path d="M4 9v6h4l5 4V5L8 9H4z" fill="currentColor" />
      <path d="M16 8.5a4 4 0 0 1 0 7" stroke="currentColor" strokeWidth="1.6" fill="none" strokeLinecap="round" />
      <path d="M18.5 6a7.5 7.5 0 0 1 0 12" stroke="currentColor" strokeWidth="1.6" fill="none" strokeLinecap="round" />
    </svg>
  );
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
  const view = useAtomValue(mapViewAtom);
  const overlay = useAtomValue(vehicleScreenAtom);
  const dispatch = useSetAtom(intentAtom);
  const tick = useSetAtom(tickAtom);

  useEffect(() => {
    if (!container.current) {
      return undefined;
    }
    const map = createMapLibreAdapter(container.current);
    adapter.current = map;

    const paint = (next: MapScreenView) => {
      map.render(next, next.flags.follow);
      const point = map.project(next.vehicle.lng, next.vehicle.lat);
      const [aheadLng, aheadLat] = offsetMeters(
        next.vehicle.lng,
        next.vehicle.lat,
        next.map.bearingDeg,
        60,
      );
      const ahead = map.project(aheadLng, aheadLat);
      store.set(vehicleScreenAtom, { x: point.x, y: point.y, visible: map.ready() });
      (window as unknown as { __pekwaab: unknown }).__pekwaab = {
        speed: Number(next.speed.value),
        headingDeg: next.vehicle.headingDeg,
        follow: next.flags.follow,
        paused: next.flags.paused,
        mode: next.flags.mode,
        ready: map.ready(),
        x: point.x,
        y: point.y,
        aheadX: ahead.x,
        aheadY: ahead.y,
        soundVisible: next.sound.visible,
        cost: next.stats.find((stat) => stat.id === "cost")?.value,
      };
    };

    paint(store.get(mapViewAtom));
    const unsubscribe = store.sub(mapViewAtom, () => paint(store.get(mapViewAtom)));
    const timer = window.setInterval(() => store.set(tickAtom), 100);

    return () => {
      window.clearInterval(timer);
      unsubscribe();
      map.destroy();
    };
  }, [tick]);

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
          .filter((action) => ["pause", "follow", "night"].includes(action.id))
          .map((action) => (
            <button
              key={action.id}
              type="button"
              aria-pressed={action.pressed}
              aria-label={action.label}
              onClick={() => {
                if (action.id === "pause") dispatch({ type: "toggle-pause" });
                if (action.id === "follow") dispatch({ type: "toggle-follow" });
                if (action.id === "night") dispatch({ type: "toggle-night" });
              }}
            >
              {action.label}
            </button>
          ))}
        <AutoDismissButton
          label="Sound"
          pressed={view.sound.visible}
          progress={view.sound.progress}
          onToggle={() => dispatch({ type: "toggle-sound" })}
          icon={<SoundIcon />}
        />
      </div>

      {view.sound.visible ? (
        <div data-testid="sound-menu" className="sound-menu" role="menu" aria-label="Sound">
          {view.sound.options.map((option: SoundOption) => (
            <button
              key={option}
              type="button"
              role="menuitemradio"
              aria-checked={view.sound.selected === option}
              onClick={() => dispatch({ type: "select-sound", option })}
            >
              {SOUND_LABEL[option]}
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
