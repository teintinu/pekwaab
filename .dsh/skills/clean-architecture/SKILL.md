---
name: clean-architecture
description: Binding Clean Architecture policy (Robert C. Martin) for all code, reviews and refactors. Use when writing, modifying or reviewing code, defining use cases, ports, adapters, layers, boundaries, tests or project structure, and when adopting an existing codebase.
---
# Clean Architecture
The full policy is vendored, verbatim, in `references/clean-architecture.md` (source: https://github.com/ciembor/agent-rules-books/blob/main/clean-architecture/clean-architecture.md). **Read it in full before design or review work.** `MUST` is binding, `SHOULD` is a strong default, `MUST NOT` is forbidden.

Vendoring (bootstrap only): `curl -fsSL https://github.com/ciembor/agent-rules-books/raw/refs/heads/main/clean-architecture/clean-architecture.md -o .dsh/skills/clean-architecture/references/clean-architecture.md`. If it fails, ask the PO for the file. Commit it through the PR like anything else, so the policy is pinned and changes only by PO-approved PR.

## Project addenda (these refine, never weaken, the policy)
- **Fakes stay.** Every port has a fake adapter. Domain, use-case and adapter-level tests always run on fakes. Contract tests run against fake **and** real adapters. Prototypes use fakes only; implementation adds real adapters.
- **Feature/use-case-first** structure: `<capability>/<use-case>/{domain,application,adapters,infrastructure}`.
- **Enforce boundaries**: TL adds a dependency-rule check (lint/test/build rule) per stack in the first `-impl` Task.
- **Clean Code is per stack**: the stack specialist writes idiomatic, clear code; no cross-language style skill.
- **Review checklist** (QA/TL, verbatim from the policy): business rules independent of frameworks; use cases independent of delivery/persistence; dependencies point inward; thin controllers; gateways are only persistence adapters; entities guard invariants; ports owned by inner layers; composition at the edge; core tests run without framework/DB; structure reflects use cases; no utility dumping grounds; no god services; details replaceable. Any "no" → revise before the REPORT.
- Compromises are placed at the outermost layer, documented in code comments and the PR, and never normalized.
