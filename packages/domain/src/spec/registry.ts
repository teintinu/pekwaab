/**
 * Runtime evaluators for the fixtures of `spec/`.
 *
 * A rule is executable only when it appears here; `spec/tools/lint.ts` keeps
 * the registry in `spec/behavior/rules.json` and this map in sync.
 */

import { validateVehicleProfile, type VehicleProfile } from "../vehicle-profile";

export type Evaluator = (input: unknown) => unknown;

export const evaluators: Readonly<Record<string, Evaluator>> = {
  "M1-VEHICLE-001": (input) => validateVehicleProfile(input as VehicleProfile),
};

/** Rule ids this runtime can execute. */
export function implementedRules(): string[] {
  return Object.keys(evaluators).sort();
}
