# Round 1 — environment and architecture baseline

Date: 2026-12-03
Architect: `pekwaab-architect` (projetista)
Status: **waiting for the owner's approval packet and the `pre-reset-0.0.1` tag**

## Read

- `AGENTS.md`, `docs/REQUIREMENTS.md`, `docs/architecture.md`, `docs/STATUS.md`, `docs/TODO.md`
- `docs/claude/PROMPT_APP_GPS_ESTILO_WAZE.md` (state machine, milestones, HOME/NAVIGATING)
- current `crates/`, `web/`, `android/`, `ios/`, `deploy/` (read-only inventory)
- `~/dsv/organicmaps` entry points (CLAUDE.md, docs, libs) for the legacy inventory

## Decisions taken

| ID | Decision |
|---|---|
| D1 | Big-bang reset after the `pre-reset-0.0.1` tag and archive branch. |
| D2 | Marco 1 first: map, marker, recenter, day/night, POI layers, Settings for vehicles/units/POI visibility. |
| D3 | Native domain packages per platform; Bun workspace for the PWA; business-named UI actions; fake-adapter domain tests. |
| D4 | Rust backend services; no Bun API; no WASM backend; rebuild all services and UIs. |
| D5 | Shared `spec/` behavior contract + fixtures; each platform implements its own native domain. |
| D6 | One coherent approval packet per change set. |
| D7 | MapLibre GL + vector tiles. |
| D8 | Self-hosted PostGIS POIs from Marco 1. |
| D9 | Requirements builds a throwaway PWA prototype + Playwright tests before programming; programmers then implement PWA + Android + iOS + backend. |
| D10 | Explicit Save with validation for the vehicle form. |
| D11 | POI layer visibility in the map sheet and Settings, one shared state. |
| D12 | Auto / Day / Night theme selector. |

## Documents written

- Product: `docs/product/VISION.md`, `SCOPE.md`, `GLOSSARY.md`.
- Architecture: `SYSTEM.md`, `BACKEND.md`, `FRONTEND.md`, `DATA.md`, `CROSS_PLATFORM.md`.
- UX: `FLOWS.md`, `WIREFRAMES.md` (27 ASCII blocks), `DESIGN_TOKENS.md`.
- Infrastructure: `docs/infra/PLAN.md` (PostGIS in Marco 1, phased plan).
- Legacy: `docs/legacy/INVENTORY.md` (capabilities to preserve, reference-only, drop).
- Waze interview: `docs/design/interviews/2026-12-03-waze-marco1.md`.
- Reset: `docs/design/RESET_PLAN.md` (big-bang deletion packet).
- Contract: `spec/README.md`, `spec/behavior/README.md`, `spec/behavior/marco1.md`,
  `spec/fixtures/README.md`.
- Skills: `.agents/skills/` (9 custom roles + 18 curated references), `docs/skills/INDEX.md`,
  `docs/skills/SOURCES.md`, `docs/AGENT_WORKFLOW.md`.

## Next decision cards (defaults, not blocking)

### O4 — Orientation scope for Marco 1
Recommendation A: **portrait only**, documented as a temporary parity note. Default: A.

### O5 — Settings IA for POI visibility
Recommendation A: **own "Map & POI" tab**. Default: A.

### O6 — Permission-denied presentation
Recommendation A: **bottom card + top banner, no modal**. Default: A.

These are recorded in the Waze interview as O4-O6 and can be answered with the approval.

## Next smallest step

1. Owner reviews this packet and the docs.
2. Owner runs `git add` for the packet below and replies exactly `approved`.
3. Agent commits/pushes `docs/ENV-001-agent-skills`.
4. Owner runs the tag + archive branch commands in `docs/design/RESET_PLAN.md`.
5. Owner approves the deletion packet `RESET-DELETE-001`.
6. Then F001 (Marco 1) starts with the requirements prototype + Playwright tests.

## Approval packet ENV-001

Changed files (all new unless noted):

- `.agents/` — 27 skills, licenses, sources.
- `docs/AGENT_WORKFLOW.md`
- `docs/skills/` — index and sources.
- `docs/design/` — decisions, reset plan, Waze interview, this round.
- `docs/work/BOARD.md`
- `docs/product/` — vision, scope, glossary.
- `docs/architecture/` — system, backend, frontend, data, cross-platform.
- `docs/ux/` — flows, wireframes, design tokens.
- `docs/infra/PLAN.md`
- `docs/legacy/INVENTORY.md`
- `docs/approvals/README.md`
- `spec/` — contract and Marco 1 rules.
- `AGENTS.md` (modified: big-bang architecture, approval gate).
- `.gitignore` (modified: `.worktrees/`, `artifacts/`).

Checks:

- `git diff --check` clean.
- Skill names/frontmatter validated (27/27).
- No production code changed or deleted; no secrets; docs-only.
- No commit, no push, no deletion.

Please run:

```bash
git add .agents docs spec AGENTS.md .gitignore
```

Then reply with exactly: `approved`
