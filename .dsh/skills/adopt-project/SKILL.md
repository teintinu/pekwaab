---
name: adopt-project
description: Procedure to analyze an existing codebase and plan its alignment with Clean Architecture without changing code first. Use in Adopt mode, or when the PO asks to assess or refactor an existing project.
---
# Adopt an existing project
1. **Inventory (read-only):** stack, entry points, layers/modules, how to build/run/test, existing tests and their runtime, deploy pipeline, schema/migrations.
2. **Findings** using the policy's review checklist: dependency-rule violations, framework/DB leakage, business rules in controllers/gateways/jobs, god services, layer bypasses, utility dumping grounds, missing ports, untestable core.
3. **Current-state spec:** `docs/specs/` of what the application does *today* (PR `sa-current-state-spec`).
4. **Refactor backlog:** Epic "Align architecture with Clean Architecture", vertical Features/Stories ordered by risk and value; every Story starts with characterization tests, then boundary extraction in the smallest safe steps (policy "Refactoring Rules"); Backlog Proposal format; mark `schema-change` where relevant.
5. Architectural debt that cannot be fixed safely now is listed explicitly, not hidden.
6. Present to the PO. **No refactoring starts before the PO approves the backlog and its order.**
