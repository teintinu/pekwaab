import SwiftUI

@main
struct PekwaabApp: App {
  @StateObject private var state = AppState.shared
  @StateObject private var obd2 = OBD2State.shared

  var body: some Scene {
    WindowGroup {
      RootView()
        .environmentObject(state)
        .environmentObject(obd2)
    }
  }
}
