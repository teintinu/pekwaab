# Pekwaab

Driving companion: energy-aware trip planning, turn-by-turn guidance that keeps
working offline, and community road hazards. The product plan is in
[`plan/SPECs.md`](plan/SPECs.md); it is the source of truth.

## Repository layout

```text
backend/          Rust workspace (domain, adapters, services, app)
packages/         Bun workspace for the PWA (domain, adapters, ui)
apps/web/         PWA shell
native/           Android and iOS (arrive with the native parity work)
spec/             shared behaviour contract: rules, fixtures, scenarios
plan/             product plan, decisions and acceptance evidence
```

## Gates

Every gate below runs in CI; run the same commands locally:

```bash
make ci     # fmt + lint + test + build
make fmt    # cargo fmt --all --check
make lint   # cargo clippy -D warnings + tsc --noEmit
make test   # cargo test + bun test
make build  # cargo build + bun build
make spec   # spec:lint + spec:verify (behaviour contract)
```

Rust needs a stable toolchain with `clippy` and `rustfmt`; the PWA needs Bun
1.3.4. The Android and iOS workspaces are not built yet: the gate reports the
runtime as absent instead of pretending it passed.
