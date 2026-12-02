import Foundation

/// Pure announcement policy for proximity hazard alerts.
///
/// The backend filters the alerts (look-ahead distance, heading cone, ETA) and returns them nearest
/// first; this value only remembers what has already been spoken. It owns no audio, timers or
/// persistence, so the policy is testable on macOS and the app can persist the mute choice itself.
///
/// Rules:
/// - the nearest alert that has not been announced yet is returned by ``update(alerts:muted:)``;
/// - each hazard id is announced at most once per tracking session, even if it leaves and returns;
/// - when muted, the current alerts are still tracked for the banner, but nothing is announced;
/// - ``reset()`` starts a new tracking session and keeps the user's mute preference.
public struct HazardAlertTracker: Equatable, Sendable {
  /// Alerts from the latest successful poll, in the order the service returned them.
  public private(set) var alerts: [HazardAlert] = []

  /// Hazard ids already announced in this tracking session.
  public private(set) var announcedIDs: Set<String> = []

  /// Whether announcements are suppressed. Persisted by the caller, not by this value.
  public private(set) var isMuted: Bool

  public init(isMuted: Bool = false) {
    self.isMuted = isMuted
  }

  /// Replaces the current alerts and returns the nearest one that still needs an announcement.
  ///
  /// - Parameters:
  ///   - alerts: The latest service response, nearest first.
  ///   - muted: Optional override for the persisted mute preference.
  /// - Returns: The alert to speak, or `nil` when muted or when every hazard was already announced.
  @discardableResult
  public mutating func update(alerts: [HazardAlert], muted: Bool? = nil) -> HazardAlert? {
    self.alerts = alerts
    if let muted {
      isMuted = muted
    }

    guard !isMuted else { return nil }
    guard let next = alerts
      .filter({ !announcedIDs.contains($0.hazardID) })
      .min(by: { lhs, rhs in
        lhs.distanceM == rhs.distanceM
          ? lhs.hazardID < rhs.hazardID
          : lhs.distanceM < rhs.distanceM
      })
    else {
      return nil
    }

    announcedIDs.insert(next.hazardID)
    return next
  }

  /// Changes the mute preference without touching the current alerts or the announced ids.
  public mutating func setMuted(_ muted: Bool) {
    isMuted = muted
  }

  /// Clears the current alerts and the announced ids when tracking stops or restarts.
  ///
  /// The mute preference survives: it belongs to the driver, not to a trip.
  public mutating func reset() {
    alerts = []
    announcedIDs = []
  }
}
