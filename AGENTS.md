# Pekwaab — agent and contributor guide

Pekwaab is a driving companion: energy-aware trip tracking, charging and fuel planning, community road
hazards and vehicle telemetry. Version **0.0.1** (becomes 1.0 after the owner validates it).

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
