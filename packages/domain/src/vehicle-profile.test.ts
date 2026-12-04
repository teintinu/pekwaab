import { describe, expect, test } from "bun:test";
import { validateVehicleProfile, type VehicleProfile } from "./vehicle-profile";

function electric(overrides: Partial<VehicleProfile> = {}): VehicleProfile {
  return {
    id: "veh-1",
    name: "MG4",
    carriers: [
      { source: "electric", capacity: 61, level: 48, consumption_per_100km: 15.5 },
    ],
    connectors: ["ccs2", "type2"],
    mass_kg: 1650,
    drag_area_m2: 0.68,
    icon: "car",
    color: "brand.green",
    toll_category: "car",
    ...overrides,
  };
}

describe("validateVehicleProfile", () => {
  test("accepts a complete electric vehicle", () => {
    expect(validateVehicleProfile(electric())).toEqual({ valid: true, errors: [] });
  });

  test("rejects a vehicle without carriers", () => {
    expect(validateVehicleProfile(electric({ carriers: [] })).errors).toEqual([
      { code: "carrier_count", field: "carriers" },
    ]);
  });

  test("reports level, consumption and mass in a stable order", () => {
    const profile = electric({
      carriers: [
        { source: "electric", capacity: 60, level: 70, consumption_per_100km: 120 },
      ],
      mass_kg: 90,
    });
    expect(validateVehicleProfile(profile).errors).toEqual([
      { code: "level_range", field: "carriers[0].level" },
      { code: "consumption_range", field: "carriers[0].consumption_per_100km" },
      { code: "mass_range", field: "mass_kg" },
    ]);
  });
});
