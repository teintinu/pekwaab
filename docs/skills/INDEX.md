# Pekwaab skills index

Operational skills live in [`.agents/skills/`](../../.agents/skills/). DSH discovers them at the
project root (`.agents/skills/<name>/SKILL.md`). Load `pekwaab-context` before any role skill.

## Role skills (custom, Pekwaab-specific)

| Skill | Role | Load when |
|---|---|---|
| `pekwaab-context` | shared contract | always, first |
| `pekwaab-architect` | projetista: software + infra + UX/UI | every design round, docs, wireframes, ADRs, reset plan |
| `pekwaab-project-manager` | gerente de projeto | routing approved work, board, worktrees |
| `pekwaab-requirements` | gerência de requisitos | personas, scenarios, failing tests, RED.log |
| `pekwaab-programmer` | programação | implementing approved red tests |
| `pekwaab-qa` | QA | videos, logs, reports, sign-off |
| `pekwaab-devops` | DevOps | environments, CI, deploy, rollback |
| `pekwaab-waze-domain` | Waze specialist | navigation behavior interviews |
| `pekwaab-legacy-analyst` | Organic Maps / old Pekwaab analysis | capability inventory, license review |

## Curated reference skills

These are third-party instructions copied for reference. They do not override `AGENTS.md`, this
project's skills, or the owner's decisions.

| Skill | Primary roles | Use |
|---|---|---|
| `clean-architecture` | architect, programmer | dependency rule, boundaries, ports/adapters |
| `system-design` | architect, devops | capacity, scale, availability |
| `refactoring-ui` | architect (UX), frontend | hierarchy, spacing, tokens, dark mode |
| `ux-heuristics` | architect (UX), QA | usability audits, heuristics |
| `frontend-design` | architect (UX), frontend | visual direction, typography |
| `technical-documentation` | architect, requirements | docs quality, README, API reference |
| `documentation-and-adrs` | architect | ADRs, doc drift |
| `spec-driven-development` | architect, requirements | spec -> plan -> tasks -> implement |
| `test-driven-development` | requirements, programmer | red-green-refactor |
| `playwright-best-practices` | QA | E2E, video, flake control, devices |
| `rust-best-practices` | programmer | idiomatic Rust, ownership, errors |
| `working-with-legacy-code` | legacy analyst, programmer | seams, characterization tests |
| `incremental-implementation` | programmer, project manager | thin slices, feature flags |
| `git-workflow-and-versioning` | project manager, everyone | branches, commits, worktrees |
| `using-git-worktrees` | project manager | isolated worktrees |
| `verification-before-completion` | QA, everyone | evidence before "done" |
| `ci-cd-and-automation` | devops | pipelines, gates |
| `observability-and-instrumentation` | devops, programmer | logs, metrics, traces |

## How to invoke

- In a session: call the `skill` tool with the exact skill name.
- As a subagent: include "Load the skill `<name>` and follow it" in the prompt, plus the work item.
- The architect interviews specialists by loading `pekwaab-waze-domain`, `pekwaab-legacy-analyst`,
  `pekwaab-requirements`, `pekwaab-programmer`, `pekwaab-qa` and `pekwaab-devops` and recording answers
  in `docs/design/interviews/`.

## Adding or updating a reference skill

1. Clone the upstream repository at a pinned commit.
2. Copy only the skill directory (with its `references/` and license files).
3. Update `docs/skills/SOURCES.md` with source, commit, license and copied path.
4. Do not edit third-party skill bodies to fit Pekwaab; write a Pekwaab role skill that composes it.
5. The owner approves the packet with `git add` + `approved` before commit.
