# Pekwaab — v0.0.1 plan

This folder holds **the complete and self-contained plan** for Pekwaab v0.0.1: product, features per
milestone, architecture, domain rules, test strategy, acceptance and brand assets. The code tree is built
from it (§11.3).

---

## Start here

1. Read **[`SPECs.md`](SPECs.md)** — it is the source of truth. In a conflict, it wins.
2. Read **[`CONTRACT.md`](CONTRACT.md)** before writing any business rule.
3. Consult the annexes when you need detail:

| File | Use it when you need… |
|---|---|
| [`SPECs.md`](SPECs.md) | vision, scope, features, acceptance criteria, tests, plans, backlog, decisions |
| [`GLOSSARY.md`](GLOSSARY.md) | vocabulary, canonical units, naming rules |
| [`DATA_MODEL.md`](DATA_MODEL.md) | entities, value objects, storage, offline and sync |
| [`API.md`](API.md) | HTTP contract, community pods, payloads, errors, limits, idempotency |
| [`DESIGN_TOKENS.md`](DESIGN_TOKENS.md) | colors, typography, spacing, motion, icons |
| [`CONTRACT.md`](CONTRACT.md) | rule registry, fixtures, tolerances, runners, parity |
| [`assets/`](assets/) | logo, app icons, semantic icon library |

---

## The product in one sentence

Pekwaab is an **energy-aware** driving companion: it plans the trip around the vehicle, shows distance,
time, energy per source and approximate cost with honesty (`unknown` instead of zero), guides turn by turn,
works offline and shares hazards — while being a single product on the web, on Android and on the iPhone,
with Android Auto and CarPlay.

---

## Structure of this plan

```text
plan/
├─ README.md               this file
├─ SPECs.md                single document (product + features + plans + tests)
├─ GLOSSARY.md             terms, units and names
├─ DATA_MODEL.md           entities, storage, offline/sync
├─ API.md                  HTTP contract + community pods
├─ DESIGN_TOKENS.md        visual tokens and use of brand/icons
├─ CONTRACT.md             behavior contract (spec/fixtures)
└─ assets/
   ├─ README.md            how to use brand and icons
   ├─ brand/               logo and app icons (SVG)
   └─ icons/               33 semantic icons (24×24, currentColor) + preview
```

---

## How to start the tree

In the root of the new repository (empty of code). If this directory is not yet a git repository, run
`git init` first (or copy `plan/` into the new repository); the commands assume `plan/` at the root.

```bash
# branch with no previous history
git switch --orphan rebuild/0.0.1

# copy this folder to the root
cp -R /path/to/plan ./plan
git add plan
git commit -m "docs(plan): add unified SPECs for the 0.0.1 rebuild"
```

Build order (detail in `SPECs.md` §11.3):

1. `spec/` + `backend/` (Rust workspace) with the Milestone 1 fixtures.
2. `packages/domain` (TS), `packages/adapters-fake`, `packages/ui-domain`, `packages/ui-web`, `apps/web`.
3. `native/android/domain` and `native/ios/Domain` with the same fixture runner.
4. `backend/crates/{domain,adapters,services,app}` for the server rules.
5. Milestone 1: map, marker, recenter, day/night, POI, Settings.
6. Only then the acceptance ladder, starting with **S1**.

Golden rule: **spec and domain before adapter and UI; fixture before implementation.**

---

## The nine milestones

| Milestone | Delivery | Gate |
|---|---|---|
| 1 | Fullscreen map, marker, recenter, day/night, POI, Settings | fixtures + demo + POI contract |
| 2 | Search by name, Home/Work, recents, favorites, categories | search + states |
| 3 | Preview with alternatives, forecast per source and cost | energy + price + cost |
| 4 | Stops: add, reorder, remove, dwell | route session |
| 5 | Navigation: banner, lanes, ETA, recalculation | **executable S1** |
| 6 | Speedometer and limit with speeding states | hysteresis + no limit |
| 7 | Voice, sounds, ducking, voice search | priority + modes |
| 8 | Hazards, alerts, popups, offline queue | idempotency + dedupe |
| 9 | Arrival, share ETA, planned trips, Settings | 3-client demo + S1 approved |

---

## Rules that never change

- No migration, backfill or shim before 1.0.0.
- No business rule outside the domain (component, hook, handler, SQL, manifest).
- No invented number: `unknown` is a state, never zero.
- No raw coordinate in the normal UI.
- No interface text outside the localization catalog.
- No commit/push without the owner typing exactly `approved` after the stage.
- Every shared behavior has a fixture and runs on the runtimes in scope.
- The **BE** is a set of always-on services (gateway/auth/directory/signaling/turn/seed/admin + hazard/traffic/traffic_signal pods): each pod has its own store, issues a Cloudflare TURN credential and there is no feature HTTP API.
- Google/Apple/Microsoft login is mandatory for the server and to be a node; local mode requires no account.
- Peers see an ephemeral `peer_ref` and the **IP** of the direct connection (or the TURN relay); account and `node_id` never cross the P2P wire.
- **SDP is self-hosted**; **ICE (STUN/TURN) is Cloudflare**; IPv6-first with IPv4/TURN fallback. On a direct connection the peer sees the IP, on relay it sees the TURN.
- The **static** seed is read-only S3: tiles/catalog/assets; native reads directly with a read-only key, PWA through a proxy; boot proves the credential does not write.
- Hazard, traffic signal and traffic live in independent pods, each with its own Postgres/Redis; no shared database and no replication. Each pod is **just another node**: clients exchange snapshot/delta with any peer, with no leader or priority.
- In the traffic signal case, the catalog (point/URL/timing) lives in Postgres and **only the current state** lives in Redis, with a 10 min TTL.
- The set of pods covers every `topic`; each pod covers every `cell` of its topic (`radius_m`/`priority` are query/ordering). Each pod downloads external sources into DB or S3 + index and redistributes them over WebRTC.
- The seed also travels over P2P: `sha256` objects in 16 KiB chunks; S3 is the origin/fallback and the P2P cache
  reduces the MEGA rate.
- Regions of interest are local; the server receives no list of regions.
- Only an authenticated node sees `peer_ref`/IP; a repeated invalid `peer_ref` suffers backoff and an IP ban for 24 h.

---

## Assets

- Brand: [`assets/brand/`](assets/brand/) — logo and icons (SVG).
- Semantic icons: [`assets/icons/`](assets/icons/) — 33 24×24 icons in `currentColor`, with mapping
  to Lucide/Material/SF Symbols and a preview at [`assets/icons/preview.html`](assets/icons/preview.html).
- Usage, proportion and recoloring: [`DESIGN_TOKENS.md`](DESIGN_TOKENS.md) §1 and §12.

---

## Scope and next step

- **Scope:** Pekwaab v0.0.1, minimal server (identity/seed/signaling) and P2P WebRTC.
- **S1:** not yet run in the new tree; only it is enabled.
- **Next step:** apply the bootstrap (§11.3) and deliver Milestone 1 with fixtures and demo; auth/node/
  rendezvous/signaling come before Milestone 8.
