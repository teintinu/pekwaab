---
name: bdd-gherkin
description: BDD with Gherkin for this workspace: scenario writing, one-scenario-at-a-time incremental flow, prototype contents (fakes, unit and UI tests), and how scenarios map to Clean Architecture layers. Use when writing acceptance criteria, `.feature` files, step definitions, prototypes or tests.
---
# BDD with Gherkin
- `.feature` files in English under `features/<capability>/<story-slug>.feature`; one Feature per Story; scenarios ≤ 5 and identical to the Story's acceptance criteria. The stack picks the runner (Cucumber, behave, pytest-bdd, godog…) — TL decides via DECISION if unclear.
- Scenarios describe user-observable behavior in domain language, no UI selectors, no SQL, no HTTP.
- **Loop, one scenario at a time:** write scenario (red) → minimal step definitions → implement through use case with fake adapters (green) → refactor toward the dependency rule → next scenario.
- **Prototype Task contains:** `.feature`, step defs, unit tests for entities/use cases, UI tests for the delivery surface, fake adapters for every port, a runnable prototype behind a feature flag, and README run instructions in the REPORT.
- Steps call the **use case boundary** (request/response models), never controllers' internals or the database.
- Real adapters (impl phase) must pass the same contract tests as the fakes.
