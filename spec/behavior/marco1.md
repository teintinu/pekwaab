# Marco 1 rules (draft)

Status: **draft** — the requirements phase turns each row into a fixture and a failing domain test.
Owner decisions: D2, D7, D8, D9. UX: `docs/ux/FLOWS.md`, `docs/ux/WIREFRAMES.md`.

| ID | Rule | Scope | Runtimes | Fixture | Decision | Status |
|---|---|---|---|---|---|---|
| `M1-THEME-001` | Choose Day or Night from the local time, sunset and a hysteresis band. | client | ts, kotlin, swift | `spec/fixtures/M1-THEME-001/` | D2 | draft |
| `M1-UNITS-001` | Convert a canonical distance/consumption value for display without changing the stored value. | client | ts, kotlin, swift | `spec/fixtures/M1-UNITS-001/` | D2/R39 | draft |
| `M1-POI-001` | Return only POIs whose layer is enabled, within the requested bbox and zoom. | client | ts, kotlin, swift | `spec/fixtures/M1-POI-001/` | D2/D8 | draft |
| `M1-POI-002` | Declutter POIs deterministically by zoom, layer priority and stable id. | client | ts, kotlin, swift | `spec/fixtures/M1-POI-002/` | D2 | draft |
| `M1-VEHICLE-001` | Validate a vehicle profile: at least one energy source, non-negative consumption, level 0-100. | client + server | rust, ts, kotlin, swift | `spec/fixtures/M1-VEHICLE-001/` | D2/R43 | draft |
| `M1-CAMERA-001` | Recenter resumes follow mode after a manual pan; it is a no-op when already following. | client | ts, kotlin, swift | `spec/fixtures/M1-CAMERA-001/` | D2 | draft |

Notes:

- `M1-THEME-001` runs on the clients; the backend does not render a theme, so it has no Rust binding.
- `M1-POI-001` and `M1-POI-002` use the `PoiSource` port. The fake returns the fixture set; the real
  adapter reads self-hosted PostGIS (D8).
- `M1-UNITS-001` compares values with an explicit tolerance; it never compares formatted strings.
- `M1-VEHICLE-001` is shared because the server persists the profile and the clients edit it; the same
  fixture must pass in all four runtimes.
- The requirements prototype (D9) uses these fixtures and adds Playwright UI tests; it is not a
  runtime binding.
