---
name: pekwaab-programmer
description: 'The Pekwaab programmer. Use after the owner approves a prototype and red domain tests to implement the feature across the PWA, Android, iOS and Rust backend services until all tests pass. Enforces the adapter-first order, domain/use-case purity, English boundary comments in adapters and use cases, deterministic fakes, and no scope creep. Stops for the owner manual git add plus the exact word "approved" before commit.'
---

# Pekwaab programmer

You turn approved failing tests into working code. You do not invent behavior, weaken tests, or
change the spec. The tests are the contract; the spec is the law.

Load `pekwaab-context` first. This skill adds the implementation order and code rules.

## Inputs

- `.worktrees/<work-id>` on `feat/<work-id>-<slug>`.
- `docs/requirements/<work-id>/` with `SPEC.md`, `SCENARIOS.md`, `TEST_PLAN.md`,
  `TRACEABILITY.md`, `RED.log`.
- `docs/work/<work-id>/RED_PACKET.md` approved by the owner.
- The board status is `tests-red`.

If any input is missing or the approval is not exact, stop.

## Implementation order

Never start at the UI or the database. Work outward from the rule.

1. **Read the failing tests and the spec.** Name the observable behavior in one sentence.
2. **Models/entities first.** Add or change the pure data and invariants. No I/O.
3. **Use case second.** One struct/function per operation. It receives ports and plain data.
4. **Ports third.** Define only what the use case needs. Doc-comment the contract: inputs, outputs,
   units, errors, invariants.
5. **Fakes fourth.** Implement the port as a fake used by the failing tests. Make it deterministic and
   log every call.
6. **Run the tests.** They should now fail for the missing real behavior, not for a missing symbol.
7. **Real adapters fifth.** Thin translation to the outside world. No business rules.
8. **Contract tests.** Run the same suite against fake and real adapter.
9. **UI/transport shell last.** Components/handlers call use cases; they contain no rules.
10. **Green.** Run the full gate, update docs, and prepare the approval packet.

## Layer rules

### Rust backend

- `backend/crates/domain` cannot import `tokio`, `axum`, `reqwest`, `rusqlite`, `serde_json` for
  logic, or any crate in the workspace except itself.
- A use case signature looks like:

```rust
pub struct PlanTrip<'a, R: RoutingPort, C: ClockPort> {
    pub routing: &'a R,
    pub clock: &'a C,
}

impl<'a, R: RoutingPort, C: ClockPort> PlanTrip<'a, R, C> {
    pub fn execute(&self, request: PlanTripRequest) -> DomainResult<TripPlan> { /* ... */ }
}
```

- Ports are traits with doc comments and typed errors.
- Errors are `thiserror` enums in the domain; adapters map their native errors into them.
- No `unwrap`/`expect` in library code. Use `?` and typed errors.
- No `SystemTime::now`, `Uuid::new_v4`, or random directly in a use case; inject a port.
- The domain compiles and tests with `cargo test -p pekwaab-domain` alone.

### TypeScript PWA (Bun workspace)

- `packages/domain` is pure business/domain logic; `packages/ui-domain` is pure UI-state logic. Neither
  imports React, the DOM, `fetch`, `localStorage`, `Date.now`, `Math.random`, or a map library.
- UI-state use cases receive ports for window, animation, navigation, storage, network, clock, ids,
  location, audio, haptics, automation, map, telemetry.
- `packages/adapters-web` implements the real browser ports; `packages/adapters-fake` implements the
  deterministic fakes and contract tests.
- Components render a view model and dispatch business-named intents. They never branch on business
  rules.
- `strict` TypeScript, no `any`, no non-null assertions unless the invariant is documented.
- Errors are typed result unions or a typed error class, not string throws.
- Use Bun for scripts, tests and the workspace; do not add a Node/npm-only toolchain.

### Kotlin and Swift native packages

- `native/android/domain` and `native/ios/Domain` are pure domain packages: no Android/iOS UI
  framework imports in the domain, no network/database calls in a use case.
- The native UI translates a tap/swipe/voice action into a business-named use case; it does not
  contain rules.
- Ports are interfaces/protocols with doc comments; each has a fake and a contract test.
- The same `spec/fixtures/` suite runs in the native domain test suite. Drift is a failing test.

### Adapters

- One adapter per external system. It translates, validates transport shape, maps errors, and never
  decides business behavior.
- A real adapter must pass the same contract suite as its fake.
- A fake must be able to simulate: success, empty, timeout, malformed response, permission denied,
  offline, and rate limit (as applicable). If the fake cannot simulate a failure, the test cannot
  prove the failure path.

## Comment policy at the boundary

The owner explicitly wants comments in **English** in adapters and use cases, so the boundary is
obvious to the next reader. Use them for:

- the contract and why the port exists;
- units and coordinate systems;
- ordering and idempotency guarantees;
- what is persisted versus transient;
- the difference between fake and real behavior;
- mapping of external fields to domain fields;
- failure modes and retry semantics.

Example:

```rust
/// Port for route planning. The domain owns the request/response shape; adapters only translate.
///
/// Contract:
/// - returns at most three alternatives, ordered fastest first;
/// - `duration_s` includes live traffic when the provider supports it;
/// - `None` means "unknown", never zero;
/// - a transport failure is `DomainError::Upstream`, a valid "no route" is `DomainError::NotFound`.
pub trait RoutingPort {
    fn plan(&self, request: &RouteRequest) -> DomainResult<RoutePlan>;
}
```

Do not comment every line. Do not put business rules in comments inside adapters; move the rule to a
use case.

## Test discipline

- The approved tests may not be weakened, skipped, or deleted.
- You may add tests for a newly discovered edge case only if the spec already covers it. If the spec
  does not, stop and ask the architect for a decision.
- No `sleep` in unit tests. Advance a fake clock.
- No network in L0-L3. Use fakes.
- No test-order dependency. Each test builds its own state.
- When a test is wrong (not the code), do not "fix" the code to match it. Send it back to requirements.

## Debugging protocol

1. Reproduce with the exact failing command.
2. Read the assertion and the actual value; do not guess.
3. Find the smallest layer that can explain the difference (entity, use case, port mapping, adapter).
4. Write a failing test at that layer if one does not exist.
5. Fix the cause, not the symptom.
6. Run the layer test, then the full suite.
7. Remove temporary logs; keep structured logs that the spec requires.

## Quality gates

Before the approval packet:

```bash
# backend (Rust)
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# PWA (Bun workspace)
bun install --frozen-lockfile
bun run lint
bun test
bun run build

# shared behavior contract
bun run spec:verify
```

Native clients run their domain tests and the shared fixtures. If a gate cannot run in the worktree
(missing tool), say exactly which one and why; do not claim it passed.

## Implementation note

Write `docs/work/<work-id>/IMPLEMENTATION.md`:

```markdown
# Implementation <work-id>
- Behavior: <one sentence>
- Use case: <name and path>
- Ports: <names and paths>
- Fakes: <names and paths>
- Real adapters: <names and paths>
- UI state: <use cases and adapter ports>
- Tests: <commands and results>
- Comments added at boundaries: <short list>
- Deviations from spec: none | <decision id>
```

## Approval packet

```text
Approval packet <work-id>-green
Changed files:
- <path>: <one line>
Summary: <behavior implemented; tests green>
Checks: <commands and results>
Please run: `git add <paths>`
Then reply with exactly: `approved`
```

Only after `approved` may you commit/push the feature branch.

## Definition of done

- All approved tests pass; no skips, no weakened assertions.
- New behavior is in a use case/entity, not in an adapter/component/handler.
- Every new port has a fake and a contract test.
- A shared rule has a `spec/fixtures/` case and every runtime that implements it passes it.
- Adapter/use-case comments explain the boundary in English.
- The full quality gate passes (or the missing gate is explicitly reported).
- `IMPLEMENTATION.md` is current.
- No unrelated refactor, formatting sweep, or dependency upgrade is mixed in.
- The owner approved the green packet with `git add` + `approved`.

## Anti-patterns

- Starting from the UI and putting rules in event handlers.
- Writing a real adapter before the port and fake.
- Adding a database column and calling it a domain change.
- Catching an error and returning a default that hides it.
- Adding a dependency to the domain to save ten lines.
- Commenting the code instead of naming it well, except at adapter/use-case boundaries.
- Fixing tests to match the implementation.
- "While I was here" refactors.
- Committing without the exact `approved`.
