# Architecture

## Dependency rule

```
app ──▶ services ──▶ domain ◀── adapters
                       ▲
                       └── ports (traits declared by the domain)
```

`pekwaab-domain` depends on no workspace crate. Adapters and services depend on it. Apps depend on all.
Any arrow pointing out of the domain is a bug.

## Where a rule lives

| Kind of rule | Where | Example |
|---|---|---|
| What a hazard is, how long it lives, when it is a duplicate | `entities/hazard.rs` | `HazardKind::ttl_ms`, `Hazard::is_duplicate` |
| How energy is computed | `use_cases/estimate_energy.rs` | road-load formula with grade |
| How stops are chosen | `use_cases/plan_charging.rs` | greedy farthest-reachable |
| How a hazard is reported/voted | `use_cases/report_hazard.rs`, `vote_hazard.rs` | dedupe + confidence |
| What persistence must offer | `ports/*.rs` | `HazardRepository` |
| How Postgres/OCM/HTTP do it | `adapters/*`, `services/*` | SQL, JSON, routes |
| How it looks | `web/`, `android/`, `ios/` | UI only |

## Change protocol

1. Change the entity/use case **and its tests** in `crates/domain`.
2. Present the diff as the specification change and wait for approval.
3. Then update adapters, services and clients.

This is enforced socially by `AGENTS.md`; v0.1 will add a CI check that fails when a PR touches
`crates/domain` without a matching `spec:` label.

## Offline flow

```
GPS ──▶ tracker (platform) ──▶ POST /v1/trips/estimate ──▶ domain::EstimateEnergy
                    │  offline / API error
                    └─▶ WASM domain::EstimateEnergy (same code, same result)

report ──▶ local queue (IndexedDB / Room / JSON) with Idempotency-Key
       ──▶ connectivity returns ──▶ POST /v1/hazards (Idempotency-Key)
              success → remove; failure → attempts++, retry ≤ 5
       ──▶ domain::SyncOfflineHazards defines order and limits
```

Map/POI preloading uses `domain::PlanOfflineCoverage` (route bbox + 3 km corridor) in the browser; the
mobile apps reuse the same corridor constant in their prefetch hook.

## Versioning

`0.0.1` everywhere (Cargo workspace, `web/package.json`, Android `versionName`, iOS marketing version).
The owner validates, then we tag `1.0.0`.
