/**
 * Fixture runner for the TypeScript runtime.
 *
 * Reads `spec/behavior/rules.json`, loads the fixtures of every rule that lists
 * `ts` in `runtimes`, evaluates them and prints a deterministic report.
 * Exits non-zero on a mismatch so `spec:verify` can fail the build.
 */

import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { evaluators } from "./registry";

interface RegistryRule {
  id: string;
  slug: string;
  scope: string;
  authority: string;
  runtimes: string[];
  fixture: string;
}

interface Registry {
  rules: RegistryRule[];
}

interface Fixture {
  fixture_id: string;
  rule: string;
  scope: string;
  input: unknown;
  expected?: unknown;
  expected_error?: unknown;
  notes?: string;
}

interface Result {
  fixture_id: string;
  rule: string;
  scope: string;
  status: "pass" | "fail";
  expected?: unknown;
  actual?: unknown;
}

function arg(name: string, fallback: string): string {
  const index = process.argv.indexOf(`--${name}`);
  return index >= 0 && process.argv[index + 1] ? (process.argv[index + 1] as string) : fallback;
}

function deepEqual(left: unknown, right: unknown): boolean {
  if (Object.is(left, right)) return true;
  if (typeof left !== typeof right) return false;
  if (Array.isArray(left) && Array.isArray(right)) {
    return left.length === right.length && left.every((value, index) => deepEqual(value, right[index]));
  }
  if (left && right && typeof left === "object" && typeof right === "object") {
    const leftKeys = Object.keys(left);
    const rightKeys = Object.keys(right);
    return (
      leftKeys.length === rightKeys.length &&
      leftKeys.every((key) =>
        deepEqual(
          (left as Record<string, unknown>)[key],
          (right as Record<string, unknown>)[key],
        ),
      )
    );
  }
  return false;
}

function loadFixtures(fixturesRoot: string, rule: RegistryRule): Fixture[] {
  const dir = join(fixturesRoot, rule.fixture);
  return readdirSync(dir)
    .filter((name) => name.endsWith(".json"))
    .sort()
    .map((name) => JSON.parse(readFileSync(join(dir, name), "utf8")) as Fixture);
}

function main(): void {
  const root = join(import.meta.dir, "..", "..", "..", "..");
  const rulesPath = arg("rules", join(root, "spec", "behavior", "rules.json"));
  const fixturesRoot = arg("fixtures", join(root, "spec", "fixtures"));
  const runtime = arg("runtime", "ts");
  const asJson = process.argv.includes("--json");

  const registry = JSON.parse(readFileSync(rulesPath, "utf8")) as Registry;
  const results: Result[] = [];
  const covered: string[] = [];
  const errors: string[] = [];

  for (const rule of registry.rules) {
    if (!rule.runtimes.includes(runtime)) continue;
    const evaluate = evaluators[rule.id];
    if (!evaluate) {
      errors.push(`runtime ${runtime} has no evaluator for ${rule.id}`);
      continue;
    }
    covered.push(rule.id);
    for (const fixture of loadFixtures(fixturesRoot, rule)) {
      const actual = evaluate(fixture.input);
      const expected = fixture.expected;
      const status = expected !== undefined && deepEqual(expected, actual) ? "pass" : "fail";
      results.push({
        fixture_id: fixture.fixture_id,
        rule: fixture.rule,
        scope: fixture.scope,
        status,
        expected,
        actual,
      });
    }
  }

  results.sort((left, right) => left.fixture_id.localeCompare(right.fixture_id));
  const failures = results.filter((result) => result.status === "fail").length + errors.length;

  if (asJson) {
    process.stdout.write(
      `${JSON.stringify({ runtime, results, covered_rules: covered, errors, failures }, null, 2)}\n`,
    );
  } else {
    for (const result of results) {
      process.stdout.write(
        `${result.status === "pass" ? "PASS" : "FAIL"} ${result.fixture_id} ${result.rule} (${runtime})\n`,
      );
      if (result.status === "fail") {
        process.stdout.write(`  expected: ${JSON.stringify(result.expected)}\n`);
        process.stdout.write(`  actual:   ${JSON.stringify(result.actual)}\n`);
      }
    }
    for (const error of errors) process.stdout.write(`FAIL ${error}\n`);
    process.stdout.write(`${runtime}: ${covered.length} rules, ${results.length} fixtures, ${failures} failures\n`);
  }

  if (failures > 0) process.exit(1);
}

main();
