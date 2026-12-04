import SwiftUI

@main
struct MapScreenApp: App {
    var body: some Scene {
        WindowGroup {
            MapScreenRootView(model: MapScreenViewModel())
        }
    }
}
