import Foundation

/// Errors surfaced while talking to an ELM327-class OBD-II adapter.
///
/// Associated messages are strings so the error is `Sendable` across async boundaries and can be
/// shown directly in SwiftUI (see `LocalizedError`).
public enum Elm327Error: Error, Equatable, Sendable, LocalizedError {
  /// No adapter is connected, or the link dropped.
  case notConnected
  /// The adapter did not answer within the command deadline.
  case timeout
  /// The vehicle answered `NO DATA` for the request.
  case noData
  /// The adapter answered `?`, meaning the command/PID is not supported.
  case unsupportedCommand(String)
  /// The response did not contain a frame for the requested PID.
  case malformed(String)
  /// The Bluetooth/serial link itself failed.
  case transport(String)
  /// Bluetooth is off, unauthorized or unsupported on this device.
  case bluetoothUnavailable(String)
  /// A scan finished without finding an adapter.
  case noAdapterFound

  public var errorDescription: String? {
    switch self {
    case .notConnected:
      return "No OBD-II adapter is connected."
    case .timeout:
      return "The OBD-II adapter did not answer in time."
    case .noData:
      return "The vehicle returned NO DATA for that request."
    case .unsupportedCommand(let command):
      return "The adapter does not support \(command)."
    case .malformed(let message):
      return "Unexpected OBD-II response: \(message)"
    case .transport(let message):
      return "OBD-II link error: \(message)"
    case .bluetoothUnavailable(let message):
      return message
    case .noAdapterFound:
      return "No ELM327, OBD or V-Link Bluetooth LE adapter was found."
    }
  }
}

/// A Bluetooth LE adapter discovered while scanning.
public struct OBD2Adapter: Identifiable, Equatable, Sendable {
  public let id: UUID
  public let name: String
  public let rssi: Int?

  public init(id: UUID, name: String, rssi: Int? = nil) {
    self.id = id
    self.name = name
    self.rssi = rssi
  }
}

/// Text link to an ELM327-class adapter.
///
/// The protocol is deliberately tiny so ``Elm327Client`` can be tested with an in-memory fake and
/// so other links (USB serial on a Mac, a future MFi accessory) can be added without touching the
/// parser. Implementations must serialize calls, own their connection lifecycle, and return the
/// adapter's text with the `>` prompt included or stripped; the parser accepts either.
public protocol OBD2Transport: Sendable {
  /// Opens the link and leaves the adapter ready to accept commands.
  func connect() async throws
  /// Closes the link. Safe to call when not connected.
  func disconnect()
  /// Sends one command (without the trailing `\r`) and returns the raw adapter text.
  func command(_ text: String) async throws -> String
}
