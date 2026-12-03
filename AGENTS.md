# Pekwaab — agent and contributor guide

Pekwaab is a driving companion: energy-aware trip tracking, charging and fuel planning, community road
hazards and vehicle telemetry. Version **0.0.1** (becomes 1.0 after the owner validates it).

The project is in a **big-bang reset**: the old code is deleted after the `pre-reset-0.0.1` tag and the
new architecture is rebuilt from zero. Read `docs/design/DECISIONS.md` (D1-D6) and
`docs/design/RESET_PLAN.md` before changing anything.

## Agent roles, skills and the approval gate

The role skills live in `.agents/skills/` and are indexed in `docs/skills/INDEX.md`. Load
`pekwaab-context` first, then the role skill (`pekwaab-architect`, `pekwaab-project-manager`,
`pekwaab-requirements`, `pekwaab-programmer`, `pekwaab-qa`, `pekwaab-devops`,
`pekwaab-waze-domain`, `pekwaab-legacy-analyst`). The full workflow is in `docs/AGENT_WORKFLOW.md`.

**Hard gate:** an agent never runs `git add`, `git commit` or `git push` until the owner has staged the
declared paths manually and written the exact word **`approved`**. `ok`, `lgtm`, a thumbs-up or silence
are not approval. Work happens on `feat/`, `fix/`, `docs/` or `chore/` branches, never directly on
`main`; one feature per worktree under `.worktrees/`. Every approval is recorded in
`docs/approvals/<id>.md`.

## Architecture: one domain per runtime, one shared behavior contract

There is no single shared runtime domain. Each runtime has its own **domain package** with models,
use cases and ports. The same behavior is synchronized by a shared contract:

```text
spec/                              the behavior contract (target layout)
  behavior/                        requirement IDs and rules
  fixtures/                        JSON inputs + expected outputs
  scenarios/                       Gherkin scenarios
```

- `backend/` — Rust services; the server-side domain (pricing, stations, routing, hazards sync).
- `packages/` — Bun workspace for the PWA: TypeScript domain, adapters, UI-state domain, UI.
- `native/android/` — Kotlin domain + app, organized as a separate module/package.
- `native/ios/` — Swift domain + app, organized as a separate package.

**Business rules live only in a domain package.** Adapters translate; they never decide. A rule that
appears in more than one runtime must have a fixture in `spec/fixtures/`; every runtime runs the same
fixture suite in CI. Drift is a failing test.

The backend runs **Rust**, not WASM. The PWA has its own **TypeScript** domain; it does not call a WASM
domain. Do not duplicate a rule in a UI component, hook, adapter, service handler or SQL query.

### Adapter-first rule

For every capability, in every runtime:

1. Define the **port** with doc comments (inputs, outputs, units, errors, invariants).
2. Implement a **fake** and a **contract test** that every adapter must pass.
3. Implement the **use case** using only the port.
4. Implement the **real adapter** and run the same contract test.
5. Build the UI/transport shell that calls the use case.

No use case without a port and fake. No real adapter without a contract test. No UI without a UI-state
port and fake. Tests must run without a database, a screen, a network or a real user.

### UI adapters

The UI is modeled as adapters whose **properties are inputs or displayed values**, plus properties and
methods for the other adapters they communicate with. Methods are **UI actions** (a tap, a swipe, a
voice command). The domain never uses generic UI terms: `click` is an adapter concept, while
`SelectDestination`, `StartNavigation` and `SetVehicle` are domain concepts. The adapter translates a
tap into a business-named use case.

Every UI capability sits behind a port: window/viewport, focus/visibility, keyboard/safe area,
navigation/history/deep links, animation/reduced motion, timers/clock, random/IDs, storage/cache,
network, geolocation, permissions, map/camera/overlays, audio/speech, haptics/wake lock,
automation/simulation, telemetry/OBD2, Android Auto/CarPlay, logging.

Fakes must emit structured logs of their inputs/outputs so QA can compare emulated and real data.

### Comments

Every identifier, comment, document, commit message and review note is in **English**. In **adapters and
use cases only**, comments explain the boundary: contract, units, invariants, side effects, failure
modes, fake-vs-real behavior and non-obvious mappings. Do not narrate obvious code. Do not put business
rules in adapter comments; move the rule to a use case. User-facing strings live only in localization
catalogs.

## Trip forecast and prices

A trip forecast always returns distance, estimated duration, energy per source and approximate cost.
Energy is kWh for electricity and liters (or kg for CNG) for each fuel; never mix units. If a station
price is missing, the backend falls back to the regional average for that source/currency; if that is
also missing, cost is unknown rather than zero. Vehicle consumption is stored per energy source.
Until 1.0.0, schema changes are applied directly and the alpha databases are recreated; do not add
migrations.

## Money and reference currency

The driver chooses a reference currency and a manual rate in Settings. Every approximate trip cost is
displayed in that currency, even when station/region prices are stored in BRL. Missing conversion or
prices keep the cost unknown; never show a converted zero. Automatic rate refresh is a tracked TODO.

## Acceptance tests before deploy

Only **S1** is enabled now: one electric `car-mg4`, full battery, no stops, same country, Praia das Fontes →
Morro Branco. No deploy or push without running S1 first and producing
`artifacts/S1/car-mg4.webm`, `.log`, `.txt` and a clean GPS/speed comparison in `report.json`. S/M/L
scenarios are enabled one at a time; S2..S4, M1..M4 and L1..L2 are planned but must not run yet. Before
a new run, move the previous results to `artifacts/last-run/` (keep only one). Cars are `car-mg4` and
`car-kwid`; start a car container only when the active scenario needs it. A failing scenario blocks
push/deploy until fixed or explicitly waived by the user.

## No migrations before 1.0.0

Until the owner validates version 1.0.0, the alpha databases are disposable. Do **not** write schema
migrations, backfills or compatibility shims for SQLite/PostGIS changes: update the schema directly and
recreate/reset the alpha data when needed. Keep the code paths simple (`CREATE TABLE IF NOT EXISTS` is
enough). Migrations become a requirement only for the 1.0.0 release.

## Changing behavior

1. Change the shared behavior spec (`spec/behavior`) and the fixture/expected output.
2. Change the domain package(s) that implement the rule and their unit tests.
3. Stop and request the owner's approval of the domain + spec change (diff + red/green evidence).
4. Only after approval change the adapters, UI and services.

Implementation-only changes (a new adapter, a bug fix that restores documented behavior) do not need a
spec change, but must not add rules outside a domain.

## Language

Every identifier, comment, document, commit message and code review note is written in **English**.
User-facing copy lives only in the localization catalogs (`packages/**/i18n`, `site/locales`,
Android `values*`, iOS `Localizable.xcstrings`), never in source code. The only intentional exception is
the speech-recognition vocabulary, which contains localized phrases because the recognizer must match
what the driver says; those phrases are data, not identifiers.

`scripts/check-language.sh` enforces this in CI for code and documentation.

## UI parity across PWA, Android and iPhone

The three clients are one product, not three products. Every user-visible flow, field, label, validation
message, empty/error state and business rule must stay in sync across `packages/web`, `native/android`
and `native/ios`. Platform chrome may differ (Android Auto/CarPlay, runtime permissions, native
pickers), but the information architecture and behavior may not.

When changing a screen or flow:

1. Update the shared spec/fixture and every domain package first when the rule changes.
2. Update **all three clients in the same change**, or register an explicit TODO in `docs/TODO.md`
   naming the missing clients and why they are temporarily behind.
3. Keep copy in each platform's localization catalog; do not hardcode one language in a client.
4. Verify the same acceptance scenario on web and, when a device/build is available, Android and iOS.
5. If platform parity is impossible (for example Android Auto restrictions), document the exception in
   `docs/REQUIREMENTS.md` instead of silently diverging.

Examples that must match everywhere: multiple energy sources, multiple charging connectors per vehicle,
vehicle picker (icon + name, then walk/bike/add), origin/destination search, stops and ordering, route
options, simulator controls, hazard alerts and offline states.

## Repository layout (target)

```text
pekwaab/
├─ backend/                 Rust workspace
│  ├─ crates/domain/        server entities, use cases, ports
│  ├─ crates/adapters/      one crate per external system: osm, ocm, obd2, storage
│  ├─ crates/services/      HTTP services (axum) composed from use cases
│  └─ crates/app/           binary wiring adapters to services
├─ packages/                Bun workspace (PWA)
│  ├─ spec/                 behavior contract: rules, fixtures, scenarios
│  ├─ domain/               TypeScript client domain (models, use cases, ports)
│  ├─ adapters-fake/        deterministic fakes + contract tests
│  ├─ adapters-web/         browser adapters
│  ├─ ui-domain/            UI-state models/use cases + UI ports
│  └─ ui-web/               React components + web UI adapters
├─ apps/web/                PWA shell
├─ native/android/          Kotlin domain + app, Android Auto
├─ native/ios/              Swift domain + app, CarPlay
├─ docs/                    product, architecture, UX, infra, requirements
└─ assets/                  icons and static data
```

Dependencies point inward: adapters/services/app -> domain. A domain package imports no adapter,
framework, database, platform module or UI package.

The old layout (`crates/`, `web/`, `android/`, `ios/`) is removed by the reset; anything still present
under those paths is legacy and must not be extended.

## Offline is a first-class mode

The product must work without connectivity. The rules live in each runtime's domain and are not
optional:

- Every report captured offline gets an `Idempotency-Key` **at capture time**; replaying it must never
  create a duplicate nor add a confirmation.
- Pending reports upload oldest-first, successes leave the queue, failures increment `attempts`, and
  after `MAX_UPLOAD_ATTEMPTS` (5) they stop retrying automatically.
- Before a route, clients cache the map area returned by the coverage rule (route bbox padded by a
  3 km corridor) plus hazards/traffic for it, and show cached data with a timestamp.
- Offline screens must say they are showing cached data; never present stale data as live.
- The same offline rules must pass the same spec fixtures on PWA, Android and iOS.

## Quality gates (run before every commit)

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

The native clients run their own domain test suites and the shared fixtures. Domain tests must cover
every use case, including altitude/fuel edge cases.

## Build for newcomers

- Backend: stable Rust toolchain, `cargo run -p pekwaab-app`.
- PWA: Bun 1.3+, `bun install`, `bun run dev`.
- Android: Android Studio or `./gradlew :app:assembleDebug` with `ANDROID_HOME` set.
- iOS: Xcode 16+, open the Xcode project/workspace (or generate with XcodeGen).
- Nothing requires secrets. Providers that need keys read them from environment variables and are
  disabled when absent.

## Conventions

- Rust: `snake_case`, `thiserror` in the domain for typed errors, no `unwrap` in library code, doc
  comments on every public entity/use case (they are the spec).
- TypeScript: strict mode, no `any`, functional components, Tailwind for styling, Bun for scripts/tests.
- Kotlin/Swift: platform idioms, business rules stay in the native domain package, not in views.
- Icons: Lucide (web), Material Symbols (Android), SF Symbols (iOS). Do not add paid assets.
- Altitude is not optional: every energy estimate must account for elevation gain/loss.
