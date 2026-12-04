# Map screen domain (iOS)

Shared state holder for the M1 map screen, mirroring `packages/ui-domain`:

- `MapScreenModel` — state machine and timers (sound menu: 1.5 s).
- `MapScreenView` — the complete render description (map camera, vehicle anchor `bottom-center`, instruction, speed, stats, actions, sound, flags).
- `MapScreenStore` — one shared instance that publishes the current view; SwiftUI/UIKit views only read it and dispatch intents.

```bash
cd native/ios/Domain
swift test
```
