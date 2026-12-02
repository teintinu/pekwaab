import Foundation

/// One OBD-II sample sent to `POST /v1/obd2/telemetry`.
///
/// The state of charge is required: it is the only value `ApplyTelemetry` can write to the vehicle
/// profile today. Speed, engine speed and voltage are transient context and are omitted when the
/// vehicle does not report them.
public struct OBD2Telemetry: Codable, Equatable, Sendable {
  public let socPercent: Double
  public let speedKmh: Double?
  public let rpm: Double?
  public let voltage: Double?

  public init(
    socPercent: Double,
    speedKmh: Double? = nil,
    rpm: Double? = nil,
    voltage: Double? = nil
  ) {
    self.socPercent = socPercent
    self.speedKmh = speedKmh
    self.rpm = rpm
    self.voltage = voltage
  }

  private enum CodingKeys: String, CodingKey {
    case socPercent = "soc_percent"
    case speedKmh = "speed_kmh"
    case rpm
    case voltage
  }
}

/// Pure send policy for OBD-II telemetry.
///
/// A sample is sent when it carries a finite state of charge and either nothing has been sent yet,
/// the state of charge moved by at least ``socChangeThreshold`` percentage points since the last
/// send, or at least ``minimumInterval`` seconds elapsed. A missing state of charge is never sent,
/// because the API cannot apply any other field to the profile.
///
/// The clock is a parameter, not `Date()`, so the policy stays a testable value type.
public struct TelemetryThrottle: Sendable {
  /// Minimum time between two sends when the state of charge barely moves.
  public static let minimumInterval: TimeInterval = 30

  /// State-of-charge movement, in percentage points, that bypasses the interval.
  public static let socChangeThreshold: Double = 1

  private var lastSentAt: Date?
  private var lastSentSocPercent: Double?

  public init() {}

  /// Returns `true` when this sample should be sent and records it as sent.
  ///
  /// Calling this is the commit point: a caller that then fails to reach the backend keeps the
  /// sample throttled instead of retrying on every poll.
  public mutating func shouldSend(socPercent: Double?, at now: Date) -> Bool {
    guard let socPercent, socPercent.isFinite else { return false }

    if let lastSentAt, let lastSentSocPercent {
      let movedEnough = abs(socPercent - lastSentSocPercent) >= Self.socChangeThreshold
      let waitedEnough = now.timeIntervalSince(lastSentAt) >= Self.minimumInterval
      guard movedEnough || waitedEnough else { return false }
    }

    self.lastSentAt = now
    self.lastSentSocPercent = socPercent
    return true
  }
}
