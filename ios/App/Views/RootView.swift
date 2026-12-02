import SwiftUI

struct RootView: View {
  var body: some View {
    TabView {
      HomeView()
        .tabItem { Label("Drive", systemImage: "location.fill") }

      RouteView()
        .tabItem { Label("Route", systemImage: "arrow.triangle.turn.up.right.diamond.fill") }

      HazardsView()
        .tabItem { Label("Hazards", systemImage: "exclamationmark.triangle.fill") }

      OBD2View()
        .tabItem { Label("OBD-II", systemImage: "car.side.fill") }

      VehicleView()
        .tabItem { Label("Vehicle", systemImage: "car.fill") }

      SettingsView()
        .tabItem { Label("Settings", systemImage: "gearshape.fill") }
    }
  }
}
