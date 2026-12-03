# Pekwaab cross-platform contract

Status: **draft for owner approval** — 2026-12-03.
Owner decisions: D1 (big-bang), D3 (native packages, business-named actions), D4 (Rust backend), D5
(spec + fixtures, one domain per platform), D7 (MapLibre GL), D8 (self-hosted PostGIS POIs), D9
(requirements prototype + Playwright before programming).
Depends on: [SYSTEM.md](SYSTEM.md), [BACKEND.md](BACKEND.md), [FRONTEND.md](FRONTEND.md),
[DATA.md](DATA.md).

The three clients are one product. They share behavior, not code. This document defines the mechanism
that keeps them synchronized, what happens when they diverge, and how a rule is added without breaking
parity.

## 1. The synchronization model

```text
spec/behavior/requirements.md     what the product must do (REQ-*)
spec/behavior/rules.json          rule registry: scope, authority, binding per runtime
spec/behavior/fixture.schema.json every fixture must validate against this
spec/behavior/tolerance.md        rounding and float comparison policy
spec/fixtures/**                  input + expected output, one file per case
spec/scenarios/**                 Gherkin for user-visible flows
                │
                ▼
    four implementations of the same rules
    ┌──────────────┬──────────────┬──────────────┬──────────────┐
    │ TypeScript   │ Kotlin       │ Swift        │ Rust         │
    │ packages/    │ native/      │ native/      │ backend/     │
    │  domain      │  android/    │  ios/Domain  │  crates/     │
    │              │  domain      │              │  domain      │
    └──────┬───────┴──────┬───────┴──────┬───────┴──────┬───────┘
           └──────────────┴──────────────┴──────────────┘
                          every runtime runs the same fixtures in CI
                          a missing binding or a different output fails the gate
```

There is no shared runtime library. A rule that exists in more than one runtime exists as independent
code with independent tests, and the fixture is the only thing that makes the outputs equal.

## 2. What is shared and what is platform-specific

| Shared (contract) | Platform-specific (adapter or shell) |
|---|---|
| Requirement IDs and rule definitions | rendering framework and component tree |
| Fixtures, expected outputs, error kinds | map renderer and tile engine |
| Entity fields, units, rounding, tie-breaks | navigation and history primitives |
| API request/response contract and error `code` values | permission UX and request timing |
| Screen inventory and information architecture | audio, TTS/STT engine and voice activation |
| State names (`Idle`, `ChoosingDestination`, `ReviewingRoute`, `Navigating`, `Arrived`, `Offline`) | storage technology behind `StoragePort` |
| Validation rules and the message *keys* they select | background execution model |
| i18n key names and the locale set | Android Auto / CarPlay templates |
| Icon semantic names (`car`, `hazard.pothole`, `poi.fuel`) | icon font/SF Symbols mapping |
| Accessibility minimums (44×44, labels, focus order) | focus ring style, haptic feedback feel |
| Day/night *semantics* | colour values per platform token file |
| Freshness windows and cache rules | cache implementation |
| Offline queue semantics | queue storage engine |
| Feature-flag evaluation | flag transport and caching |

A difference in the right column is acceptable and expected. A difference in the left column is drift
and must fail a test.

## 3. Contract tree and formats

```text
spec/
├─ behavior/
│  ├─ requirements.md        one line per REQ-*, links to the rule and its fixtures
│  ├─ rules.json             rule registry with scope, authority and per-runtime bindings
│  ├─ fixture.schema.json    JSON Schema for fixtures
│  └─ tolerance.md           rounding, epsilon, ordering policy
├─ fixtures/
│  ├─ shared/<rule>/<case>.json    all four runtimes
│  ├─ client/<rule>/<case>.json    PWA, Android, iOS (never the server)
│  └─ server/<rule>/<case>.json    Rust only
├─ scenarios/*.feature       Gherkin, one file per flow
└─ tools/
   ├─ lint.ts                schema + registry + binding + tolerance lint
   └─ verify.ts              orchestrator behind `bun run spec:verify`
```

`spec/tools/` is the only executable code inside `spec/`. It has no product dependency and no network
access.

`<rule>` directory names are the kebab-case form of the rule name (`EvaluateHazardAlerts` →
`evaluate-hazard-alerts`). The registry is the source of truth for the rule name; the directory is only
navigation, and `spec:lint` fails when the two disagree.

### 3.1 Fixture format

```json
{
  "fixture_id": "FX-HAZ-004-cone-60deg-in-range",
  "requirement": "REQ-HZ-004",
  "rule": "EvaluateHazardAlerts",
  "scope": "shared",
  "authority": "shared-rule",
  "input": {
    "driver": { "point": { "lat": -4.16, "lon": -38.10 }, "heading_deg": 90, "speed_mps": 13.0 },
    "hazards": [
      { "id": "h1", "kind": "pothole", "point": { "lat": -4.16, "lon": -38.098 }, "confidence_bp": 6000 },
      { "id": "h2", "kind": "pothole", "point": { "lat": -4.16, "lon": -38.080 }, "confidence_bp": 6000 }
    ],
    "now_ms": 1730000000000
  },
  "expected": {
    "alerts": [{ "hazard_id": "h1", "distance_m": 222.4, "bearing_deg": 90.0, "eta_s": 17.1 }]
  },
  "tolerance": { "distance_m": 0.5, "eta_s": 0.5, "bearing_deg": 0.2 },
  "notes": "h2 is behind the 60 degree cone and must not alert."
}
```

Rules for fixture files:

- `fixture_id` is unique and stable: `FX-<AREA>-<NNN>-<slug>`. Never renumber an existing case.
- `rule` must exist in `spec/behavior/rules.json`; the registry decides the scope, and the file's
  directory must match it.
- `input` contains plain data only: no functions, no clock reads, no I/O. Every implicit input (now,
  ids, permissions, network state) is an explicit field.
- `expected` is the complete relevant output. For large payloads, use `"expected_file": "route.json"`
  beside the fixture instead of inlining.
- `expected_error` replaces `expected` for failure cases:
  `{ "kind": "validation", "field": "carriers[0].capacity", "code": "validation_failed" }`. The message
  text is never compared.
- `tolerance` is optional and only for floats; absence means exact comparison. It may not exceed the
  maximum in `spec/behavior/tolerance.md`.
- `unordered` lists JSON pointers whose arrays are compared without order (e.g. `"hazards"`). Anything
  not listed is order-sensitive.
- `notes` explains the case in one or two sentences; it is documentation, not a behavior.

### 3.2 Rule registry

```json
{
  "EvaluateHazardAlerts": {
    "requirement": "REQ-HZ-004",
    "scope": "shared",
    "authority": "shared-rule",
    "bindings": {
      "typescript": "packages/domain/src/use_case/evaluate_hazard_alerts.ts#evaluateHazardAlerts",
      "kotlin": "native/android/domain/src/main/kotlin/com/pekwaab/domain/use_case/EvaluateHazardAlerts.kt#EvaluateHazardAlerts",
      "swift": "native/ios/Domain/Sources/PekwaabDomain/UseCase/EvaluateHazardAlerts.swift#EvaluateHazardAlerts",
      "rust": "backend/crates/domain/src/use_cases/evaluate_hazard_alerts.rs#EvaluateHazardAlerts"
    }
  }
}
```

`authority` values:

| Authority | Meaning | Who runs it |
|---|---|---|
| `shared-rule` | implemented by every client and the server | all four |
| `server-rule` | implemented only by the server; clients consume the result | Rust; others must **not** implement it |
| `display-rule` | pure presentation mapping (units, rounding for display) | clients only |

## 4. Runtimes and runners

| Runtime | Module | Runner entry point | Test framework | Command |
|---|---|---|---|---|
| TypeScript | `packages/domain` | `test/spec/runner.ts` | `bun test` | `bun run spec:ts` |
| Kotlin | `native/android/domain` | `src/test/kotlin/com/pekwaab/domain/spec/SpecFixtureTest.kt` | JUnit 5 parameterized | `./gradlew :domain:test` |
| Swift | `native/ios/Domain` | `Tests/PekwaabDomainTests/SpecFixtureTests.swift` | XCTest (dynamic cases) | `swift test` |
| Rust | `backend/crates/domain` | `tests/spec_fixtures.rs` | `cargo test -p pekwaab-domain` | `cargo test` |

### 4.1 Runner contract

Every runner behaves the same way, so the orchestrator can trust the reports:

1. Resolve the spec directory from `PEKWAAB_SPEC_DIR`, defaulting to `<repo>/spec`.
2. Load every fixture whose `scope` includes this runtime (`shared` + the runtime's own scope).
3. Dispatch by `rule`. **A rule without a binding is `missing`, and `missing` is a failure.**
4. Compare `expected` with the produced value using §6 semantics.
5. Write one JSON report to `artifacts/spec/<runtime>.json` (plus a JUnit XML when the framework
   supports it) and exit non-zero on any failure, any `missing` binding or any fixture that failed to
   parse.
6. Never skip a fixture because a port is unavailable. If a required port is missing, the fixture is
   `error`, not `skipped`.

Report shape:

```json
{
  "runtime": "kotlin",
  "runtime_version": "2.0.21",
  "spec_version": "2026-12-03",
  "fixtures": [
    { "fixture_id": "FX-HAZ-004-cone-60deg-in-range", "rule": "EvaluateHazardAlerts",
      "status": "pass", "duration_ms": 3 }
  ],
  "summary": { "total": 41, "passed": 40, "failed": 1, "missing": 0, "error": 0 }
}
```

`status` is one of `pass`, `fail`, `missing`, `error`.

### 4.2 Orchestrator

`bun run spec:verify` runs `spec/tools/lint.ts` first, then each runtime runner, then merges the
reports into `artifacts/spec/verify.json`:

```text
fixture                                    ts      kotlin   swift    rust
FX-HAZ-004-cone-60deg-in-range             pass    pass     pass     pass
FX-FCS-002-unknown-price-not-zero          —       —        —        pass
FX-UNI-003-miles-from-meters               pass    pass     pass     —
```

A cell is `—` only when the scope excludes that runtime. Any other gap fails the gate. A missing report
file is a failure, not an empty success.

`spec:verify --reports-only` merges reports that already exist, for local iteration and for a CI merge
job that does not re-run the suites.

## 5. Expected outputs: comparison semantics

| Type | Comparison | Example |
|---|---|---|
| Integer, string, bool, enum, null | exact | `price_source: "unknown"`, `cost_minor: null` |
| Money (`*_minor`) | exact integer | `24756` |
| Unit price (`*_micros`) | exact integer | `1390000` |
| Float with `tolerance` | `abs(actual − expected) ≤ tolerance` | `distance_m: 222.4 ± 0.5` |
| Float without `tolerance` | exact | counts, indices |
| Arrays | order-sensitive unless the pointer is in `unordered` | alerts are nearest-first |
| Objects | keys in `expected` must match; extra keys in the actual output are a failure unless `allow_extra: true` | prevents silent field additions |
| Timestamps from a clock | explicit input (`now_ms`), never the wall clock | reproducible |
| Locale text | never compared; only keys and codes are | no English copy in fixtures |

Rounding follows [DATA.md](DATA.md) §2.2 and is frozen by `spec/behavior/tolerance.md`:

- distance 0.5 m, duration 0.5 s, speed 0.05 m/s, bearing 0.2°, energy 0.001 kWh, fuel 0.01 L/kg,
  money and price integers exact.
- A runtime that needs a wider tolerance must change `spec/behavior/tolerance.md` through the approval
  gate. Widening a tolerance inside a test is a defect, not a fix.

## 6. CI drift detection

Target workflow (`.github/workflows/spec.yml`, rebuilt with the new tree):

```text
job spec-lint      bun run spec:lint                 schema, registry, bindings, tolerance
job spec-ts        bun run spec:ts          ─┐
job spec-kotlin    ./gradlew :domain:test    │ each uploads artifacts/spec/<runtime>.json
job spec-swift     swift test                │
job spec-rust      cargo test -p pekwaab-domain ─┘
job spec-gate      bun run spec:verify --reports-only
                   fails when any fixture is failed, missing or error; posts the matrix
```

Rules the gate enforces:

1. **No silent skip.** A runtime that does not report a fixture for its scope fails the gate.
2. **No missing binding.** `spec-lint` checks that every `shared`/`client` rule has a binding file and
   that the declared symbol exists; a stub that throws is `error`, not `pass`.
3. **No scope smuggling.** A `server` fixture may not be implemented by a client; the lint fails if a
   client binding appears for a `server-rule`.
4. **No fixture mutation in the same commit as an implementation.** A fixture change and the matching
   domain change land together in an approval packet; the diff is visible to the owner before commit.
5. **Deterministic.** Fixtures contain `now_ms`, ids and permissions; a runner that reads the wall
   clock or the network flake is fixed, not retried.
6. **The matrix is the evidence.** The merged `verify.json` and the PR comment are attached to the QA
   report for a behavior change.

A local pre-push hook runs `bun run spec:verify` so drift is usually caught before CI. The hook is a
convenience; the gate is CI.

## 7. How to add a rule

Behavior changes go through the owner gate in `AGENTS.md`: spec + domain first, approval, then
adapters and UI.

1. **Write the requirement.** Add `REQ-<AREA>-<NNN>` to `spec/behavior/requirements.md` with one
   sentence and the ports it needs. If it contradicts an accepted decision, stop and ask.
2. **Register the rule.** Add it to `spec/behavior/rules.json` with `scope` and `authority`. Choose
   `server-rule` when the rule needs a catalogue or community data; `shared-rule` when it must work
   offline; `display-rule` when it only maps a value for display.
3. **Write the fixtures.** At least: one happy path, one edge (missing data, zero, boundary) and one
   error case when the rule can fail. Put each file in the directory matching the scope.
4. **Add a Gherkin scenario** in `spec/scenarios/` when the rule is user-visible, referencing the
   requirement and the fixture ids.
5. **Implement in the TypeScript domain** with fake-based unit tests; run `bun run spec:ts` and
   `bun run spec:lint`.
6. **Stop for approval.** Present the spec diff, the domain diff and the red/green evidence.
7. **After approval, implement in Kotlin, Swift and (for shared/server rules) Rust.** Add the binding
   path to the registry. Every implementation runs the same fixtures; no implementation may add a
   special case not covered by one.
8. **Wire the UI.** In each client, add the UI-domain command and the UI port method if needed. The UI
   action is translated once, in `ui-domain`; components and adapters stay unchanged
   ([FRONTEND.md](FRONTEND.md) §9).
9. **Prove parity.** Run the gate, attach `verify.json`, and walk the parity checklist below. Register
   an exception in §9 only if a platform cannot comply, with the owner's approval.

A rule may be removed the same way: delete the fixtures, the registry entry and every binding in one
packet.

## 8. Parity checklist

Run before declaring a cross-platform change done. Every item is yes/no; a "no" needs a registered
exception or a TODO naming the missing client.

- [ ] The rule exists in `spec/behavior/rules.json` with the correct scope and authority.
- [ ] Every fixture for the rule validates against `fixture.schema.json`.
- [ ] Every runtime required by the scope reports `pass` for every fixture.
- [ ] No runtime reports `missing` or `error`.
- [ ] The new fixture cases include an edge case and, where applicable, an error case.
- [ ] Money is compared as integers; no float equality on money.
- [ ] Floats stay inside `spec/behavior/tolerance.md`; no tolerance was widened locally.
- [ ] Ordering and tie-breaks are the same in all runtimes (queue order, alerts order, stop order).
- [ ] `unknown` states produce the same shape (null cost, `price_source: "unknown"`), never zero.
- [ ] The same validation produces the same message *key* and field path on every client.
- [ ] Units: canonical in, display conversion only in the client display layer.
- [ ] The requirement ID appears in the code comment or test name that implements it.
- [ ] The screen, labels, empty/error/offline/permission states exist on all three clients.
- [ ] The i18n keys exist in every supported locale; no literal copy was added.
- [ ] The UI action maps to the same business-named command on all three clients.
- [ ] Android Auto and CarPlay expose the equivalent surface, or an exception is registered.
- [ ] Offline behavior is identical: queue order, attempts cap, cached-data banner.
- [ ] Telemetry and permissions degrade to the same documented states.
- [ ] Day/night, reduced motion and accessibility minimums hold on every client.
- [ ] The acceptance scenario was re-run when the change touches a driven flow.
- [ ] `bun run spec:verify` and the per-runtime gates are green, with evidence attached.
- [ ] The owner approved the spec + domain packet before adapters and UI changed.

## 9. Platform-specific exceptions

Some platform constraints are real, not debt. An exception is valid only when it is written here, has
the owner's approval recorded in `docs/approvals/`, and is reflected in `docs/REQUIREMENTS.md`.

| ID | Platform | Constraint | Allowed difference | Still required |
|---|---|---|---|---|
| PX-1 | Android Auto | template restrictions forbid custom map overlays and free-form lists | hazard list limited to the template's item count; no custom POI layer toggle in the car | same alerts, same order, same voice prompts |
| PX-2 | CarPlay | no arbitrary text input while driving | destination entry by list, recents, saved places or voice only | same results and same validation |
| PX-3 | Web | no background location when the tab is closed | guidance pauses; no fake keep-alive | explicit "guidance paused" state |
| PX-4 | Web | speech recognition availability varies by browser | `speechAvailable: false` shows the text/list path | same destination resolution once text exists |
| PX-5 | iOS | background execution limits for long trips | position updates may be sparse | stale position is marked, never shown as live |
| PX-6 | All | OBD-II hardware may be absent | telemetry port reports unsupported | manual level entry always available |

Anything not in this table is drift.

## 9.1 Prototype is not a runtime

D9 adds a requirements-phase PWA prototype with Playwright UI tests. The prototype:

- is throwaway code under `prototypes/<work-id>/`, never merged into `apps/web`;
- is not a fourth implementation of the behavior and does not get a spec binding;
- validates the interaction, states and acceptance criteria before programming;
- produces Playwright tests that become the UI contract for the real PWA, Android and iOS work.

If the prototype reveals a rule change, the rule goes through the spec + fixtures + owner approval
loop before any real implementation. The prototype cannot become the source of truth.

## 10. Anti-patterns

| Wrong | Why it fails | Right |
|---|---|---|
| "We'll match the other platform by hand later" | drift is invisible until a driver notices | fixture now, TODO with an owner only if unavoidable |
| Implementing a `server-rule` in a client "for speed" | two authorities, two answers | call the API; cache the result with a timestamp |
| Adding a rule with no fixture "because only one platform uses it" | it will be copied | fixture in `client` scope |
| Comparing a formatted string between platforms | locale differences are not behavior | compare values and keys |
| A tolerance bump inside a test | hides a real rounding disagreement | change `tolerance.md` through approval |
| A fixture that reads the clock or the network | flakes, then gets skipped | explicit `now_ms` and explicit inputs |
| Copying a Kotlin implementation into Swift | divergence at the first fix | independent implementation behind the same fixtures |
| Skipping a fixture because a port is unsupported | green build, broken product | return the documented unsupported state and assert it |

## 11. Definition of done for a cross-platform change

1. `REQ-*` written, rule registered, fixtures in the right scope.
2. Every runtime in scope passes every fixture, reported in `artifacts/spec/verify.json`.
3. The UI action maps to one business-named command per client, and the mapping is identical.
4. Parity checklist walked; exceptions registered with owner approval.
5. `bun run spec:verify`, the four runtime gates and the affected acceptance scenario are green.
6. The owner approved the spec + domain packet before adapters and UI landed.
