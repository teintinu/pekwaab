# ADR 0007 — Simulator fast-forward

Status: accepted; alpha only.

## Problem

The Umuarama → Niterói acceptance route takes many hours. A developer cannot wait in real time to test
charging stops, arrivals and hazard delivery.

## Decision

The alpha simulator gets a **“advance time”** action (for example “+1 hour”). It is a simulation-only
operation and never talks to the real GPS or the routing provider differently.

Semantics:

1. The requested duration is converted to distance at the **current slider speed**.
2. The jump stops at the first of:
   - next planned stop,
   - destination,
   - next traffic control (traffic signal, speed bump, speed camera),
   - requested duration.
3. At a traffic control the simulator applies the documented deceleration/stop behaviour, then continues
   with the remaining jump.
4. At a planned stop the simulator sets speed to **0**, fires the stop event and ends the jump. The
   driver resumes manually; remaining simulated time is discarded, not carried over.
5. At the destination speed becomes 0 and the jump ends.
6. Time-of-arrival/ETA shown by the HUD advances with the simulated time; real wall-clock waiting is not
   required.

The feature is visible only on alpha and behind the same route-planner alpha check as the simulator.
It must not be exposed in beta or production.

## Open data dependency

Traffic controls used by the jump need local data: `traffic_signals` exists; speed bumps
(`traffic_calming`) and speed cameras (`highway=speed_camera`) still need PostGIS import. Until then the
jump can only stop at stops/destination and the requested duration boundary.

## Test use

The acceptance test advances one hour at a time (at the displayed speed), confirms automatic charging/fuel
stops when the jump reaches them, and verifies hazards received by the other driver during the simulated
travel.
