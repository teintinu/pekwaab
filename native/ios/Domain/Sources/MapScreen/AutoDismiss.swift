import Foundation

/// A value that closes itself after a duration and reports its progress.
/// The renderer only paints `progress`; it never runs a timer.
public final class AutoDismiss {
    private let durationMs: Int64
    private var untilMs: Int64 = 0

    public init(durationMs: Int64) {
        self.durationMs = durationMs
    }

    public func open(nowMs: Int64) {
        untilMs = nowMs + durationMs
    }

    public func close() {
        untilMs = 0
    }

    public func toggle(nowMs: Int64) {
        if isOpen(nowMs) {
            close()
        } else {
            open(nowMs: nowMs)
        }
    }

    public func isOpen(_ nowMs: Int64) -> Bool {
        nowMs < untilMs
    }

    /// 0 at open, 1 when the duration elapsed.
    public func progress(_ nowMs: Int64) -> Double {
        guard isOpen(nowMs) else { return 0 }
        return 1 - Double(untilMs - nowMs) / Double(durationMs)
    }
}
