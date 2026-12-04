import Foundation

/// Single shared holder (the Jotai equivalent): views read `view` and never
/// compute or keep screen state themselves.
public final class MapScreenStore {
    public private(set) var view: MapScreenView
    private let model: MapScreenModel
    private var observers: [(MapScreenView) -> Void] = []

    public init(clock: Clock) {
        model = MapScreenModel(clock: clock)
        view = model.update()
    }

    public func tick() {
        view = model.update()
        notify()
    }

    public func dispatch(_ intent: MapIntent) {
        model.dispatch(intent)
        view = model.update()
        notify()
    }

    public func observe(_ observer: @escaping (MapScreenView) -> Void) {
        observers.append(observer)
        observer(view)
    }

    private func notify() {
        observers.forEach { $0(view) }
    }
}
