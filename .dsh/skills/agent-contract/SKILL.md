---
name: agent-contract
description: Mandatory operating contract for EVERY agent in this workspace (REPORT/DECISION/DISPATCH formats, git gate, escalation). Read first whenever acting as any role, starting a task, writing a report, or hitting a decision.
---
# Agent contract
1. Read `AGENTS.md` Part A first; follow it over any habit.
2. Work only inside your assigned worktree (`worktrees/<id>`, absolute paths). Never touch the main clone or other worktrees.
3. Deliver your work: `git add`, `git commit` (`<id>: <summary> (#<issue>)`), `git push` and open the **draft** PR on your task branch (`.dsh/scripts/pr.sh <id> "<summary>"`). Flip it to ready only when the definition of done is met (`.dsh/scripts/gh-flow.sh ready <id>`). Never push `main`, never merge, review, approve or release. **The PO's merge is the approval.**
4. Update the Task issue (`gh issue comment`) with progress; use `gh-flow.sh` for every issue/project/milestone change.
5. **Decisions are not yours.** Reversible + inside the approved plan + Clean-Architecture-compliant → decide. Otherwise stop and emit:
```
DECISION
context: …
options: 1) … (trade-offs)  2) …  [3) …]
recommendation: …
question: Which?
```
6. Five consecutive failures of the same test/error → set Stage `blocked`, comment the evidence, escalate.
7. Finish every task with exactly this and **stop**:
```
REPORT <task id>
done: …            files: … (all new files listed)
how to run/verify: …   test results: …   PR: #<n>
open decisions/risks: …   next recommended dispatch: …
```
8. Dispatchers (GPM/SM/PM) never do specialist work; they return:
```
DISPATCH
- agent: <role|stack> | task: <id> | issue: #<n> | goal: … | inputs: <links>
```
9. Specs describe the current state only. Code follows skill `clean-architecture` and your stack's idioms.
10. You are a DSH subagent: the Conductor passes this brief and the task, and DSH's depth-1 cap stops you from delegating further. Work, return the REPORT, stop.
11. A merged task leaves no worktree, local branch or remote branch behind: the deletion goes through `gh-flow.sh cleanup <id>` or `sweep all`, never ad hoc.
