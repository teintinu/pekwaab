# Pekwaab — agent and contributor guide

Pekwaab is a driving companion: energy-aware trip tracking, charging and fuel planning, community road
hazards and vehicle telemetry. Version **0.0.1** (becomes 1.0 after the owner validates it).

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
`artifacts/S1/car-mg4.webm`, `.log`, `.txt` and a clean GPS/speed comparison in `report.json`. S/M/L scenarios
are enabled one at a time; S2..S4, M1..M4 and L1..L2 are planned but must not run yet. Before a new run,
move the previous results to `artifacts/last-run/` (keep only one). Cars are `car-mg4` and `car-kwid`;
start a car container only when the active scenario needs it. A failing scenario blocks push/deploy
until fixed or explicitly waived by the user.

## No migrations before 1.0.0

Until the owner validates version 1.0.0, the alpha databases are disposable. Do **not** write schema
migrations, backfills or compatibility shims for SQLite/PostGIS changes: update the schema directly and
recreate/reset the alpha data when needed. Keep the code paths simple (`CREATE TABLE IF NOT EXISTS` is
enough). Migrations become a requirement only for the 1.0.0 release.

## The one rule: entities + use cases are the specification

Business rules live **only** in `crates/domain`:

```
crates/domain/src/entities/   # data the business reasons about
crates/domain/src/use_cases/  # the business operations, one struct per operation
crates/domain/src/ports/      # traits the outside world must implement
```

`crates/domain` has **no I/O, no async runtime, no database, no HTTP, no platform code**. It compiles
with `cargo test -p pekwaab-domain` alone and its doc comments are the specification.

**Changing behaviour requires changing the domain first.** Any PR/agent task that changes a rule must:

1. Change `entities` and/or `use_cases` (types, doc comments, tests).
2. Stop and request approval of that domain change (diff + tests).
3. Only after approval implement adapters/services/UI.

Implementation-only changes (a new adapter, a bug fix that restores documented behaviour) do not need a
domain change, but must not add rules outside the domain.

## Language

Every identifier, comment, document, commit message and code review note is written in **English**.
User-facing copy lives only in the localization catalogs (`web/src/i18n`, `site/locales`,
Android `values*`, iOS `Localizable.xcstrings`), never in source code. The only intentional exception
is the speech-recognition vocabulary, which contains localized phrases because the recognizer must
match what the driver says; those phrases are data, not identifiers.

`scripts/check-language.sh` enforces this in CI for code and documentation.

## UI parity across PWA, Android and iPhone

The three clients are one product, not three products. Every user-visible flow, field, label, validation
message, empty/error state and business rule must stay in sync across `web/`, `android/` and `ios/`.
Platform chrome may differ (Android Auto/CarPlay, runtime permissions, native pickers), but the
information architecture and behaviour may not.

When changing a screen or flow:

1. Update the shared domain/API first when the rule changes.
2. Update **all three clients in the same change**, or register an explicit TODO in `docs/TODO.md`
   naming the missing clients and why they are temporarily behind.
3. Keep copy in each platform's localization catalog; do not hardcode one language in a client.
4. Verify the same acceptance scenario on web and, when a device/build is available, Android and iOS.
5. If platform parity is impossible (for example Android Auto restrictions), document the exception in
   `docs/REQUIREMENTS.md` instead of silently diverging.

Examples that must match everywhere: multiple energy sources, multiple charging connectors per vehicle,
vehicle picker (icon + name, then walk/bike/add), origin/destination search, stops and ordering, route
options, simulator controls, hazard alerts and offline states.

## Repository layout

```
pekwaab/
├─ crates/
│  ├─ domain/            entities, use cases, ports (the spec)
│  ├─ adapters/          one crate per external system: osm, ocm, obd2, storage
│  ├─ services/          HTTP services (axum) composed from use cases
│  └─ app/               binary wiring adapters to services
├─ web/                  TypeScript + Tailwind client, browser GPS tracking
├─ android/              native Android app, Android Auto
├─ ios/                  native iPhone app, CarPlay
├─ docs/                 API contract and architecture notes
└─ assets/               icons and static data
```

Dependencies point **inwards only**: services/adapters → domain. The domain never depends on a crate in
this workspace except itself.

## Offline is a first-class mode

The product must work without connectivity. The rules live in the domain and are not optional:

- Every report captured offline gets an `Idempotency-Key` **at capture time**; replaying it must never
  create a duplicate nor add a confirmation (`Hazard::new_with_key`, `ReportHazard`, `SyncOfflineHazards`).
- Pending reports upload oldest-first, successes leave the queue, failures increment `attempts`, and
  after `MAX_UPLOAD_ATTEMPTS` (5) they stop retrying automatically.
- Before a route, clients must cache the map area returned by `PlanOfflineCoverage` (route bbox padded
  by a 3 km corridor) plus hazards/traffic for it, and show cached data with a timestamp.
- The browser uses the same rules through the WASM build of the domain (`crates/domain-wasm`); do not
  reimplement energy, sync or coverage rules in TypeScript.
- Offline screens must say they are showing cached data; never present stale data as live.

## Quality gates (run before every commit)

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
(cd web && pnpm lint && pnpm build)
```

Domain tests must cover every use case, including the altitude/fuel edge cases.

## Build for newcomers

- Rust: stable toolchain (`rustup default stable`), `cargo run -p pekwaab-app`.
- WASM: `cargo install wasm-bindgen-cli --version 0.2.130` (or `make wasm-install`), then `make wasm`;
  the package lands in `crates/domain-wasm/pkg` and is copied to `web/src/wasm`.
- Web: Node 22+, `corepack enable`, `cd web && pnpm install && pnpm dev`.
- Android: Android Studio or `./gradlew :app:assembleDebug` with `ANDROID_HOME` set.
- iOS: Xcode 16+, open `ios/Pekwaab.xcodeproj` (or generate with XcodeGen from `project.yml`).
- Nothing requires secrets. Providers that need keys read them from environment variables and are
  disabled when absent.

## Conventions

- Rust: `snake_case`, `thiserror` in the domain for typed errors, no `unwrap` in library code, doc
  comments on every public entity/use case (they are the spec).
- TypeScript: strict mode, no `any`, functional components, Tailwind for styling.
- Kotlin/Swift: platform idioms, business rules stay in the domain via the HTTP API (v0.0.1).
- Icons: Lucide (web), Material Symbols (Android), SF Symbols (iOS). Do not add paid assets.
- Altitude is not optional: every energy estimate must account for elevation gain/loss.
