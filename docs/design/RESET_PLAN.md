# Reset plan

Status: **final for owner approval** (D1-D12 answered 2026-12-03). No deletion happens until the owner
runs the deletion packet and writes `approved`.

## Decision

**Big-bang.** Delete the old implementation after the `pre-reset-0.0.1` tag and archive branch exist on
`origin`. Rebuild from zero with:

- a Rust backend (`backend/`),
- a Bun workspace for the PWA (`packages/`, `apps/web/`),
- native Kotlin and Swift packages (`native/android/`, `native/ios/`),
- a shared behavior contract (`spec/`) that every runtime runs.

The old code is **reference only**. Do not extend it while the new tree is being built.

## What survives

| Path | Why |
|---|---|
| `docs/` | product knowledge: requirements, Waze spec, ADRs, acceptance scenarios |
| `assets/` | icons and static data |
| `brand/` | brand assets |
| `.agents/` | the new role skills |
| `LICENSE` | project license |
| `.gitignore` | updated for worktrees/artifacts |
| `AGENTS.md` | rewritten for the new architecture |

Everything else is a deletion candidate.

## Deletion inventory

### Code and build

| Path | Size evidence | Decision |
|---|---:|---|
| `crates/` | 17,538 Rust lines | delete after tag; reference only |
| `web/` | 14,694 TS/TSX lines; `App.tsx` 705, `api.ts` 706 | delete; rebuild PWA |
| `android/` | 15,876 Kotlin/Java lines | delete; rebuild native Android |
| `ios/` | 11,934 Swift lines | delete; rebuild native iOS |
| `deploy/` | 3,435 YAML/shell lines | delete; rebuild from `docs/infra/PLAN.md` |
| `scripts/` | audit | delete; rebuild only the acceptance runner |
| `site/` | marketing/landing | delete or archive; rebuild later |
| `dist/` | build output | delete |
| `target/` | build cache | delete locally; git-ignored |
| `.github/` | old CI | delete; rewrite for Rust + Bun + native + spec |

### Root build files

Delete and recreate: `Cargo.toml`, `Cargo.lock`, `Dockerfile`, `compose.yaml`, `Makefile`.

Keep `LICENSE`. Rewrite `README.md` for the new architecture.

### Local caches (not source)

`.buildx-config/`, `.cargo-home/`, `.docker-config/`, `.gh-cache/`, `.local/`, `.tools/`, `.DS_Store`.
Remove locally; verify they are git-ignored.

## What must exist before deletion

1. `docs/design/DECISIONS.md` with D1-D12 answered.
2. This reset plan.
3. `docs/product/VISION.md`, `SCOPE.md`, `GLOSSARY.md`.
4. `docs/architecture/SYSTEM.md`, `BACKEND.md`, `FRONTEND.md`, `DATA.md`, `CROSS_PLATFORM.md`.
5. `docs/ux/FLOWS.md`, `WIREFRAMES.md`, `DESIGN_TOKENS.md` for Marco 1.
6. `docs/infra/PLAN.md`.
7. `docs/legacy/INVENTORY.md` (capabilities to preserve from the old code and Organic Maps).
8. The `pre-reset-0.0.1` tag and archive branch on `origin`.

The documents can be written before the deletion; the deletion can happen before the scheduler code,
but not before the tag.

## Safety step (owner)

Run these once, before any deletion. The owner does this, not an agent:

```bash
git tag pre-reset-0.0.1
git push origin pre-reset-0.0.1
git branch archive/pre-reset-0.0.1
git push origin archive/pre-reset-0.0.1
```

Verify on the remote:

```bash
git ls-remote --tags origin pre-reset-0.0.1
git ls-remote --heads origin archive/pre-reset-0.0.1
```

No deletion packet is valid until both commands return a ref.

## Deletion packet (owner stages)

Recommended: the owner runs the deletion and stages it, then writes `approved`. This keeps the
destructive action and the staging in the owner's hands.

```bash
# from the repository root, on a docs/ or chore/ branch
git rm -r crates web android ios deploy scripts site .github
git rm -f Cargo.toml Cargo.lock Dockerfile compose.yaml Makefile README.md
git rm -rf dist
git add -A
git status --short
```

Notes:

- `target/`, `.tools/`, `.cargo-home/`, `.buildx-config/`, `.local/`, `.gh-cache/` are local caches;
  remove them with `rm -rf` if desired, but do not commit them.
- Keep `LICENSE`, `docs/`, `assets/`, `brand/`, `.agents/`, `.gitignore`, `AGENTS.md`.
- If the owner wants `site/` or `README.md` kept, remove them from the command and say so; the packet
  changes.

The agent commits only after the owner writes `approved`. Commit message:

```text
[reset] Remove the pre-reset implementation

The owner chose a big-bang reset (D1). The old backend, web, native
clients, deploy manifests and scripts are archived at
pre-reset-0.0.1 and removed from main.
```

## Build order after deletion

1. Create the root `package.json` + `bunfig.toml` (Bun workspace) and the Rust workspace under
   `backend/`.
2. Create `spec/` with the behavior contract and the first fixtures for Marco 1.
3. Create `packages/domain` (TS), `packages/adapters-fake`, `packages/ui-domain`, `packages/ui-web`,
   `apps/web`.
4. Create `native/android/domain` and `native/ios/Domain` with the same fixture runner (after the web
   domain passes).
5. Create `backend/crates/domain`, `adapters`, `services`, `app` for the server rules.
6. Build Marco 1: fullscreen map, vehicle marker, recenter, day/night, POI layers, Settings for
   vehicles/units/POI visibility. Fakes first; real map/storage after the tests.
7. Add S1 acceptance only after the walking skeleton and the first real adapters exist.

## Rollback

- `git checkout pre-reset-0.0.1` restores the old tree.
- `archive/pre-reset-0.0.1` is the remote backup branch.
- If the new tree fails before the first commit, `git reset --hard pre-reset-0.0.1` on the branch.

## Approval packet for the deletion

```text
Approval packet RESET-DELETE-001
Changed files:
- deletes crates/, web/, android/, ios/, deploy/, scripts/, site/, .github/
- deletes root Cargo.toml, Cargo.lock, Dockerfile, compose.yaml, Makefile, README.md
- keeps docs/, assets/, brand/, .agents/, LICENSE, .gitignore, AGENTS.md
Summary: big-bang reset after the pre-reset-0.0.1 tag and archive branch.
Checks: tag/ref verification output pasted; `git status --short` pasted.
Please run the deletion commands above, then `git add -A`.
Then reply with exactly: approved
```
