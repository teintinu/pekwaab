---
name: github-work-items
description: Mapping of Epics, Features, Stories and Tasks to GitHub Issues/sub-issues/Milestones/Projects, vertical slicing, the small-story checklist, the Backlog Proposal output format and the gh-flow.sh commands. Use whenever creating, slicing, scheduling or updating backlog items, sprints or project views.
---
# GitHub work items
Hierarchy, Stage lifecycle, milestone-by-date and the **no-migration rules** are defined in AGENTS.md A5–A7. All writes go through `.dsh/scripts/gh-flow.sh`.

## Slicing
- Slice Stories **vertically** (user value through UI → use case → adapter), never by layer.
- Apply the small-story checklist (A5). Split strategies: workflow step · rule variation · operation (create/read/update/delete) · happy path first, exceptions later.
- Each Story gets Tasks per phase: `plan`, `proto` (per stack as needed), `impl` (per stack/env), `test`. Label a Story `schema-change` if it adds a migration.
- Acceptance criteria are Gherkin scenarios in the Story body (max 5).

## Backlog Proposal (output format; PM returns this to the PO *before* creating issues)
```
EPIC    <objective>                                              Stage pending
├─ FEATURE <capability>
│  ├─ STORY <As a … I want … so that …>        sprint-<YYYY-MM-DD> (by target date)   [schema-change?]
│  │    AC: S1 <scenario one-liner> · S2 …
│  │    ├─ TASK <prefix>-<slug>-plan    (pm/ba/sa)
│  │    ├─ TASK <prefix>-<slug>-proto   (stack)
│  │    ├─ TASK <prefix>-<slug>-impl    (per stack)
│  │    └─ TASK qa-<slug>-test
```
followed by a table `Level | Type | Title | Parent | Milestone (date) | Stage | Labels | Branch id`, and the ready-to-run commands:
```
gh-flow.sh new Epic "<title>" --body-file .dsh/templates/epic.md
gh-flow.sh new Story "<title>" --parent <feature#> --due YYYY-MM-DD --body-file … [--label schema-change]
gh-flow.sh new Task "<id>: <desc>" --parent <story#>
```
Create them only after PO confirmation. Order: Epic → Features → Stories → Tasks.

## Sprint grouping advice
One Story ≈ one sprint ceiling; fill a sprint with independent Stories; sequence dependent ones into later sprints; at most one `schema-change` Story per sprint; give each sprint a visible goal in the milestone description.

## Views (created by `init`; manual fallback if the API refuses)
Backlog · Epics & Features · Blocked · Sprint Review · Roadmap · Board (all) · one board per sprint milestone. Needs a token with `project` scope.
