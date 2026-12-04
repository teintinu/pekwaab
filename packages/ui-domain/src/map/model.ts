import { MODE_SPEED_KMH, ROUTE, ROUTE_STREETS, tripCost, type Mode } from "./route";
import { routeLengthMeters, SimulatedVehicle } from "./vehicle";
import { AutoDismiss } from "./autoDismiss";
import type { Clock, MapIntent, MapScreenView, SoundOption } from "./view";

/** How long the sound menu stays open after a tap. */
export const SOUND_MENU_MS = 1_500;
/** Camera look-ahead so the vehicle sits near the bottom of the screen. */
export const LOOK_AHEAD_METERS = 150;

function formatClock(ms: number): string {
  const date = new Date(ms);
  const hours = String(date.getHours()).padStart(2, "0");
  const minutes = String(date.getMinutes()).padStart(2, "0");
  return `${hours}:${minutes}`;
}

/**
 * State machine behind the M1 map screen.
 *
 * Owns every piece of behaviour the UI needs — including timers such as the
 * sound menu — so the whole screen can be asserted without drawing anything.
 */
export class MapScreenModel {
  private readonly clock: Clock;
  private readonly vehicle = new SimulatedVehicle("drive");
  private position = { lng: ROUTE[0][0], lat: ROUTE[0][1] };
  private heading = 0;
  private lastTickMs: number;
  private paused = false;
  private follow = true;
  private night = false;
  private mode: Mode = "drive";
  private sound: SoundOption = "all";
  private readonly soundMenu = new AutoDismiss(SOUND_MENU_MS);

  constructor(clock: Clock) {
    this.clock = clock;
    this.lastTickMs = clock.nowMs();
  }

  /** Advance time and return the full view model. */
  update(): MapScreenView {
    const now = this.clock.nowMs();
    const dt = Math.min(Math.max((now - this.lastTickMs) / 1000, 0), 0.5);
    this.lastTickMs = now;
    if (!this.paused && dt > 0) {
      const next = this.vehicle.tick(dt);
      this.position = { lng: next.lng, lat: next.lat };
      this.heading = next.headingDeg;
    }
    return this.view(now);
  }

  /** Apply a user intent. */
  dispatch(intent: MapIntent): void {
    switch (intent.type) {
      case "toggle-pause":
        this.paused = !this.paused;
        break;
      case "toggle-follow":
        this.follow = !this.follow;
        break;
      case "recenter":
        this.follow = true;
        break;
      case "toggle-night":
        this.night = !this.night;
        break;
      case "set-mode":
        this.mode = intent.mode;
        this.vehicle.setMode(intent.mode);
        break;
      case "toggle-sound":
        this.soundMenu.toggle(this.clock.nowMs());
        break;
      case "select-sound":
        this.sound = intent.option;
        this.soundMenu.close();
        break;
    }
  }

  private view(now: number): MapScreenView {
    const total = routeLengthMeters();
    const remainingMeters = Math.max(total - (this.vehicle.travelledMeters % total), 0);
    const speed = MODE_SPEED_KMH[this.mode];
    const minutes = Math.max(1, Math.round((remainingMeters / 1000 / speed) * 60));
    const arrival = now + minutes * 60_000;
    const soundVisible = this.soundMenu.isOpen(now);
    return {
      map: {
        bearingDeg: this.heading,
        pitchDeg: 50,
        lookAheadMeters: LOOK_AHEAD_METERS,
        style: this.night ? "night" : "day",
      },
      vehicle: {
        anchor: "bottom-center",
        lng: this.position.lng,
        lat: this.position.lat,
        headingDeg: this.heading,
        shape: "disc",
      },
      instruction: {
        turn: "straight",
        distance: "100 m",
        street: ROUTE_STREETS[0] ?? "Continue",
      },
      speed: { value: String(speed), unit: "km/h" },
      stats: [
        { id: "arrival", value: formatClock(arrival), label: "arrival" },
        { id: "remaining", value: (remainingMeters / 1000).toFixed(1), label: "km" },
        { id: "minutes", value: String(minutes), label: "min" },
        { id: "cost", value: `€ ${tripCost(remainingMeters / 1000).toFixed(2)}`, label: "fuel" },
      ],
      actions: [
        { id: "mode", label: "Mode", value: this.mode, options: ["drive", "walk"] },
        { id: "pause", label: this.paused ? "Resume" : "Pause", pressed: this.paused },
        { id: "follow", label: "Follow", pressed: this.follow },
        { id: "night", label: "Night", pressed: this.night },
        { id: "sound", label: "Sound", pressed: soundVisible },
      ],
      sound: {
        visible: soundVisible,
        progress: this.soundMenu.progress(now),
        options: ["mute", "alerts", "all"],
        selected: this.sound,
      },
      flags: { paused: this.paused, follow: this.follow, night: this.night, mode: this.mode },
    };
  }
}
