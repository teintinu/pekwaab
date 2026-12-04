---
name: releases
description: Environments and promotion rules: alpha on main, beta by sprint milestone tag, production by v* tag, feature flags, pipeline expectations. Use when planning deployment, writing CI/CD, flags, or preparing a beta/production release for the PO.
---
# Releases
- **alpha:** every merge to `main` deploys automatically (pipeline in `.github/workflows/`, defined per project by DevOps via DECISION → PR).
- **beta:** trigger = tag `beta-<sprint-date>` created by the PO after all Stories of the milestone are `built`. Agents prepare the release notes draft (from merged PRs of the milestone) in the REPORT; they never tag.
- **production:** tag `v<semver>` created by the PO on a validated beta commit.
- Flags: unfinished or unaccepted behavior is behind a flag (port + fake + real adapter), default off in beta/prod until the PO enables it. Prototypes with fakes may reach alpha behind flags but never beta/prod.
- Unfinished Stories at sprint end are **split**, not moved (AGENTS.md A5).
