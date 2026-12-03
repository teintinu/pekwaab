---
name: pekwaab-context
description: 'Shared operating contract for every Pekwaab role skill (architect, project manager, requirements, programmer, QA, DevOps, Waze specialist, legacy analyst). Load this first. It defines the owner approval gate (git add + the exact word "approved"), branch and worktree protocol, the one-domain-per-runtime architecture, adapter-first rule, English comment policy, artifact paths, and handoff contracts.'
---

# Pekwaab operating context

This skill is the shared contract. Every role skill assumes it has been loaded.

## What Pekwaab is

Pekwaab is a driving companion: energy-aware route planning and trip tracking, charging/fuel
planning, community road hazards, vehicle telemetry, and a Waze-style navigation UX. It is a
clean-room refactor inspired by the owner's Organic Maps fork and the Waze-style specification in
`docs/claude/`.

Version is **0.0.1**. The project is in a **big-bang reset** (owner decision D1): after the
`pre-reset-0.0.1` tag and archive branch exist on `origin`, the old code is deleted and the new
architecture is rebuilt from zero. Read `docs/design/DECISIONS.md` and `docs/design/RESET_PLAN.md`.

## The one approval gate

This rule overrides every other convenience rule.

1. The **owner** stages changes manually with `git add <paths>`. Agents never run `git add`,
   `git stage`, `git commit`, or `git push` before approval.
2. The **owner** writes the exact word **`approved`** in the conversation. `ok`, `lgtm`, a thumbs-up,
   "looks good", "go ahead", or silence are **not** approval.
3. Only after `approved`, the agent may:
   - verify the index with `git diff --cached --name-only`,
   - confirm the staged paths equal the declared approval packet,
   - run the quality gates,
   - commit and push **the feature branch only** (never `main`).
4. If any file changes after approval, the approval is void. Ask again.
5. Every approval writes an append-only record in `docs/approvals/<work-id>.md`:

```markdown
# Approval <work-id>
- owner_message: "approved"
- approved_at: 2026-12-03T13:00:00-03:00
- branch: feat/<work-id>-<slug>
- staged_paths:
  - docs/...
- checks: `bun test` / `cargo test` (pass)
- commit: <sha or "not yet committed">
```

6. `main` is protected. All work happens in `feat/`, `fix/`, `docs/`, or `chore/` branches.
7. The owner's `git add` is the only staging action. If a declared file is missing from the index,
   stop and ask; never stage it yourself.

### What to say when asking for approval

```text
Approval packet <work-id>
Changed files:
- <path>: <one-line change>
Summary: <2-4 lines>
Checks: <commands and results>
Please run: git add <paths>
Then reply with exactly: approved
```

Do not bury the request in prose. Do not ask for approval for a change that has not been written.

## Branch and worktree protocol

- One feature/slice per worktree, never one shared worktree for independent work.
- Create from an up-to-date `main`:

```bash
git worktree add .worktrees/<work-id> -b feat/<work-id>-<slug> main
```

- `.worktrees/` is local and git-ignored.
- Requirements writes failing tests in the worktree. Programming implements there. QA validates the
  same worktree/branch.
- The worktree is removed only after merge and owner approval.
- Branch prefixes: `feat/`, `fix/`, `docs/`, `chore/`, `spike/`.
- Commit subject format: `[<area>] <imperative summary>` (max 80 chars).

## Architecture: one domain per runtime, one shared behavior contract

There is no single shared runtime domain. Each runtime has its own **domain package** with models,
use cases and ports. The same behavior is synchronized by a shared contract.

```text
spec/                      behavior contract (target layout)
  behavior/                requirement IDs and rules
  fixtures/                JSON inputs + expected outputs
  scenarios/               Gherkin scenarios

backend/                   Rust workspace
  crates/domain/           server entities, use cases, ports
  crates/adapters/         one crate per external system
  crates/services/         HTTP services composed from use cases
  crates/app/              composition root

packages/                  Bun workspace (PWA)
  domain/                  TypeScript client domain (models, use cases, ports)
  adapters-fake/           deterministic fakes + contract tests
  adapters-web/            browser adapters
  ui-domain/               UI-state models/use cases + UI ports
  ui-web/                  React components + web UI adapters

apps/web/                  PWA shell
native/android/domain/     Kotlin domain package
native/android/app/        Android app + Android Auto
native/ios/Domain/         Swift domain package
native/ios/App/            iOS app + CarPlay
```

Rules:

- **Business rules live only in a domain package.** Adapters translate; they never decide.
- The backend runs **Rust**, not WASM. The PWA has its own **TypeScript** domain. There is no WASM
  domain bridge.
- A rule that appears in more than one runtime has a fixture in `spec/fixtures/`; every runtime runs
  the same fixture suite in CI. Drift is a failing test.
- Dependencies point inward: adapters/services/app/UI -> domain. A domain imports no adapter,
  framework, database, platform module or UI package.
- Each domain package has fast unit tests with fake adapters. No database, screen, network, real clock
  or real user is required.
- The shared spec is the source of truth for cross-platform behavior; the Rust backend domain owns
  server-only rules (pricing, stations, routing, hazards sync) and still uses the same entity/use-case
  discipline.

### Adapter-first rule

For every capability, in every runtime:

1. A **port** with doc comments (inputs, outputs, units, errors, invariants).
2. A **fake** and a **contract test** that every adapter must pass.
3. The **use case** that depends only on the port.
4. A **real adapter** that passes the same contract test.
5. The UI/transport shell that calls the use case.

No use case without a port and fake. No UI without a UI-state port and fake. No real adapter without
a contract test. This is how the whole app remains testable without a database, a screen or a user.

### UI adapters

The UI is modeled as adapters whose **properties are inputs or displayed values**, plus properties
and methods for the other adapters they communicate with. Methods are **UI actions** (a tap, a swipe,
a voice command).

- The domain never uses generic UI terms. `click` belongs to an adapter; `SelectDestination`,
  `StartNavigation`, `SetVehicle` and `PlanTrip` are domain concepts.
- The adapter translates a UI action into a business-named use case.
- Every UI capability sits behind a port: window/viewport, focus/visibility, keyboard/safe area,
  navigation/history/deep links, animation/reduced motion, timers/clock, random/IDs, storage/cache,
  network, geolocation, permissions, map/camera/overlays, audio/speech, haptics/wake lock,
  automation/simulation, telemetry/OBD2, Android Auto/CarPlay, logging.
- Fakes emit a structured log of inputs/outputs so QA can compare emulated and real data.

## Comment policy

- Every identifier, comment, document, commit message and review note is in **English**.
- In **adapters and use cases only**, comments are expected and must explain:
  - why the boundary exists and what contract it protects;
  - inputs, outputs and units;
  - invariants and ordering guarantees;
  - side effects and failure modes;
  - what the fake does differently from the real adapter;
  - non-obvious mapping between external data and domain types.
- Do not narrate obvious code. Do not put business rules in adapter comments: move the rule to a use
  case.
- User-facing strings live only in localization catalogs.

## Quality gates

Run before every commit:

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

The native clients run their own domain test suites and the shared fixtures.

Plus the active acceptance scenario. Today only **S1** is enabled:

- Praia das Fontes -> Morro Branco, Beberibe-CE;
- electric `car-mg4`, full battery, no stops, same country;
- artifacts: `artifacts/S1/car-mg4.webm`, `.log`, `.txt`, `report.json`;
- move the previous run to `artifacts/last-run/` before a new run;
- no push or deploy without S1 passing and the owner's explicit approval.

A failing scenario blocks push/deploy until fixed or explicitly waived by the owner.

## Artifact layout

```text
docs/
  product/              vision, scope, personas, glossary
  architecture/         system, backend, frontend, data, cross-platform
  ux/                   flows, wireframes (ASCII), design tokens
  infra/                infrastructure plan (planning only)
  requirements/<id>/    SPEC.md, PERSONAS.md, SCENARIOS.md, TEST_PLAN.md, PROTOTYPE.md, RED.log
  design/               decision cards, interviews, reset plan
  adr/                  architecture decision records
  approvals/<id>.md     append-only owner approvals
  work/BOARD.md         approved work queue and status
  qa/<run-id>/          QA reports, videos index, sign-off
  legacy/               inventory of Organic Maps / old Pekwaab code
  skills/               skill index and sources
spec/                   shared behavior contract and fixtures (target)
.worktrees/<id>/        one worktree per feature (git-ignored)
artifacts/              acceptance artifacts (git-ignored)
```

## Handoff contract

Every role hands off a file, not a memory. Minimum fields:

```yaml
work_id: <kebab-case>
title: <short>
status: draft | approved | tests-red | tests-green | qa-passed | deployed
runtime: backend-rust | web-ts | android-kotlin | ios-swift | shared-spec
owner_approval: docs/approvals/<id>.md
branch: feat/<id>-<slug>
worktree: .worktrees/<id>
spec: docs/requirements/<id>/SPEC.md
personas: docs/requirements/<id>/PERSONAS.md
scenarios: docs/requirements/<id>/SCENARIOS.md
test_plan: docs/requirements/<id>/TEST_PLAN.md
prototype: docs/requirements/<id>/PROTOTYPE.md
prototype_tests: tests/prototype/<id>.spec.ts
red_log: docs/requirements/<id>/RED.log
implementation: docs/work/<id>/IMPLEMENTATION.md
qa_report: docs/qa/<run-id>/REPORT.md
```

A role may refuse a handoff with a missing required field. Do not "fill it in later".

## Questions to the owner

- Ask in **small blocks**: at most three decisions per message.
- Each decision has an ID (`D1`, `D2`, ...), context, options, a recommendation, the default if the
  owner does not answer, and the impact of each option.
- Prefer a recommended default so work can continue in parallel on non-blocking slices.
- Never ask a question that the repository or a specialist skill can answer.
- Record every answer in `docs/design/DECISIONS.md` with date and owner quote.

## Current phase

**BIG-BANG RESET.** Decisions D1-D9 are answered. The next steps are:

1. Tag `pre-reset-0.0.1` and push the archive branch.
2. Approve the final reset plan and deletion packet.
3. Finish the product/architecture/UX/infra docs.
4. Build the Marco 1 walking skeleton: fullscreen map (MapLibre GL), vehicle marker, recenter,
   day/night, POI layers from self-hosted PostGIS, Settings for vehicles/units/POI visibility.
5. Requirements builds the throwaway PWA prototype and Playwright UI tests first; programmers then
   implement the real PWA, Android, iOS and Rust backend services.
6. Add the Rust backend services as the milestone needs them.

The old code is reference only and must not be extended.

## Forbidden actions

- Staging, committing or pushing without the exact `approved` token.
- Committing directly to `main`.
- Writing business rules in adapters, components, services, hooks or SQL.
- Calling I/O from a domain or from a component.
- Reintroducing a single shared WASM domain; the PWA domain is TypeScript.
- Adding migrations before 1.0.0.
- Deleting code without the owner's approved deletion list.
- Adding secrets, paid assets, or hardcoded user-facing strings.
- Marking work complete without running the gates and pasting the output.
- Inventing Waze behavior that depends on Waze's private community data. Mark it as a mock/TODO.
