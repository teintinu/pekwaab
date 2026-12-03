# Third-party skill licenses

The reference skills under `.agents/skills/` are third-party instructions. Their upstream sources,
commits and licenses are pinned in `docs/skills/SOURCES.md`. This file carries the notices required by
the MIT sources.

## MIT sources

- `wondelai/skills` — Copyright (c) 2025 Wondel.ai sp. z o.o.
  (skills: `clean-architecture`, `refactoring-ui`, `ux-heuristics`, `system-design`,
  `technical-documentation`, `working-with-legacy-code`)
- `addyosmani/agent-skills` — Copyright (c) 2025 Addy Osmani
  (skills: `spec-driven-development`, `test-driven-development`, `documentation-and-adrs`,
  `incremental-implementation`, `git-workflow-and-versioning`, `ci-cd-and-automation`,
  `observability-and-instrumentation`)
- `obra/superpowers` — Copyright (c) 2025 Jesse Vincent
  (skills: `using-git-worktrees`, `verification-before-completion`)
- `apollographql/skills` — Copyright (c) 2024 Apollo Graph, Inc.
  (skill: `rust-best-practices`)
- `currents-dev/playwright-best-practices-skill` — Copyright Currents Software Inc.
  (skill: `playwright-best-practices`)

```text
MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Apache-2.0 source

- `anthropics/skills` — `frontend-design` skill.
  The full Apache License 2.0 text is copied at
  `.agents/skills/frontend-design/LICENSE.txt`.

## Notes

- These skills are reference instructions, not executable dependencies. They do not change the
  license of Pekwaab source code.
- Do not copy code from a skill into Pekwaab without checking the upstream license and attribution.
- The Waze-style specification under `docs/claude/` is product behavior material; it is not a
  third-party code dependency. No Waze assets, icons, sounds or data are included.
