import { describe, expect, test } from "bun:test";
import { ROUTE, tripCost } from "./scenario";
import { offsetMeters, routeLengthMeters, SimulatedVehicle } from "./vehicle";

describe("SimulatedVehicle", () => {
  test("advances at the mode speed", () => {
    const vehicle = new SimulatedVehicle("drive");
    const start = vehicle.tick(0);
    const after = vehicle.tick(1);
    expect(after.speedKmh).toBe(52);
    expect(vehicle.travelledMeters).toBeCloseTo(52 / 3.6, 3);
    expect(after.lat).toBeGreaterThan(start.lat);
    expect(after.lng).toBeGreaterThan(start.lng);
  });

  test("walk mode moves slower and is reflected in the state", () => {
    const vehicle = new SimulatedVehicle("walk");
    const state = vehicle.tick(1);
    expect(state.speedKmh).toBe(5);
    expect(vehicle.travelledMeters).toBeCloseTo(5 / 3.6, 3);
  });

  test("exposes a heading in degrees", () => {
    const state = new SimulatedVehicle("drive").tick(0.5);
    expect(state.headingDeg).toBeGreaterThanOrEqual(0);
    expect(state.headingDeg).toBeLessThan(360);
  });
});

describe("route helpers", () => {
  test("routeLengthMeters sums the fixture segments", () => {
    expect(routeLengthMeters()).toBeGreaterThan(500);
    expect(ROUTE.length).toBeGreaterThan(2);
  });

  test("offsetMeters moves north when the bearing is zero", () => {
    const [lng, lat] = offsetMeters(13.4, 52.5, 0, 100);
    expect(lng).toBeCloseTo(13.4, 6);
    expect(lat).toBeGreaterThan(52.5);
  });

  test("tripCost uses consumption and price", () => {
    expect(tripCost(10)).toBeCloseTo(1.3125, 4);
    expect(tripCost(0)).toBe(0);
  });
});
