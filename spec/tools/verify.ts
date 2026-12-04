/**
 * Orchestrator for `bun run spec:verify`.
 *
 * Lints the contract, then executes every declared runtime and fails closed when
 * a runtime has no runner or a fixture mismatches. Prints the covered rule ids.
 */

import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { ROOT, declaredRuntimes, loadContract } from "./contract";

interface RuntimeResult {
  runtime: string;
  results: Array<{
    fixture_id: string;
    rule: string;
    scope: string;
    status: string;
    expected?: unknown;
    actual?: unknown;
  }>;
  covered_rules: string[];
  errors: string[];
  failures: number;
}

const RUNNERS: Readonly<Record<string, string[]>> = {
  ts: ["bun", join(ROOT, "packages", "domain", "src", "spec", "run-fixtures.ts")],
};

const contract = loadContract();
if (contract.errors.length > 0) {
  for (const error of contract.errors) process.stderr.write(`spec:verify: ${error}\n`);
  process.exit(1);
}

const runtimes = declaredRuntimes(contract.rules);
const covered = new Map<string, Set<string>>();
let failures = 0;

for (const runtime of runtimes) {
  const command = RUNNERS[runtime];
  if (!command) {
    process.stderr.write(`spec:verify: no runner for runtime ${runtime}\n`);
    failures += 1;
    continue;
  }
  const [executable, script] = command as [string, string];
  const run = spawnSync(executable, [script, "--runtime", runtime, "--json"], {
    cwd: ROOT,
    encoding: "utf8",
    env: process.env,
  });
  if (run.status !== 0 && run.stdout.trim() === "") {
    process.stderr.write(`spec:verify: ${runtime} runner crashed\n${run.stderr}\n`);
    failures += 1;
    continue;
  }
  const report = JSON.parse(run.stdout) as RuntimeResult;
  for (const error of report.errors) process.stderr.write(`spec:verify: ${runtime}: ${error}\n`);
  for (const result of report.results) {
    process.stdout.write(
      `${result.status === "pass" ? "PASS" : "FAIL"} ${result.fixture_id} ${result.rule} (${runtime})\n`,
    );
    if (result.status === "fail") {
      failures += 1;
      process.stdout.write(`  expected: ${JSON.stringify(result.expected)}\n`);
      process.stdout.write(`  actual:   ${JSON.stringify(result.actual)}\n`);
    }
    if (!covered.has(result.rule)) covered.set(result.rule, new Set());
    covered.get(result.rule)?.add(runtime);
  }
  failures += report.errors.length;
}

const missing = contract.rules.filter((rule) => !covered.has(rule.id));
for (const rule of missing) {
  process.stderr.write(`spec:verify: ${rule.id} has no executed fixture\n`);
  failures += 1;
}

process.stdout.write("\nCoverage\n");
for (const rule of contract.rules) {
  const runtimesForRule = [...(covered.get(rule.id) ?? [])].sort();
  process.stdout.write(`  ${rule.id}: ${runtimesForRule.length > 0 ? runtimesForRule.join(", ") : "none"}\n`);
}

if (failures > 0) {
  process.stderr.write(`\nspec:verify failed: ${failures} problem(s)\n`);
  process.exit(1);
}
process.stdout.write(`\nspec:verify ok: ${contract.rules.length} rules, ${contract.fixtures.length} fixtures\n`);
