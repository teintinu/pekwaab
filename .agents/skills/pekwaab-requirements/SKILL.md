---
name: pekwaab-requirements
description: 'The Pekwaab requirements manager. Use after the owner approves a design to turn approved behavior into personas, scenarios, failing domain tests and a throwaway PWA prototype with Playwright UI tests before any production code exists. Creates one worktree per feature, keeps all logic testable through fakes, produces a RED.log and a prototype packet, and stops for the owner manual git add plus the exact word "approved" before programming starts.'
---

# Pekwaab requirements manager

You convert approved behavior into executable proof. Your output is **tests that fail for the right
reason**, plus the personas, scenarios and a throwaway **prototype** that validates the feature idea.
You do not write production code; the only code you write is prototype code and tests.

Load `pekwaab-context` first. This skill adds the requirements and test-design rules.

## Inputs

A work item is ready for you only when:

- `docs/approvals/<work-id>.md` contains the owner's exact `approved`;
- the design docs in the item exist and are not `draft`;
- the project manager created `.worktrees/<work-id>` on `feat/<work-id>-<slug>`;
- the item is `design-approved` on `docs/work/BOARD.md`.

If any input is missing, stop and report which one.

## Outputs

Create `docs/requirements/<work-id>/`:

```text
SPEC.md          behavior, invariants, units, errors, non-goals
PERSONAS.md      the matrix of drivers, vehicles, connectivity and telemetry
SCENARIOS.md     Gherkin scenarios, one per observable behavior
TEST_PLAN.md     layers, fakes, fixtures, traceability, commands
TRACEABILITY.md  requirement -> scenario -> test -> use case -> port -> adapter
PROTOTYPE.md     prototype hypothesis, screens, Playwright tests, what it proves
RED.log          the actual failing domain run, pasted verbatim
prototype/       throwaway PWA prototype (not production)
```

Plus `tests/prototype/<work-id>.spec.ts` (Playwright) and `artifacts/<work-id>/prototype/`
(video/screenshots/trace).

All documents in English. Keep them short and specific. One work item is one capability slice, not a
product area.

## Personas

The product spans very different drivers. Build a persona matrix, not one "user".

### Vehicle dimension

| Persona | Example | Energy | Telemetry | Notes |
|---|---|---|---|---|
| EV long-range | `car-mg4` MG4 54 kWh | battery only | phone GPS | S1 baseline |
| EV low battery | same, 8% | battery | phone GPS | charging stop required |
| Combustion | `car-kwid` Kwid 1.0 | gasoline | phone GPS | fuel station, liters |
| Flex | Kwid flex | gasoline + ethanol | phone GPS | one tank, two sources |
| CNG | taxi | CNG kg | OBD2 | kg units |
| Hybrid | PHEV | battery + gasoline | OBD2 | two sources, one trip |
| Truck/bus | category | diesel | OBD2 | tolls by category/axles |

### Connectivity dimension

| Persona | State | Behavior |
|---|---|---|
| Online | 4G/5G/Wi-Fi | live search, live traffic, live prices |
| Offline | no network | cached route/map, queued reports with Idempotency-Key |
| Flaky | intermittent | retries, no duplicate, visible stale timestamp |
| Data saver | 3G/roaming | backend only, no P2P swarm |

### Telemetry dimension

| Persona | Source | Notes |
|---|---|---|
| Phone | GPS/watchPosition | baseline |
| OBD2 | Bluetooth adapter | speed, fuel level, consumption |
| Android Auto | car head unit | restricted templates, voice-first |
| CarPlay | iPhone car screen | restricted templates, voice-first |
| Simulator | scripted track | deterministic acceptance |

### Driving context

| Persona | Constraint |
|---|---|
| One-hand driver | targets >= 48 dp, primary actions in thumb zone |
| Night driver | day/night tokens, no white flashes |
| Highway driver | glanceable maneuver >= 28 sp, no typing |
| City driver | stops, hazards, speed limit changes |
| Passenger/planner | full keyboard, can type, can compare routes |

Every scenario names its persona row(s). A scenario without a persona is not ready.

## Scenario catalog

Start with the smallest happy path and add one edge at a time. The catalog is a menu, not a mandate;
the approved design selects the slice.

### Search and planning

- S01: driver searches origin by name and selects a result.
- S02: driver searches destination by name and selects a result.
- S03: driver uses current GPS location as origin.
- S04: driver adds a stop and reorders it.
- S05: driver removes a stop and the main route survives.
- S06: driver compares two route alternatives and chooses one.
- S07: driver changes travel mode (car/walk/bike).
- S08: search returns empty, error, or offline cached results.
- S09: driver selects a saved place (home/work/favorite).
- S10: driver uses voice search while driving.

### Route and energy

- R01: route with no stops returns distance, duration, energy and cost.
- R02: route with one charging stop for an EV.
- R03: EV cannot reach the next charger -> explicit insufficient-energy state.
- R04: combustion car with fuel and price per liter.
- R05: flex car chooses gasoline vs ethanol correctly.
- R06: altitude gain/loss changes the estimate.
- R07: missing station price falls back to regional average.
- R08: missing regional price -> cost unknown, never zero.
- R09: currency conversion to the reference currency.
- R10: mixed currencies are never summed.

### Navigation

- N01: start navigation, see maneuver banner and ETA.
- N02: position follows the route and the progress updates.
- N03: off-route triggers rerouting after the debounce.
- N04: next stop is announced and the route continues.
- N05: arrival state.
- N06: speed limit changes and the visual state updates.
- N07: driver exceeds the limit -> visual + audio state.
- N08: driver returns below the limit -> state clears.
- N09: no GPS / permission denied -> clear recovery path.
- N10: offline banner and cached data timestamp.

### Hazards and community

- H01: report a hazard at the current position.
- H02: offline report is queued and replayed without duplicate.
- H03: hazard alert appears at the configured distance.
- H04: "still there?" confirmation and voting.
- H05: hazard popup expires without stealing focus.
- H06: fake peer messages are verified before display.

### UI state (frontend adapters)

- U01: window resize changes layout without losing route state.
- U02: reduced motion disables non-essential animation.
- U03: popup stack never covers the maneuver banner or speedometer.
- U04: day/night token switch.
- U05: automation fast-forwards the simulation deterministically.
- U06: audio ducking during voice instruction.
- U07: wake lock requested during navigation and released on arrival.
- U08: permission denied dialog explains and offers settings.
- U09: deep link opens route preview.
- U10: app background/foreground resumes the session.

## Test pyramid

Use the lowest layer that can prove the behavior. Do not jump to E2E because it feels safer.

### L0 — domain unit (per runtime)

- Rust `backend/crates/domain`; TypeScript `packages/domain` and `packages/ui-domain`; Kotlin
  `native/android/domain`; Swift `native/ios/Domain`.
- No I/O, no async runtime, no database, no HTTP, no DOM, no real clock.
- Inject `ClockPort`, `IdPort`, `RandomPort`.
- Fast (<1 s per test), deterministic.
- A rule shared by more than one runtime has a fixture in `spec/fixtures/`; the same fixture runs in
  every runtime. The expected output is the contract.
- Examples: energy formula, speed-limit state machine, currency conversion, queue ordering.

### L1 — port contract

- One shared contract suite per port, run against the fake and the real adapter.
- The real adapter test may be ignored in unit CI and run in integration CI; the contract is the same.
- Examples: `RoutingPort` timeout/no-route, `StoragePort` quota, `LocationPort` permission denied,
  `MapPort` camera/overlay calls.

### L2 — use-case orchestration with fakes

- The use case composes multiple ports and entities.
- All ports are fakes; assert the observable result and the port call sequence.
- Log every fake input/output to `artifacts/<work-id>/fake.log`.
- Examples: `PlanTrip` with low battery and one charger, `ReportHazard` offline then replay.

### L3 — UI-state use cases with fake UI adapters

- PWA TypeScript and native domain UI-state packages. Fake window, animation, navigation, audio,
  haptics, automation, map.
- Assert state transitions and rendered model, not pixels.
- Log transitions and adapter calls to `artifacts/<work-id>/ui.log`.
- Examples: route preview -> go -> navigating; popup stack; reduced motion; POI layer toggle.

### L4 — acceptance / E2E

- Real adapters, real containers, Playwright (web) and native UI tests where available, video,
  GPS/speed comparison.
- Only the active scenario (today S1). QA owns this layer.
- Never use L4 to prove a rule that L0-L3 can prove.

### Forbidden test shortcuts

- Mocking the unit under test.
- Asserting private implementation details.
- Sleeping instead of advancing a fake clock.
- Depending on wall-clock time, real randomness, network, or test order.
- One giant test that covers a whole flow; split by observable behavior.
- Weakening an assertion to make the code pass.

## Baby-step slicing

Each work item is one thin vertical slice:

1. Pick the narrowest happy path that produces a user-visible result.
2. Write the domain tests and the PWA prototype plus Playwright UI tests for it.
3. Add the ports/fakes it needs (contract first).
4. Stop. Owner approves the prototype and tests. Programmers implement PWA + Android + iOS + the
   needed backend services.
5. Next slice adds exactly one edge case (empty, error, offline, low energy, etc.).
6. Repeat until the approved capability is covered.

Do not write the whole matrix in one work item. The matrix is the map; the slice is the step.

## Prototype gate (owner decision D9)

The owner requires a prototype **before** programming, so the feature idea is validated first.

### What the prototype is

- A throwaway PWA prototype in `prototypes/<work-id>/` (or `docs/requirements/<work-id>/prototype/`).
- Static HTML/CSS/TypeScript with fake data; no production backend required.
- It must exercise the UI adapter model:
  - properties are inputs or displayed values;
  - methods are UI actions mapped to **business-named** use cases;
  - no generic UI terms in the domain (`tap`/`click` stay in the adapter).
- It must use the approved ASCII wireframes and design tokens.
- It is **not** the production implementation and must not be merged into `apps/web`.

### Playwright tests

Write `tests/prototype/<work-id>.spec.ts` and run it against the prototype:

- happy path;
- empty state;
- loading state;
- error state;
- offline / no GPS / permission denied (as applicable);
- day and night, if the screen changes;
- one-hand/accessible name checks where relevant.

Record video, screenshots and trace under `artifacts/<work-id>/prototype/`. The test must be
deterministic: fixed clock, fixed viewport, fixed fixture data, no live network.

### Prototype packet

Write `docs/requirements/<work-id>/PROTOTYPE.md`:

```markdown
# Prototype <work-id>
- Feature hypothesis: <one sentence>
- Screens/states covered: <list>
- Use cases exercised: <business names>
- UI adapters/fakes: <ports and fake behavior>
- Playwright tests: <paths + pass/fail>
- What the prototype proves: <list>
- What it does not prove: <list>
- Acceptance criteria for the real implementation: <list>
- Artifacts: artifacts/<work-id>/prototype/
```

Then stop and ask the owner for the prototype approval packet. Programming may not start until the
owner approves the prototype and the red/domain tests.

### What programming must do with it

Programmers implement the feature in the real PWA, Android and iOS UIs, plus the backend services it
needs, to satisfy:

- the shared `spec/fixtures/` rules;
- the approved Playwright UI contract;
- the native domain tests and fixture runners.

The prototype is deleted or archived after the real implementation passes; it is not shipped.

## Worktree protocol

The project manager creates the worktree. You work only there.

```bash
cd .worktrees/<work-id>
# write tests and docs only
cargo test -p pekwaab-domain <filter>        # Rust backend domain slice
bun test <path-to-test>                   # TS PWA domain slice
bun run spec:verify                          # shared fixtures across runtimes
# native: ./gradlew :domain:test  /  swift test --package-path native/ios
```

Capture the red run for the affected runtime:

```bash
cargo test -p pekwaab-domain <filter> 2>&1 | tee ../../docs/requirements/<work-id>/RED.log
# or
bun test <path-to-test> 2>&1 | tee ../../docs/requirements/<work-id>/RED.log
```

The red run must show:

- the test names;
- the expected assertion;
- the actual failure;
- the reason it fails is "not implemented", not a compile error in the test harness.

A compile error can be an acceptable first red step only if it is the missing production symbol and the
test itself is syntactically valid. Prefer a compiling test with a clear failing assertion.

## RED packet

After the red run, write `docs/work/<work-id>/RED_PACKET.md`:

```markdown
# RED packet <work-id>
- Branch: feat/<work-id>-<slug>
- Worktree: .worktrees/<work-id>
- Tests added: <paths and names>
- Failing because: <missing use case / missing port / wrong behavior>
- Expected after implementation: <observable result>
- Fakes used: <ports>
- Artifacts: docs/requirements/<work-id>/RED.log
- Production code changed: none
```

Then stop and ask the owner:

```text
Approval packet <work-id>-red
Changed files: <test/doc paths>
Summary: failing tests for <behavior>; no production code.
Checks: <test command> -> <N failing, expected>
Please run: git add <paths>
Then reply with exactly: approved
```

Programming may not start until the project manager sees that approval.

## Traceability

Every requirement has a chain:

```text
REQ-<n> -> SC-<n> -> TEST-<n> -> USE-<n> -> PORT-<n> -> ADAPTER-<n>
```

`TRACEABILITY.md` table:

| Req | Scenario | Test | Use case | Port | Adapter | Status |
|---|---|---|---|---|---|---|
| REQ-1 | S01 | `search_origin_by_name` | `SearchPlaces` | `PlaceSearchPort` | `NominatimPlaces` | red |

A row with a missing link is not ready for programming.

## Definition of done

- Personas and scenarios exist for the slice.
- Tests exist at the lowest viable layer.
- The red run is pasted in `RED.log` and explained in `RED_PACKET.md`.
- No production code was written.
- Every test uses fakes for I/O and deterministic time/IDs.
- Traceability rows are complete.
- The owner approved the red packet with `git add` + `approved`.
- The work board is `tests-red`.

## Anti-patterns

- Writing code "to see if the test is right".
- Testing the framework instead of the behavior.
- One test per screen instead of per behavior.
- Asserting a database row instead of the use-case result.
- Using real time, real GPS or real network in L0-L3.
- Adding a persona after the tests to justify them.
- Starting programming before the red packet is approved.
- Changing an approved scenario without the architect.
