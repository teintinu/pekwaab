#!/usr/bin/env bash
# Usage: spec-lint.sh <worktree>. Specs describe the current state only; no change history.
set -euo pipefail
D="${1:-.}/docs/specs"; [ -d "$D" ] || exit 0
if grep -rniE '(previously|formerly|used to |no longer|changed from|changed to|was changed|updated to|now supports|now uses|now allows|changelog|history of|deprecated in|replaces the old|new in v)' "$D"; then
  echo "SPEC LINT: specs must describe the current state only. Put change explanations in the PR description." >&2; exit 1
fi
