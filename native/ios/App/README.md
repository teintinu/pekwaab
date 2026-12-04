# MapScreenApp (iOS)

SwiftUI renderer for the shared `MapScreenStore`. The view reads `model.view`
(the `MapScreenView`) and dispatches intents; it keeps no screen state.

## Generate and run

```bash
brew install xcodegen          # already installed on this machine
cd native/ios/App
xcodegen generate              # creates MapScreenApp.xcodeproj from project.yml
open MapScreenApp.xcodeproj    # pick an iPhone simulator and Run
```

CLI:

```bash
cd native/ios/App
xcodegen generate
xcodebuild build -scheme MapScreenApp -destination 'platform=iOS Simulator,name=iPhone 16'
```

`MapScreenApp.xcodeproj` is generated (ignored by git); `project.yml` is the source.
The map is a stub for now (vertical street + vehicle); a MapLibre-iOS adapter is a later Task.
