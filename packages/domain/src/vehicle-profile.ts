/**
 * Vehicle profile validation.
 *
 * Rule `M1-VEHICLE-001`: at least one energy carrier, unique sources, capacity,
 * level, consumption and connector invariants, mass and drag area bounds.
 * The server never stores a vehicle profile (`plan/DATA_MODEL.md` §3).
 */

export type EnergySource = "electric" | "gasoline" | "ethanol" | "diesel" | "cng";
export type ConnectorKind =
  | "type2"
  | "ccs2"
  | "chademo"
  | "tesla"
  | "j1772"
  | "gb_t"
  | "schuko";
export type VehicleIcon = "car" | "truck" | "bus" | "motorcycle";
export type TollCategory = "car" | "motorcycle" | "truck_2_axle" | "truck_3_axle";

/** One energy carrier of the vehicle. */
export interface EnergyCarrier {
  source: EnergySource;
  capacity: number;
  level: number;
  consumption_per_100km: number;
  tank_group?: string;
}

/** The profile every plan starts from. */
export interface VehicleProfile {
  id: string;
  name: string;
  carriers: EnergyCarrier[];
  connectors?: ConnectorKind[];
  mass_kg: number;
  drag_area_m2: number;
  icon: VehicleIcon;
  color: string;
  toll_category: TollCategory;
}

/** A deterministic validation failure. */
export interface ValidationIssue {
  code: string;
  field: string;
}

/** The validation outcome; invalid profiles are never clamped. */
export interface ValidationResult {
  valid: boolean;
  errors: ValidationIssue[];
}

const CONNECTORS: readonly string[] = [
  "type2",
  "ccs2",
  "chademo",
  "tesla",
  "j1772",
  "gb_t",
  "schuko",
];

const MAX_CAPACITY: Readonly<Record<EnergySource, number>> = {
  electric: 500,
  gasoline: 500,
  ethanol: 500,
  diesel: 500,
  cng: 200,
};

function capacityBound(source: EnergySource): number {
  return MAX_CAPACITY[source] ?? 500;
}

/** Validate a vehicle profile against `M1-VEHICLE-001`. */
export function validateVehicleProfile(profile: VehicleProfile): ValidationResult {
  const errors: ValidationIssue[] = [];

  if (profile.name.length < 1 || profile.name.length > 40) {
    errors.push({ code: "name_length", field: "name" });
  }

  if (profile.carriers.length < 1 || profile.carriers.length > 4) {
    errors.push({ code: "carrier_count", field: "carriers" });
  }

  const seen = new Set<string>();
  profile.carriers.forEach((carrier, index) => {
    if (seen.has(carrier.source)) {
      errors.push({ code: "duplicate_source", field: `carriers[${index}].source` });
    }
    seen.add(carrier.source);
  });

  profile.carriers.forEach((carrier, index) => {
    if (!(carrier.capacity > 0) || carrier.capacity > capacityBound(carrier.source)) {
      errors.push({ code: "capacity_range", field: `carriers[${index}].capacity` });
    }
    if (!(carrier.level >= 0) || carrier.level > carrier.capacity) {
      errors.push({ code: "level_range", field: `carriers[${index}].level` });
    }
    if (!(carrier.consumption_per_100km > 0) || carrier.consumption_per_100km >= 100) {
      errors.push({
        code: "consumption_range",
        field: `carriers[${index}].consumption_per_100km`,
      });
    }
  });

  if (profile.carriers.length > 0) {
    const electric = profile.carriers.some((carrier) => carrier.source === "electric");
    const connectors = profile.connectors ?? [];
    if (electric && connectors.length === 0) {
      errors.push({ code: "connectors_missing", field: "connectors" });
    }
    if (!electric && connectors.length > 0) {
      errors.push({ code: "connectors_not_allowed", field: "connectors" });
    }
    if (connectors.some((kind) => !CONNECTORS.includes(kind))) {
      errors.push({ code: "connectors_invalid", field: "connectors" });
    }
  }

  if (!(profile.mass_kg > 100) || profile.mass_kg > 40000) {
    errors.push({ code: "mass_range", field: "mass_kg" });
  }

  const drag = profile.drag_area_m2;
  if (!(drag > 0.2) || drag > 3.0) {
    errors.push({ code: "drag_area_range", field: "drag_area_m2" });
  }

  return { valid: errors.length === 0, errors };
}
