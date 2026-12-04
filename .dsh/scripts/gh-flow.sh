#!/usr/bin/env bash
# gh-flow.sh — single entry point for work items, sprints, worktrees and cleanup.
#   init
#   new <Epic|Feature|Story|Task> "<title>" [--parent N] [--body-file F] [--due YYYY-MM-DD] [--label L]...
#   schedule <story#> [YYYY-MM-DD]      stage <issue#> <stage>      milestone [YYYY-MM-DD]
#   worktree <id>   ready <id>          cleanup <id>     sweep [<id>|all]
set -euo pipefail
die(){ echo "gh-flow: $*" >&2; exit 1; }
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$HERE/root.sh"
cmd="${1:-help}"; shift || true
case "$cmd" in
  help) sed -n '2,7p' "$0"; exit 0;;
  init|new|schedule|stage|milestone|worktree|ready|cleanup|sweep) ;;
  *) echo "gh-flow: unknown command '$cmd'" >&2; sed -n '2,7p' "$0" >&2; exit 2;;
esac
ROOT="$(workspace_root)" || die "run from inside the workspace"
shopt -s nullglob; ws=("$ROOT"/*.code-workspace); shopt -u nullglob
[ ${#ws[@]} -eq 1 ] || die "root must contain exactly one .code-workspace"
P="$(basename "${ws[0]}" .code-workspace)"
cd "$ROOT/$P"
R="$(gh repo view --json nameWithOwner --jq .nameWithOwner)"; O="${R%%/*}"; REPO="${R##*/}"
SPRINT_DAYS="${SPRINT_DAYS:-14}"
OTYPE="$(gh api "users/$O" --jq .type)"; OID="$(gh api "users/$O" --jq .id)"
if [ "$OTYPE" = Organization ]; then PBASE="orgs/$O"; PBASE2="orgs/$O"; else PBASE="users/$O"; PBASE2="users/$OID"; fi

pn(){ gh project list --owner "$O" --format json --jq ".projects[]|select(.title==\"$REPO\")|.number" | sed -n 1p; }
types_mode(){ if gh api "orgs/$O/issue-types" --jq '.[].name' 2>/dev/null | grep -qx Story; then echo type; else echo label; fi; }
ctx(){ PN="${PN:-$(pn)}"; [ -n "$PN" ] || die "no Project found; run: gh-flow.sh init"; TM="${TM:-$(types_mode)}"; }
tf(){ if [ "$TM" = type ]; then echo "type:$1"; else echo "label:\"type:$1\""; fi; }

# ---- project views (REST). If the API refuses, the PO creates the view by hand. ----
stage_field_id(){ gh api "$PBASE/projectsV2/$PN/fields" --paginate --jq '.[]|select(.name=="Stage")|.id' 2>/dev/null | sed -n 1p; }
mkview(){ # name layout filter [group-field-id]
  local body; body="$(python3 - "$1" "$2" "${3:-}" "${4:-}" <<'PY'
import json, sys
name, layout, flt, group = sys.argv[1:5]
b = {"name": name, "layout": layout}
if flt: b["filter"] = flt
if group: b["vertical_group_by"] = [int(group)]
print(json.dumps(b))
PY
)"
  for base in "$PBASE" "$PBASE2"; do
    if gh api -X POST "$base/projectsV2/$PN/views" --input - <<<"$body" >/dev/null 2>&1; then return 0; fi
  done
  echo "WARN: create view '$1' manually ($2, filter: ${3:-none})" >&2
}
sprint_view(){ ctx; mkview "Sprint ${1#sprint-}" board "is:issue milestone:\"$1\"" "$(stage_field_id)" || true; }

# ---- sprints: milestone = sprint-<start>, due = start + SPRINT_DAYS-1 ----
first_sprint(){ gh api "repos/$R/milestones?state=all&per_page=100" --paginate --jq '.[].title|select(startswith("sprint-"))|ltrimstr("sprint-")' | sort | sed -n 1p; }
sprint_start(){ python3 - "$1" "$(first_sprint)" "$SPRINT_DAYS" <<'PY'
import sys, datetime as dt
d = dt.date.fromisoformat(sys.argv[1]); s0 = sys.argv[2]; n = int(sys.argv[3])
s0 = dt.date.fromisoformat(s0) if s0 else d - dt.timedelta(days=d.weekday())
print(s0 + dt.timedelta(days=((d - s0).days // n) * n))
PY
}
ensure_milestone(){ local start="$1" title="sprint-$1" due
  due="$(python3 -c "import datetime as t;print((t.date.fromisoformat('$start')+t.timedelta(days=$SPRINT_DAYS-1)).isoformat())")"
  if [ -z "$(gh api "repos/$R/milestones?state=all&per_page=100" --paginate --jq ".[]|select(.title==\"$title\")|.number")" ]; then
    gh api "repos/$R/milestones" -f title="$title" -f due_on="${due}T23:59:59Z" -f description="Sprint $start..$due" >/dev/null
    sprint_view "$title" >/dev/null 2>&1 || true
  fi
  echo "$title"; }
milestone_for(){ ctx; ensure_milestone "$(sprint_start "$1")"; }
ms_number(){ gh api "repos/$R/milestones?state=all&per_page=100" --paginate --jq ".[]|select(.title==\"$1\")|.number"; }

# ---- project items / stage ----
item_id(){ gh project item-list "$PN" --owner "$O" --limit 1000 --format json --jq ".items[]|select(.content.number==$1)|.id" | sed -n 1p; }
stage(){ ctx; local n="$1" v="$2" item pid fid="" oid=""
  item="$(item_id "$n")"; [ -n "$item" ] || die "#$n is not in the Project"
  pid="$(gh project view "$PN" --owner "$O" --format json --jq .id)"
  read -r fid oid < <(gh project field-list "$PN" --owner "$O" --limit 100 --format json \
    --jq ".fields[]|select(.name==\"Stage\")|[.id,(.options[]|select(.name==\"$v\")|.id)]|@tsv") || true
  [ -n "$oid" ] || die "invalid stage '$v'"
  gh project item-edit --id "$item" --project-id "$pid" --field-id "$fid" --single-select-option-id "$oid" >/dev/null; }

init(){
  for l in type:Epic type:Feature type:Story type:Task schema-change blocked decision; do gh label create "$l" --force >/dev/null 2>&1 || true; done
  if [ "$OTYPE" = Organization ]; then
    for t in Epic Feature Story Task; do
      gh api "orgs/$O/issue-types" --jq '.[].name' 2>/dev/null | grep -qx "$t" \
        || gh api -X POST "orgs/$O/issue-types" -f name="$t" -F is_enabled=true -f description="$t" >/dev/null 2>&1 || true
    done
  fi
  git config core.hooksPath .dsh/githooks   # every worktree uses the committed git gate
  PN="$(pn)"; [ -n "$PN" ] || PN="$(gh project create --owner "$O" --title "$REPO" --format json --jq .number)"
  gh project link "$PN" --owner "$O" --repo "$R" >/dev/null 2>&1 || true
  gh project field-create "$PN" --owner "$O" --name Stage --data-type SINGLE_SELECT \
    --single-select-options "pending,planned,proto,built,done,blocked,dropped" >/dev/null 2>&1 || true
  for f in Start Target; do gh project field-create "$PN" --owner "$O" --name "$f" --data-type DATE >/dev/null 2>&1 || true; done
  TM="$(types_mode)"; local sid; sid="$(stage_field_id)"
  mkview "Backlog"            table   "is:issue is:open no:milestone $(tf Story) -stage:done,dropped"
  mkview "Epics & Features"   table   "is:issue is:open $(tf Epic),$(tf Feature)"
  mkview "Blocked"            table   "is:issue stage:blocked"
  mkview "Sprint Review"      table   "is:issue stage:built,done"
  mkview "Roadmap"            roadmap ""
  mkview "Board (all)"        board   "is:issue is:open" "$sid"
  for i in 0 1 2 3 4 5; do   # current + next 5 sprints, each with its own board view
    milestone_for "$(python3 -c "import datetime as t;print(t.date.today()+t.timedelta(days=$SPRINT_DAYS*$i))")" >/dev/null
  done
  echo "Project #$PN ready (types mode: $TM; hooks: .dsh/githooks)"; }

new(){ ctx
  local type="$1" title="$2"; shift 2
  local parent="" bodyf="" due="" ms="" labels=()
  while [ $# -gt 0 ]; do case "$1" in
    --parent) parent="$2";; --body-file) bodyf="$2";; --due) due="$2";; --label) labels+=("$2");;
    *) die "unknown option $1";; esac; shift 2; done
  case "$type" in Epic|Feature|Story|Task) ;; *) die "type must be Epic|Feature|Story|Task";; esac
  if [ -n "$due" ]; then ms="$(milestone_for "$due")"
  elif [ "$type" = Task ] && [ -n "$parent" ]; then ms="$(gh issue view "$parent" --json milestone --jq '.milestone.title // empty')"; fi
  case "$type" in Epic|Feature) ms="";; esac
  local a=(-f "title=$title") out n id
  if [ -n "$bodyf" ]; then a+=(-f "body=$(cat "$bodyf")"); fi
  if [ -n "$ms" ]; then a+=(-F "milestone=$(ms_number "$ms")"); fi
  for l in ${labels[@]+"${labels[@]}"}; do a+=(-f "labels[]=$l"); done
  if ! out="$(gh api "repos/$R/issues" "${a[@]}" -f "type=$type" --jq '[.number,.id]|@tsv' 2>/dev/null)"; then
    out="$(gh api "repos/$R/issues" "${a[@]}" -f "labels[]=type:$type" --jq '[.number,.id]|@tsv')"   # no Issue Types: label fallback
  fi
  read -r n id <<<"$out"
  if [ -n "$parent" ]; then gh api "repos/$R/issues/$parent/sub_issues" -F "sub_issue_id=$id" >/dev/null; fi
  gh project item-add "$PN" --owner "$O" --url "$(gh issue view "$n" --json url --jq .url)" >/dev/null 2>&1 || true
  stage "$n" pending
  echo "#$n $type '$title' ${ms:+milestone=$ms }${parent:+parent=#$parent}"; }

schedule(){ ctx; local n="$1" d="${2:-$(python3 -c "import datetime as t;print(t.date.today()+t.timedelta(days=$SPRINT_DAYS))")}" ms cur other x
  ms="$(milestone_for "$d")"
  cur="$(gh issue view "$n" --json milestone --jq '.milestone.title // empty')"
  [ -z "$cur" ] || die "#$n is already in $cur. Issues never migrate between milestones; split the remainder into a new Story."
  if gh issue view "$n" --json labels --jq '.labels[].name' | grep -qx schema-change; then
    other="$(gh issue list --milestone "$ms" --label schema-change --state all --json number --jq "[.[]|select(.number!=$n)]|length")"
    [ "$other" -eq 0 ] || die "$ms already has a schema-change Story. Re-slice into it or pick another sprint."
  fi
  for x in "$n" $(gh api "repos/$R/issues/$n/sub_issues" --paginate --jq '.[].number'); do gh issue edit "$x" --milestone "$ms" >/dev/null; done
  echo "#$n and its Tasks scheduled into $ms"; }

worktree(){ local id="$1"
  [[ "$id" =~ ^[a-z0-9]+(-[a-z0-9]+)*-(plan|proto|impl|test|spec|ops|fix)$ ]] || die "id must be <prefix>-<slug>-<phase>"
  git fetch -q origin main
  git worktree add -b "$id" "$ROOT/worktrees/$id" origin/main >/dev/null
  "$ROOT/.dsh/scripts/root-sync.sh" "$P" "$ROOT"; echo "$ROOT/worktrees/$id"; }

ready(){ local id="$1"
  gh pr ready "$id" >/dev/null || die "no PR for $id"
  echo "PR ready: $id (waiting for the PO's merge)"; }

cleanup(){ ctx; local id="$1" n
  [ "$(gh pr list --head "$id" --state merged --json number --jq length)" -ge 1 ] || die "no merged PR for $id"
  if [ -d "$ROOT/worktrees/$id" ]; then git worktree remove "$ROOT/worktrees/$id"; fi
  git branch -D "$id" >/dev/null 2>&1 || true
  git push origin --delete "$id" >/dev/null 2>&1 || true
  git worktree prune 2>/dev/null || true
  git checkout -q main 2>/dev/null || true; git pull -q --ff-only origin main
  n="$(gh issue list --state all --search "$id in:title" --json number,title --jq "[.[]|select(.title|startswith(\"$id:\"))][0].number // empty")"
  if [ -n "$n" ]; then stage "$n" done; fi
  "$ROOT/.dsh/scripts/root-sync.sh" "$P" "$ROOT"; echo "cleaned $id"; }

# Delete every worktree whose PR is merged and has no open PR (A4 local hygiene).
sweep(){ ctx; local want="${1:-all}" id wt merged open
  for wt in "$ROOT"/worktrees/*/; do
    [ -d "$wt" ] || continue
    id="$(basename "$wt")"
    if [ "$want" != all ] && [ "$want" != "$id" ]; then continue; fi
    merged="$(gh pr list --head "$id" --state merged --json number --jq length)"
    open="$(gh pr list --head "$id" --state open --json number --jq length)"
    if [ "$merged" -ge 1 ] && [ "$open" -eq 0 ]; then cleanup "$id"; else echo "keep $id (merged=$merged open=$open)"; fi
  done; }

case "$cmd" in
  init) init;; new) new "$@";; schedule) schedule "$@";; stage) stage "$@";;
  milestone) milestone_for "${1:-$(date +%F)}";; worktree) worktree "$@";; ready) ready "$@";; cleanup) cleanup "$@";;
  sweep) sweep "$@";;
  *) die "unknown command '$cmd'; run with no args for usage";;
esac
