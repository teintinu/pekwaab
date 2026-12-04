# Behaviour contract

Shared requirements, rules and fixtures for every runtime (`plan/SPECs.md` §4).

- `requirements.md` — requirement ids and their rules.
- `rules.json` — the rule registry: one entry per rule with `id`, `slug`, `scope`,
  `authority`, `runtimes` and the `fixture` directory.
- `fixture.schema.json` — schema every fixture must satisfy.

Tools:

```bash
bun run spec:lint    # registry, schema, rule/fixture bindings
bun run spec:verify  # runs every declared runtime and prints the covered rules
```

A rule exists only when it is registered here **and** has a fixture; a rule whose
`runtimes` list names a runtime with no runner fails `spec:verify` instead of
being skipped. Android, iOS and Rust runners are added when those runtimes exist.
