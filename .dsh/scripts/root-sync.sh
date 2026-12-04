#!/usr/bin/env bash
# Usage: root-sync.sh <project> [root]. Refreshes root AGENTS.md, links .dsh/* into the clone,
# and regenerates the VS Code workspace (worktrees only).
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$HERE/root.sh"
P="${1:?project}"; ROOT="${2:-}"
if [ -z "$ROOT" ]; then ROOT="$(workspace_root)" || { echo "root-sync: run from inside the workspace or pass <root>" >&2; exit 1; }; fi
cd "$ROOT"
mkdir -p worktrees .dsh
for d in agents skills scripts templates; do
  if [ -d "$P/.dsh/$d" ]; then                      # link only once the clone has them
    [ -L ".dsh/$d" ] || rm -rf ".dsh/$d"
    ln -sfn "../$P/.dsh/$d" ".dsh/$d"
  fi
done
if [ -f "$P/AGENTS.md" ]; then cp "$P/AGENTS.md" AGENTS.md; fi
python3 - "$P" <<'PY'
import json, os, sys
p = sys.argv[1]
folders = [{"path": "worktrees/" + d} for d in sorted(os.listdir("worktrees")) if os.path.isdir("worktrees/" + d)]
json.dump({"folders": folders, "settings": {}}, open(p + ".code-workspace", "w"), indent=2)
PY
