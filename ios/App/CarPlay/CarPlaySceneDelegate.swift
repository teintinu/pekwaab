import CarPlay
import UIKit

/// Entry point configured by `CPTemplateApplicationSceneSessionRoleApplication` in Info.plist.
@MainActor
final class CarPlaySceneDelegate: NSObject, CPTemplateApplicationSceneDelegate {
  private var coordinator: CarPlayCoordinator?

  func templateApplicationScene(
    _ templateApplicationScene: CPTemplateApplicationScene,
    didConnect interfaceController: CPInterfaceController
  ) {
    let coordinator = CarPlayCoordinator(
      interfaceController: interfaceController,
      state: AppState.shared,
      planner: RoutePlanner.shared
    )
    self.coordinator = coordinator
    coordinator.start()
  }

  func templateApplicationScene(
    _ templateApplicationScene: CPTemplateApplicationScene,
    didDisconnectInterfaceController interfaceController: CPInterfaceController
  ) {
    coordinator?.stop()
    coordinator = nil
  }
}
