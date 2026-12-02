import SwiftUI

@main
struct PekwaabApp: App {
  @StateObject private var state = AppState.shared

  var body: some Scene {
    WindowGroup {
      RootView()
        .environmentObject(state)
    }
  }
}
