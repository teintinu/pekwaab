/** Validate the registry, the fixture schema and the rule/fixture bindings. */

import { loadContract } from "./contract";

const contract = loadContract();
for (const error of contract.errors) process.stderr.write(`spec:lint: ${error}\n`);
if (contract.errors.length > 0) process.exit(1);
process.stdout.write(
  `spec:lint ok: ${contract.rules.length} rules, ${contract.fixtures.length} fixtures\n`,
);
