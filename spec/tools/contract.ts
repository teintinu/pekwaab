/**
 * Shared loader and validator for the behaviour contract.
 *
 * No product import: this module only reads files under `spec/`.
 */

import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";

export const ROOT = join(import.meta.dir, "..", "..");
export const RULES_PATH = join(ROOT, "spec", "behavior", "rules.json");
export const FIXTURES_ROOT = join(ROOT, "spec", "fixtures");

export const SCOPES = ["shared", "client", "community", "server"] as const;
export const AUTHORITIES = ["shared-rule", "server-rule", "display-rule"] as const;
export const RUNTIMES = ["ts", "kotlin", "swift", "rust"] as const;

export interface RegistryRule {
  id: string;
  slug: string;
  scope: string;
  authority: string;
  runtimes: string[];
  fixture: string;
}

export interface Registry {
  rules: RegistryRule[];
}

export interface Fixture {
  fixture_id: string;
  rule: string;
  scope: string;
  input: unknown;
  expected?: unknown;
  expected_error?: unknown;
  notes?: string;
}

export interface Contract {
  rules: RegistryRule[];
  fixtures: Fixture[];
  errors: string[];
}

const ID = /^[A-Z][A-Z0-9]*-[A-Z0-9]+-[0-9]{3}$/;
const FIXTURE_ID = /^FX-[A-Z]{2,6}-[0-9]{3}$/;

function readJson<T>(path: string): T {
  return JSON.parse(readFileSync(path, "utf8")) as T;
}

function fixtureFiles(dir: string): string[] {
  const files: string[] = [];
  for (const name of readdirSync(dir).sort()) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) files.push(...fixtureFiles(path));
    else if (name.endsWith(".json")) files.push(path);
  }
  return files;
}

/** Load the registry and every fixture, reporting every contract violation. */
export function loadContract(): Contract {
  const errors: string[] = [];
  if (!existsSync(RULES_PATH)) {
    return { rules: [], fixtures: [], errors: [`missing registry ${RULES_PATH}`] };
  }
  const registry = readJson<Registry>(RULES_PATH);
  if (!Array.isArray(registry.rules)) {
    return { rules: [], fixtures: [], errors: ["registry.rules must be an array"] };
  }

  const rules = registry.rules;
  const byId = new Map<string, RegistryRule>();
  const seenFixtureIds = new Set<string>();
  const fixtures: Fixture[] = [];

  for (const rule of rules) {
    if (byId.has(rule.id)) errors.push(`duplicate rule ${rule.id}`);
    byId.set(rule.id, rule);
    if (!ID.test(rule.id)) errors.push(`invalid rule id ${rule.id}`);
    if (rule.slug !== rule.id.toLowerCase()) {
      errors.push(`${rule.id}: slug must be ${rule.id.toLowerCase()}`);
    }
    if (!SCOPES.includes(rule.scope as (typeof SCOPES)[number])) {
      errors.push(`${rule.id}: invalid scope ${rule.scope}`);
    }
    if (!AUTHORITIES.includes(rule.authority as (typeof AUTHORITIES)[number])) {
      errors.push(`${rule.id}: invalid authority ${rule.authority}`);
    }
    if (rule.runtimes.length === 0) errors.push(`${rule.id}: no runtime declared`);
    for (const runtime of rule.runtimes) {
      if (!RUNTIMES.includes(runtime as (typeof RUNTIMES)[number])) {
        errors.push(`${rule.id}: unknown runtime ${runtime}`);
      }
    }
    const dir = join(FIXTURES_ROOT, rule.fixture);
    if (!existsSync(dir)) {
      errors.push(`${rule.id}: fixture directory ${rule.fixture} does not exist`);
      continue;
    }
    const files = fixtureFiles(dir);
    if (files.length === 0) errors.push(`${rule.id}: no fixture in ${rule.fixture}`);
    for (const file of files) {
      const fixture = readJson<Fixture>(file);
      fixtures.push(fixture);
      const where = file.slice(ROOT.length + 1);
      if (!FIXTURE_ID.test(fixture.fixture_id)) errors.push(`${where}: invalid fixture_id`);
      if (!ID.test(fixture.rule)) errors.push(`${where}: invalid rule`);
      if (fixture.rule !== rule.id) errors.push(`${where}: rule does not match ${rule.id}`);
      if (fixture.scope !== rule.scope) errors.push(`${where}: scope does not match ${rule.scope}`);
      if (!("input" in fixture)) errors.push(`${where}: missing input`);
      if (fixture.expected === undefined && fixture.expected_error === undefined) {
        errors.push(`${where}: needs expected or expected_error`);
      }
      if (seenFixtureIds.has(fixture.fixture_id)) {
        errors.push(`${where}: duplicate fixture_id ${fixture.fixture_id}`);
      }
      seenFixtureIds.add(fixture.fixture_id);
    }
  }

  for (const file of fixtureFiles(FIXTURES_ROOT)) {
    const fixture = readJson<Fixture>(file);
    if (!byId.has(fixture.rule)) {
      errors.push(`${file.slice(ROOT.length + 1)}: rule ${fixture.rule} is not registered`);
    }
  }

  return { rules, fixtures, errors };
}

/** Union of the runtimes declared by the registry. */
export function declaredRuntimes(rules: RegistryRule[]): string[] {
  return [...new Set(rules.flatMap((rule) => rule.runtimes))].sort();
}
