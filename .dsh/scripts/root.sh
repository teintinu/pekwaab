#!/usr/bin/env bash
# workspace_root [dir]: print the workspace root (nearest ancestor with one *.code-workspace and a worktrees/ dir).
workspace_root(){
  local d="${1:-$PWD}" ws
  while [ "$d" != "/" ]; do
    shopt -s nullglob; ws=("$d"/*.code-workspace); shopt -u nullglob
    if [ ${#ws[@]} -eq 1 ] && [ -d "$d/worktrees" ]; then printf '%s\n' "$d"; return 0; fi
    d="$(dirname "$d")"
  done
  return 1
}
