# Agent workflow and approval gate

This document is the human-readable contract for every agent working in this repository. The
operational skill copies live in `.agents/skills/`; load `pekwaab-context` first.

## Roles

| Role | Skill | Owns | Never does |
|---|---|---|---|
| Architect (projetista) | `pekwaab-architect` | architecture, infra plan, UX/UI, ADRs, wireframes, reset plan | production code, commits |
| Project manager | `pekwaab-project-manager` | approved queue, routing, worktrees, board | design, tests, code, deploy |
| Requirements | `pekwaab-requirements` | personas, scenarios, domain tests, RED.log, throwaway PWA prototype, Playwright UI tests | production code (the prototype is throwaway) |
| Programmer | `pekwaab-programmer` | PWA + Android + iOS implementations and backend services until tests pass | changing the spec, weakening tests |
| QA | `pekwaab-qa` | test runs, videos, logs, reports, sign-off | editing code/tests to pass |
| DevOps | `pekwaab-devops` | environments, CI, deploy, rollback | business logic, deploy without sign-off |
| Waze specialist | `pekwaab-waze-domain` | navigation behavior answers | inventing private Waze data |
| Legacy analyst | `pekwaab-legacy-analyst` | Organic Maps / old Pekwaab inventory | deleting or porting without license review |

## The approval gate

1. An agent writes a coherent change set and lists every path in an **approval packet**.
2. The **owner** reviews and stages the paths manually: `git add <paths>`.
3. The **owner** writes the exact word **`approved`**.
4. Only then the agent verifies the index, runs the gates, commits and pushes the **feature branch**.
5. Any further edit voids the approval.

Not approval: `ok`, `lgtm`, a thumbs-up, silence, "go ahead", or an approval of another packet.

Agents never run `git add`. `main` is never committed or pushed directly.

## Branch and worktree

```bash
git worktree add .worktrees/<id> -b feat/<id>-<slug> main
```

One work item per worktree. Requirements, programming and QA reuse it. Remove it only after merge and
owner approval.

## Flow

```text
owner prompt
  -> architect: docs + decision cards + approval packet
  -> owner: git add + approved
  -> project manager: create worktree, hand off
  -> requirements: personas + scenarios + domain tests + RED.log
                 + throwaway PWA prototype + Playwright UI tests + PROTOTYPE.md
  -> owner: git add + approved
  -> programmer: implement PWA + Android + iOS + backend services until green
  -> owner: git add + approved
  -> QA: tests + video + log + report
  -> QA sign-off
  -> owner: deploy approval
  -> DevOps: deploy + evidence + rollback
```

A change after requirements starts goes back to the architect, then the owner approves the updated
design, then requirements redoes the affected slice. It never leaks straight into code.

## Artifact paths

```text
.agents/skills/                 operational skills (custom + curated)
docs/skills/                    index and sources
docs/design/                    decision cards, interviews, reset plan
docs/product/                   vision, scope, glossary
docs/architecture/              system, backend, frontend, data, cross-platform
docs/ux/                        flows, wireframes, design tokens
docs/infra/                     plan and evidence
docs/requirements/<id>/         spec, personas, scenarios, test plan, PROTOTYPE.md, RED.log
docs/approvals/<id>.md          append-only owner approvals
docs/work/BOARD.md              approved queue and status
docs/qa/<run-id>/               reports, triage, sign-off
docs/legacy/                    Organic Maps / old Pekwaab inventory
spec/                           shared behavior contract, fixtures, scenarios
prototypes/<id>/                throwaway PWA prototype (requirements phase)
tests/prototype/<id>.spec.ts    Playwright UI tests against the prototype
backend/                        Rust workspace (domain, adapters, services, app)
packages/                       Bun workspace (TS domain, adapters, ui-domain, ui-web)
apps/web/                       PWA shell
native/android/                 Kotlin domain + app
native/ios/                     Swift domain + app
.worktrees/<id>/                local worktrees (git-ignored)
artifacts/<scenario>/           acceptance videos/logs/reports (git-ignored)
```

## Quality gates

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

Only **S1** acceptance is enabled. No push/deploy without S1 and the owner's explicit approval.

## Decisions

The architect asks at most three decision cards per message, each with options, a recommendation and a
default. Answers are recorded in `docs/design/DECISIONS.md`.
