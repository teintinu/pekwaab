#!/usr/bin/env bash
# Fails (exit 2) if the workspace root has anything other than the allowed entries.
# Usage: root-validate.sh [root]
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$HERE/root.sh"
ROOT="${1:-}"
if [ -z "$ROOT" ]; then ROOT="$(workspace_root)" || { echo "ROOT VALIDATION FAILED: run from inside the workspace" >&2; exit 2; }; fi
cd "$ROOT"
shopt -s nullglob dotglob
entries=(*); ws=(*.code-workspace)
fail(){ echo "ROOT VALIDATION FAILED: $*" >&2; exit 2; }

if [ ! -d .dsh ]; then   # pre-bootstrap: this file + at most one git clone
  for e in "${entries[@]}"; do
    case "$e" in AGENTS.md|worktrees|tmp) ;; *) [ -d "$e/.git" ] || fail "unexpected '$e'";; esac
  done
  exit 0
fi

[ ${#ws[@]} -eq 1 ] || fail "need exactly one <project>.code-workspace"
P="${ws[0]%.code-workspace}"
for e in "${entries[@]}"; do
  case "$e" in AGENTS.md|.dsh|worktrees|tmp|"$P"|"$P.code-workspace") ;; *) fail "unexpected '$e'";; esac
done
for need in AGENTS.md .dsh worktrees "$P"; do [ -e "$need" ] || fail "missing '$need'"; done

# The binding rules must be the same file on both sides.
if [ -f "$P/AGENTS.md" ]; then
  cmp -s AGENTS.md "$P/AGENTS.md" || fail "root AGENTS.md differs from $P/AGENTS.md; run root-sync.sh"
fi

python3 - "$P" <<'PY' || exit 2
import json, os, sys
p = sys.argv[1]
folders = sorted(f["path"] for f in json.load(open(p + ".code-workspace")).get("folders", []))
actual = sorted("worktrees/" + d for d in os.listdir("worktrees") if os.path.isdir("worktrees/" + d))
if folders != actual:
    sys.stderr.write(f"ROOT VALIDATION FAILED: workspace folders {folders} != worktrees {actual}\n"); sys.exit(2)
PY
echo "root ok: $ROOT"
