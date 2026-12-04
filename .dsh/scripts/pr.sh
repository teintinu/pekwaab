#!/usr/bin/env bash
# Usage: pr.sh <task-id> "<summary>". Stages, commits, pushes the task branch and opens its DRAFT PR.
set -euo pipefail
B="${1:?task id}"; SUMMARY="${2:?summary}"
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$HERE/root.sh"
ROOT="$(workspace_root)" || { echo "pr: run from inside the workspace" >&2; exit 1; }
die(){ echo "pr: $*" >&2; exit 1; }

[ "$B" != main ] || die "main is never committed to directly"
WT="$ROOT/worktrees/$B"; [ -d "$WT" ] || die "no worktree $WT"
cd "$WT"
[ "$(git symbolic-ref --short -q HEAD)" = "$B" ] || die "worktree is not on branch $B"

"$ROOT/.dsh/scripts/root-validate.sh" "$ROOT" >/dev/null || die "root validation failed; fix the workspace first"
"$ROOT/.dsh/scripts/spec-lint.sh" "$WT"

N="$(gh issue list --state open --search "$B in:title" --json number,title \
     --jq "[.[]|select(.title|startswith(\"$B:\"))][0].number // empty")"
[ -n "$N" ] || die "no open Task issue titled '$B: …'"
MS="$(gh issue view "$N" --json milestone --jq '.milestone.title // empty')"

git add -A
if git diff --cached --quiet; then die "nothing to commit"; fi
git commit -q -m "$B: $SUMMARY (#$N)"
git push -q -u origin "$B"
extra=(); [ -n "$MS" ] && extra=(--milestone "$MS")
gh pr create --draft --base main --head "$B" --title "$B: $SUMMARY" --body "Closes #$N"$'\n\n'"Task id: \`$B\`" "${extra[@]+"${extra[@]}"}"
echo "Draft PR opened for $B. Run 'gh-flow.sh ready $B' when the task is done; the PO merges."
