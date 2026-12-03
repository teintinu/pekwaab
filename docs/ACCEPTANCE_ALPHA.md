# Acceptance test — Umuarama → Niterói with Parati

Goal: two independent drivers/instances, one MG4 Urban Luxury 54 kWh and one Renault Kwid 1.0 Flex 2026,
route Umuarama-PR → Parati-RJ → Niterói-RJ.

## Ready

- Both vehicles are in the reference catalog (`mg4-urban-luxury`, `renault-kwid-flex-2026`).
- Vehicle profiles persist `energy_sources` and `tank_percent`.
- Route with the Parati stop measured on alpha: **1049 km / 15 h** (straight-line provider).
- City/street search and the route stop list are available.
- Simulator (alpha) follows the route with a speed slider, stops at waypoints/end, and the HUD uses it.

## Test procedure

1. Driver A uses **alpha**; driver B uses **beta** (separate trips databases and screens).
2. Register the MG4 on alpha and the Kwid on beta.
3. Search “Umuarama”, “Parati” and “Niterói”; add Parati as stop and Niterói as destination.
4. Enable the simulator and travel at the speed shown; use **advance time (+1 h)** to avoid waiting. The jump stops at Parati, at the next traffic control and at the destination; at a stop speed becomes 0.
5. Check the charging/fuel stops chosen by the planner.
6. Report a hazard from A and verify B receives the alert.
7. Add/remove/reorder two stops and confirm the main route survives.

## Current blockers (test will fail)

- **Automatic charging/fuel stops for this corridor:** the charging planner uses demo/static station data
  and the PostGIS charging coverage is São Paulo; there are no compatible chargers along most of the route.
  Compatibility (plug/DC power) and “fastest route” selection are not implemented.
- **Hazard propagation between alpha and beta:** each environment has its own backend and Trystero room
  membership is not proven across hosts; it must be verified/implemented before this assertion is valid.
- **Acceleration/braking:** the simulator jumps to the slider speed; it does not model acceleration or
  braking time yet.
- **Separate instances:** alpha/beta are separate, but the backend still stores only one vehicle profile per
  deployment, so two drivers on the *same* environment are not supported.
