import Foundation
import Network

/// Small wrapper around `NWPathMonitor`; AppState mirrors the value and reacts to changes.
@MainActor
final class NetworkMonitor {
  private let monitor = NWPathMonitor()
  private let queue = DispatchQueue(label: "app.pekwaab.network-monitor")
  private(set) var isOnline = true
  var onChange: (@MainActor (Bool) -> Void)?

  init() {
    monitor.pathUpdateHandler = { [weak self] path in
      let online = path.status == .satisfied
      Task { @MainActor [weak self] in
        self?.update(online)
      }
    }
    monitor.start(queue: queue)
  }

  private func update(_ online: Bool) {
    guard online != isOnline else { return }
    isOnline = online
    onChange?(online)
  }
}
