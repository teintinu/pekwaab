import SwiftUI

@main
struct PekwaabApp: App {
  @StateObject private var state = AppState.shared
  @StateObject private var planner = RoutePlanner.shared
  @StateObject private var obd2 = OBD2State.shared
  @StateObject private var language = LanguageStore.shared
  @StateObject private var guidance = GuidanceSpeaker()

  var body: some Scene {
    WindowGroup {
      RootView()
        .tint(.pekwaabForest)
        .environmentObject(state)
        .environmentObject(planner)
        .environmentObject(obd2)
        .environmentObject(language)
        .environmentObject(guidance)
        // Every `Text`/`Label` LocalizedStringKey follows the picker immediately.
        .environment(\.locale, language.locale)
        // Rebuild the tab tree so navigation titles and cached view bodies use the new strings.
        .id(language.reloadToken)
        .task { await planner.restoreIfNeeded() }
        // Messages are produced outside SwiftUI (state/error text), so clear the transient ones
        // instead of leaving a banner in the previous language. `task(id:)` also runs when the
        // language token changes, even though the tab tree above is rebuilt by `.id`.
        .task(id: language.reloadToken) {
          // Guidance text and voice follow the language; stop instead of finishing a prompt in the
          // previous language. The user restarts it from the Route tab.
          guidance.stop()
          state.localizationDidChange()
          planner.localizationDidChange()
          obd2.localizationDidChange()
        }
    }
  }
}
