# Approvals

Append-only records of the owner's approvals. One file per work item:
`docs/approvals/<work-id>.md`.

Rules:

- The owner must have written the exact word **`approved`** in the conversation.
- The owner must have staged the declared paths manually with `git add`.
- The agent verifies `git diff --cached --name-only` matches the packet before committing.
- If any file changes after approval, the approval is void.
- Never create this file before the owner approves.
- Never edit a past record; append a new one if the packet changes.

Template:

```markdown
# Approval <work-id>

- owner_message: "approved"
- approved_at: 2026-12-03T13:00:00-03:00
- branch: feat/<work-id>-<slug>
- staged_paths:
  - docs/...
  - packages/...
- checks:
  - command: `bun test` -> pass
  - command: `cargo test --workspace` -> pass
- commit: <sha or "not yet committed">
- notes: <optional>
```

If the owner approves a docs-only packet, checks can be `not applicable (docs only)`.

If the owner approves a deletion packet, the record must include the tag and archive branch refs and
the `git status --short` output before the commit.
