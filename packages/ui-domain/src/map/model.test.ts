import { describe, expect, test } from "bun:test";
import { MapScreenModel, SOUND_MENU_MS } from "./model";
import type { Clock } from "./view";

class FakeClock implements Clock {
  now = 1_000_000;
  nowMs(): number {
    return this.now;
  }
  advance(ms: number): void {
    this.now += ms;
  }
}

function fixture() {
  const clock = new FakeClock();
  return { clock, model: new MapScreenModel(clock) };
}

describe("MapScreenModel", () => {
  test("starts driving with follow on", () => {
    const { model } = fixture();
    const view = model.update();
    expect(view.speed.value).toBe("52");
    expect(view.flags.follow).toBe(true);
    expect(view.flags.night).toBe(false);
    expect(view.vehicle.anchor).toBe("bottom-center");
    expect(view.map.pitchDeg).toBe(50);
  });

  test("moving updates the vehicle position", () => {
    const { clock, model } = fixture();
    const start = model.update().vehicle;
    clock.advance(1_000);
    const next = model.update().vehicle;
    expect(next.lat).not.toBe(start.lat);
    expect(next.lng).not.toBe(start.lng);
  });

  test("pause freezes the vehicle and resume continues", () => {
    const { clock, model } = fixture();
    model.update();
    model.dispatch({ type: "toggle-pause" });
    const frozen = model.update().vehicle;
    clock.advance(1_000);
    expect(model.update().vehicle.lat).toBe(frozen.lat);
    model.dispatch({ type: "toggle-pause" });
    clock.advance(1_000);
    expect(model.update().vehicle.lat).not.toBe(frozen.lat);
  });

  test("follow and night are independent flags", () => {
    const { model } = fixture();
    model.dispatch({ type: "toggle-follow" });
    model.dispatch({ type: "toggle-night" });
    const view = model.update();
    expect(view.flags.follow).toBe(false);
    expect(view.flags.night).toBe(true);
    expect(view.map.style).toBe("night");
    model.dispatch({ type: "recenter" });
    expect(model.update().flags.follow).toBe(true);
  });

  test("walk mode changes the speed and the estimate", () => {
    const { model } = fixture();
    model.dispatch({ type: "set-mode", mode: "walk" });
    const view = model.update();
    expect(view.speed.value).toBe("5");
    expect(view.flags.mode).toBe("walk");
    const minutes = Number(view.stats.find((stat) => stat.id === "minutes")?.value);
    expect(minutes).toBeGreaterThan(1);
  });

  test("sound menu stays open for 1.5s and closes by itself", () => {
    const { clock, model } = fixture();
    model.dispatch({ type: "toggle-sound" });
    expect(model.update().sound.visible).toBe(true);
    clock.advance(SOUND_MENU_MS - 1);
    expect(model.update().sound.visible).toBe(true);
    clock.advance(1);
    expect(model.update().sound.visible).toBe(false);
  });

  test("clicking the button again closes the menu", () => {
    const { model } = fixture();
    model.dispatch({ type: "toggle-sound" });
    expect(model.update().sound.visible).toBe(true);
    model.dispatch({ type: "toggle-sound" });
    const view = model.update();
    expect(view.sound.visible).toBe(false);
    expect(view.sound.progress).toBe(0);
  });

  test("progress grows with time and reaches 100 percent", () => {
    const { clock, model } = fixture();
    model.dispatch({ type: "toggle-sound" });
    expect(model.update().sound.progress).toBe(0);
    clock.advance(SOUND_MENU_MS / 2);
    expect(model.update().sound.progress).toBeCloseTo(0.5, 2);
    clock.advance(SOUND_MENU_MS / 2);
    const view = model.update();
    expect(view.sound.visible).toBe(false);
    expect(view.sound.progress).toBe(0);
  });

  test("selecting a sound option closes the menu and records the choice", () => {
    const { model } = fixture();
    model.dispatch({ type: "toggle-sound" });
    model.dispatch({ type: "select-sound", option: "mute" });
    const view = model.update();
    expect(view.sound.visible).toBe(false);
    expect(view.sound.selected).toBe("mute");
  });

  test("stats always expose arrival, distance, time and cost", () => {
    const { model } = fixture();
    const ids = model.update().stats.map((stat) => stat.id);
    expect(ids).toEqual(["arrival", "remaining", "minutes", "cost"]);
  });
});
