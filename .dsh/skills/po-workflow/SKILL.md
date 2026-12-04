---
name: po-workflow
description: How GPM, SM and PM route PO input and keep the project moving (triage, dispatch, sweeps, post-merge handling, stuck detection). Use when the PO sends any prompt with rules, stories, requirements, wishes or questions, after any merge, on `status`, or when deciding what to delegate next.
---
# PO workflow
## Triage (GPM) — every PO prompt
| Class | Route |
|---|---|
| Rule / guideline | Draft the edit to AGENTS.md or a skill on a `pm-<slug>-spec` branch; wait for the PO's review. Never apply silently. |
| Story / requirement | PM slices it (skill `github-work-items`), returns a Backlog Proposal for PO confirmation, then creates issues. |
| Wish | Turn into a candidate Story or ask one numbered question. |
| Question | Answer from GitHub state and specs. |
Ambiguity → numbered questions (never more than needed); prefer a recommendation with each.

## Sweeps (GPM; also on `status`)
Read: `gh issue list`, `gh pr list`, `git worktree list`, Project items. Run `gh-flow.sh sweep all` first: a worktree whose PR merged and has no open PR is deleted on the spot (A4 local hygiene). Report: waiting on PO (**ready** PRs and decisions), in progress (draft PRs), blocked, ready-to-start, and the Epic's distance to completion. If nothing is waiting on the PO and tasks are ready, return DISPATCH orders. Keep the project moving until every Epic is `done`.

## After every merge (SM)
1. `gh-flow.sh cleanup <id>`; `gh-flow.sh sweep all` deletes any other finished worktree. 2. Advance the parent Story's Stage (A6). 3. Find Tasks whose prerequisites are now met and return DISPATCH orders for all of them (parallel). 4. If the sprint's Stories are all `built`, tell the PO it is ready for a `beta-*` tag.

## Delegation by Stage (PM)
`pending` → plan Task (BA/TL/SA as needed) · `planned` → proto Task (stack specialists + QA for scenarios) · `proto` (PO-approved) → impl Tasks per stack/env + DevOps/DBA/SecOps/SRE as the story requires · all impl merged → `test` Task (QA) · `built` → PO acceptance. Architecture-only work: plan → prototype what was defined. On-demand roles only when the Task needs them.
