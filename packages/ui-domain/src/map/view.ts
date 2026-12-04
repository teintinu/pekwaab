import type { Mode } from "./route";

/** Clock port: the UI layer never reads the system time directly. */
export interface Clock {
  nowMs(): number;
}

export type SoundOption = "mute" | "alerts" | "all";

export type MapIntent =
  | { type: "toggle-pause" }
  | { type: "toggle-follow" }
  | { type: "toggle-night" }
  | { type: "recenter" }
  | { type: "set-mode"; mode: Mode }
  | { type: "toggle-sound" }
  | { type: "select-sound"; option: SoundOption };

export interface StatView {
  id: "arrival" | "remaining" | "minutes" | "cost";
  value: string;
  label: string;
}

export interface ActionView {
  id: "mode" | "pause" | "follow" | "night" | "sound";
  label: string;
  pressed?: boolean;
  value?: string;
  options?: string[];
}

/** Everything the renderer needs: what to draw and where to anchor it. */
export interface MapScreenView {
  map: {
    bearingDeg: number;
    pitchDeg: number;
    lookAheadMeters: number;
    style: "day" | "night";
  };
  vehicle: {
    anchor: "bottom-center";
    lng: number;
    lat: number;
    headingDeg: number;
    shape: "disc";
  };
  instruction: {
    turn: "straight";
    distance: string;
    street: string;
  };
  speed: { value: string; unit: string };
  stats: StatView[];
  actions: ActionView[];
  sound: { visible: boolean; progress: number; options: SoundOption[]; selected: SoundOption };
  flags: { paused: boolean; follow: boolean; night: boolean; mode: Mode };
}
