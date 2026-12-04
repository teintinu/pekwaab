import MapScreen
import SwiftUI

/// Adapts the shared store to SwiftUI. It only publishes what the store says;
/// it owns no screen rule and no timer logic beyond calling `tick`.
final class MapScreenViewModel: ObservableObject {
    @Published private(set) var view: MapScreen.MapScreenView
    private let store: MapScreenStore
    private var timer: Timer?

    init(clock: Clock = SystemClock()) {
        store = MapScreenStore(clock: clock)
        view = store.view
        store.observe { [weak self] view in
            self?.view = view
        }
        timer = Timer.scheduledTimer(withTimeInterval: 0.1, repeats: true) { [weak self] _ in
            self?.store.tick()
        }
    }

    func dispatch(_ intent: MapIntent) {
        store.dispatch(intent)
    }

    deinit {
        timer?.invalidate()
    }
}
