# Pekwaab 0.0.1 — test build

This build is for validation; after your pass it becomes v1.

## Artifacts

| Artifact | Path |
| --- | --- |
| Android APK (signed, production API) | `dist/pekwaab-0.0.1.apk` |
| Android AAB | `dist/pekwaab-0.0.1.aab` |
| Web app | <https://app.pekwaab.com> |
| Alpha web/API | <https://alpha.app.pekwaab.com> |
| Marketing site | <https://pekwaab.com> |

The APK points at `https://app.pekwaab.com` and was signed with a **local test key** at
`.local/release.keystore` (password `pekwaab-local-2026`, alias `pekwaab`). Replace it with your own
keystore before publishing; `.local/` is gitignored.

Install on a device with USB debugging:

```bash
adb install -r dist/pekwaab-0.0.1.apk
```

## Test checklist

- [ ] Browser asks for location; denying it opens the explanation dialog, allowing it centers the map.
- [ ] Track a drive: points, speed, altitude and distance update; the route preloads hazards/traffic.
- [ ] Plan a route: distance/duration, turn-by-turn steps and spoken guidance (Android TTS).
- [ ] “Next stops”: exactly four items, ordered by distance; electric shows charging, combustion shows
  fuel; lodging/food/restroom appear; tapping one re-plans with the stop and keeps the destination.
- [ ] Report a hazard online and offline (queued, synced later); confirm/deny votes work.
- [ ] Proximity alert banner and speech appear when approaching a hazard; mute works.
- [ ] Offline library: downloads have description/size/last use; deleting a map warns about routes and
  shows total bytes freed.
- [ ] Android Auto and CarPlay launch and show the templates (needs a car or emulator).
- [ ] OBD-II: pair a BLE adapter and see telemetry update the state of charge.
- [ ] Saved places: save the current location, reload the page, confirm it persists and syncs through the KV store; delete it.
- [ ] P2P badge shows nearby drivers while tracking (two browsers in the same geohash cell).

## Known limitations in 0.0.1

- Amenities in “next stops” use a demo dataset; Overpass is unreachable from the cluster (Q4).
- P2P is experimental: no TURN server yet, web only; native WebRTC clients are not started.
- Offline manager exists on the web only; Android/iOS still cannot list/delete downloads (Q5).
- iOS has no signed IPA (needs an Apple Developer team); the simulator build and 134 package tests pass.
- Nothing has been exercised on a physical device by the agent; the APK and the web build are the
  first real-device candidates.
- Alpha deploys are manual via `scripts/deploy-alpha.sh` (Q6).

## Open questions

See [REQUIREMENTS.md](REQUIREMENTS.md) Q1–Q7. Reply by id, for example:
`Q1 opt-in; Q2 yes up to 50 GB; Q7 approve Trystero`.
