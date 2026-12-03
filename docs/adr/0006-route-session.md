# ADR 0006 — Route session, stops and recalculation

Status: accepted; implementation in progress.

## Problem

A long route (Beberibe → Trindade) must survive a detour to a restaurant, stop reordering, alternative
selection, and automatic rerouting when the driver leaves the line.

## Model

```text
RouteSession
  main_route: Route              # the original origin → destination
  active_route: Route            # what the HUD is following (main or a sub-route)
  stops: [Stop]                  # ordered; each has lat/lon, label, id
  alternatives: [Route]          # provider candidates for the active leg
  next_stop_index: usize
```

Operations (domain use cases, not HTTP-only):

- `AddStop`: insert after the current stop; plan `current → stop` as a sub-route; keep `main_route`.
- `RemoveStop` / `MoveStop`: reorder, then replan the affected leg.
- `SelectAlternative`: replace `active_route` with the chosen candidate, keep `main_route`.
- `RestoreMain`: set `active_route = main_route` and clear the detour.
- `Recalculate`: choose the target (next stop when off-route; main route otherwise) and ask the
  provider for a fast route; alternatives stay optional.

## Recalculation cadence

- Driver leaves the active line → recalculate **only to the next stop**.
- Next stop ETA between 10 and 30 minutes → recalculate that leg **every 3 minutes** and offer a better
  alternative if its duration is materially lower.
- A main route exists → recalculate the main route **every 3 hours** in the background.
- A manual “Recalcular” button bypasses the timers and targets the next stop immediately.

All timers run only while tracking is active and the network policy allows direct/online routing.
Off-route detection uses a corridor threshold (default 60 m) and a minimum distance travelled since the
last calculation to avoid churn.

## UI

- Map click: place card with “Adicionar como próxima parada”.
- Route panel: ordered stop list with X and ↑/↓, alternatives as clickable cards, “Recalcular”.
- HUD: next maneuver and active leg only; main route restoration is one tap.
