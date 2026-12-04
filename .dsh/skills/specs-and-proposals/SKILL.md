---
name: specs-and-proposals
description: Rules for docs/specs (current-state, consolidated, no history), docs/proposals (transient), and ADRs. Use when writing or editing any documentation, specs, proposals or architecture decision records.
---
# Specs, proposals, ADRs
- `docs/specs/<capability>.md`: behavior, interfaces, rules, limits **as the app is now**. Edit in place; delete obsolete text. Forbidden: "previously", "changed from", "now supports", changelogs, version history. `spec-lint.sh` blocks these.
- `docs/proposals/<slug>.md`: forward-looking design for a Story/Epic; created in `-plan`; **deleted in the PR that implements it**, and that same PR updates the spec.
- `docs/adr/NNNN-<title>.md`: only for PO-approved architecture decisions (context, decision, consequences).
- Explanations of what changed and why go in the PR description and issue comments.
