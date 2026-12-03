# Shared behavior contract

`spec/` is the source of truth for behavior that must be identical across runtimes. It is not a
runtime: the Rust backend, the TypeScript PWA, the Kotlin Android domain and the Swift iOS domain each
implement the rule in their own domain package and run the same fixture.

```text
spec/
├─ README.md              this file
├─ behavior/
│  ├─ README.md           rule registry format
│  └─ marco1.md           Marco 1 rules
├─ fixtures/
│  ├─ README.md           fixture format
│  └─ <rule-id>/          one folder per rule
└─ scenarios/
   └─ <milestone>.feature Gherkin scenarios (human-readable, not executed yet)
```

## Non-negotiable rules

- A behavior shared by more than one runtime **must** have a fixture here.
- A runtime that implements a shared rule must run its fixture; a missing binding is a failure, not a
  skip.
- Expected outputs are compared as values, not formatted strings. Tolerance is explicit per fixture.
- No fixture reads the clock, the network, the locale or a random source. Time and IDs are inputs.
- No secret, personal data or precise private location in a fixture. Use the public test coordinates
  from `docs/ux/FLOWS.md`.

## Rule registry

Each rule has a stable ID (`M1-THEME-001`), a scope, the runtimes that implement it, the fixture path
and the owner decision. See `behavior/README.md`.

## Fixture format

See `fixtures/README.md`. The short version:

```json
{
  "rule": "M1-UNITS-001",
  "scope": "client",
  "input": { "value": 12.4, "from": "km", "to": "mi" },
  "expected": { "value": 7.705, "tolerance": 0.001 }
}
```

## Runtimes

| Runtime | Domain package | Fixture runner | Command |
|---|---|---|---|
| Rust backend | `backend/crates/domain` | `tests/spec_fixtures.rs` | `cargo test -p pekwaab-domain` |
| TypeScript PWA | `packages/domain` | `packages/domain/test/spec` | `bun test` |
| Kotlin Android | `native/android/domain` | `src/test/.../SpecFixtureTest.kt` | `./gradlew :domain:test` |
| Swift iOS | `native/ios/Domain` | `Tests/SpecFixtureTests` | `swift test` |

`bun run spec:verify` runs every runner and writes `artifacts/spec/verify.json`. Drift is a failing
gate.

## How to add or change a rule

1. Write the rule in `behavior/<milestone>.md` with a stable ID.
2. Add the fixture and expected output.
3. Add the domain implementation and its unit test in every runtime that owns the rule.
4. Run `bun run spec:verify`; all bound runtimes must pass.
5. Stop for the owner's approval of the spec + domain packet (AGENTS.md).
6. Only then change adapters, UI and services.

## Prototype relationship (D9)

The requirements prototype may consume fixtures and Playwright fakes. It is not a runtime binding and
must not be added to the registry. Its Playwright tests become the UI contract for the real
implementations, but the shared rule still lives in `spec/` and in each domain package.
