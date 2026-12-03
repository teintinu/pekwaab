# Work board

Only owner-approved work moves past `design-approved`. The project manager owns this file.

Statuses: `proposed` -> `design-approved` -> `prototype` -> `prototype-approved` -> `implementation`
-> `tests-green` -> `qa-passed` -> `deployed`; side states: `blocked`, `rejected`, `failed`,
`rolled-back`. Domain tests (`tests-red`) may run in parallel with the prototype; both need owner
approval before implementation.

## Active

| ID | Title | Status | Owner approval | Branch | Worktree | Depends on | Next role |
|---|---|---|---|---|---|---|---|
| ENV-001 | Agent skills, workflow docs, architecture baseline | docs-ready | — | docs/ENV-001-agent-skills | — | — | owner review |
| RESET-001 | Big-bang reset plan and deletion packet | proposed | — | docs/RESET-001-reset-plan | — | tag + ENV-001 | owner |
| DOC-001 | Product vision, scope, glossary | docs-ready | — | docs/ENV-001-agent-skills | — | D1-D9 | architect |
| DOC-002 | Architecture: system, backend, frontend, data, cross-platform | docs-ready | — | docs/ENV-001-agent-skills | — | D1-D9 | architect |
| DOC-003 | UX flows, ASCII wireframes, design tokens | docs-ready | — | docs/ENV-001-agent-skills | — | D2, D7 | architect |
| DOC-004 | Infrastructure plan (PostGIS from Marco 1) | docs-ready | — | docs/ENV-001-agent-skills | — | D4, D8 | architect |
| DOC-005 | Legacy capability inventory | docs-ready | — | docs/ENV-001-agent-skills | — | D1 | architect |
| DOC-006 | Waze specialist interview, Marco 1 | docs-ready | — | docs/ENV-001-agent-skills | — | D2, D7-D9 | architect |
| F001 | Marco 1: map, marker, recenter, day/night, POI layers, settings | proposed | — | feat/F001-marco1 | .worktrees/F001 | DOC-001..006 + reset | architect |

## Approved

| ID | Title | Approved at | Commit | Next role |
|---|---|---|---|---|
| — | — | — | — | — |

## Blocked

| ID | Reason | Waiting on |
|---|---|---|
| RESET-001 | `pre-reset-0.0.1` tag and archive branch are not on `origin` | owner |

## Decisions

D1 big-bang; D2 Marco 1 + POIs/settings; D3 native packages + Bun workspace + business-named UI
actions; D4 Rust backend, no Bun API, no WASM; D5 spec + fixtures; D6 coherent approval packet;
D7 MapLibre GL + vector tiles; D8 self-hosted PostGIS from Marco 1; D9 requirements prototype +
Playwright UI tests before programming, then programmers implement PWA + Android + iOS + backend;
D10 explicit vehicle Save; D11 POI layers in map + Settings with one state; D12 Auto/Day/Night theme.

## Round log

### Round 1 — 2026-12-03
- Created `.agents/skills/` with 9 custom role skills and 18 curated reference skills.
- Added `docs/AGENT_WORKFLOW.md`, `docs/skills/INDEX.md`, `docs/skills/SOURCES.md`.
- Rewrote `AGENTS.md` for the big-bang architecture (Rust backend, Bun PWA, native packages, shared
  spec/fixtures).
- Recorded D1-D9 in `docs/design/DECISIONS.md`.
- Rebuilt `docs/design/RESET_PLAN.md` for the big-bang deletion.
- Produced product, architecture, UX, infra, legacy and Waze interview docs.
- Updated the skills for the prototype gate and the PostGIS POI source.
- Waiting on the owner: review the docs, run the `pre-reset-0.0.1` tag + archive branch, then approve
  the deletion packet.
- No code deleted, no commit, no push.
