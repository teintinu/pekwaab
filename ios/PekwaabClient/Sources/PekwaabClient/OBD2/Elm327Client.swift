import Foundation

/// ELM327 command client: initialization, standard PIDs, diagnostics and response cleanup.
///
/// The actor is the serialization boundary: commands are queued inside the actor so two callers
/// (for example the 1-second gauge poll and a DTC read) can never write to the adapter at the same
/// time. Each command has a hard 2-second deadline by default, implemented by racing the transport
/// against a sleep and cancelling the loser.
///
/// The client owns no Bluetooth code: inject any ``OBD2Transport``, including a fake in tests.
public actor Elm327Client {
  /// Default per-command deadline.
  public static let defaultTimeout = Duration.seconds(2)

  /// The link used for commands.
  public nonisolated let transport: any OBD2Transport

  private let timeout: Duration
  private var isBusy = false
  private var waiters: [CheckedContinuation<Void, Never>] = []

  /// Wraps a transport. No bytes are exchanged until a method is awaited.
  public init(transport: any OBD2Transport, timeout: Duration = Elm327Client.defaultTimeout) {
    self.transport = transport
    self.timeout = timeout
  }

  // MARK: - Link lifecycle

  /// Opens the transport and runs ``initialize()``.
  public func connect() async throws {
    try await transport.connect()
    try await initialize()
  }

  /// Runs the standard ELM327 setup: `ATZ`, `ATE0`, `ATL0`, `ATSP0`.
  ///
  /// Every call is serialized like any other command. `ATZ` is allowed to answer with a banner
  /// (`ELM327 v1.5`); the setup commands after it must answer `OK`.
  public func initialize() async throws {
    _ = try await perform("ATZ")
    for command in ["ATE0", "ATL0", "ATSP0"] {
      let response = try await perform(command).joined(separator: " ")
      guard response.uppercased().contains("OK") else {
        throw Elm327Error.malformed("expected OK from \(command), received \(response)")
      }
    }
  }

  /// Closes the link. The stored peripheral identifier is owned by the app, not the client.
  public func disconnect() {
    transport.disconnect()
  }

  // MARK: - Standard PIDs

  /// Vehicle speed in km/h (`010D`: `A`).
  public func speedKmh() async throws -> Double {
    let data = try await payload(for: "010D", marker: [0x41, 0x0D])
    return Double(try Elm327Response.byte(data, at: 0, command: "010D"))
  }

  /// Engine speed in RPM (`010C`: `(A * 256 + B) / 4`).
  public func rpm() async throws -> Double {
    let data = try await payload(for: "010C", marker: [0x41, 0x0C])
    return Double(try Elm327Response.word(data, command: "010C")) / 4.0
  }

  /// Fuel-tank level in percent (`012F`: `A * 100 / 255`).
  public func fuelPercent() async throws -> Double {
    let data = try await payload(for: "012F", marker: [0x41, 0x2F])
    return Double(try Elm327Response.byte(data, at: 0, command: "012F")) * 100.0 / 255.0
  }

  /// High-voltage battery state of charge in percent (`015B`: `A * 100 / 255`).
  ///
  /// Mode `01` PID `5B` is the SAE J1979 "hybrid/EV battery pack remaining charge" slot, but not
  /// every electric vehicle answers it: many need manufacturer-specific PIDs. `NO DATA`/`?`
  /// therefore just mean "no state of charge available" to the caller.
  public func batterySocPercent() async throws -> Double {
    let data = try await payload(for: "015B", marker: [0x41, 0x5B])
    return Double(try Elm327Response.byte(data, at: 0, command: "015B")) * 100.0 / 255.0
  }

  /// Engine coolant temperature in °C (`0105`: `A - 40`).
  public func coolantC() async throws -> Double {
    let data = try await payload(for: "0105", marker: [0x41, 0x05])
    return Double(try Elm327Response.byte(data, at: 0, command: "0105")) - 40.0
  }

  /// Battery/control-module voltage in volts.
  ///
  /// Prefers the standard control-module PID `0142` (`(A * 256 + B) / 1000`) and falls back to the
  /// adapter's own `ATRV` reading when the vehicle does not answer it, which most clones do.
  public func voltage() async throws -> Double {
    do {
      let data = try await payload(for: "0142", marker: [0x41, 0x42])
      return Double(try Elm327Response.word(data, command: "0142")) / 1000.0
    } catch Elm327Error.noData {
      let lines = try await perform("ATRV")
      return try Elm327Response.voltage(from: lines, command: "ATRV")
    }
  }

  /// Stored diagnostic trouble codes (mode `03`), for example `["P0133"]`.
  ///
  /// A vehicle with no stored codes returns an empty array. `NO DATA` or `?` surfaces as an error
  /// so the UI can say the vehicle/adapter does not report DTCs.
  public func storedDTCs() async throws -> [String] {
    let data = try await payload(for: "03", marker: [0x43])
    return Elm327Response.decodeDTCs(data)
  }

  // MARK: - Command plumbing

  /// Sends one command, enforces the deadline and returns cleaned lines.
  private func perform(_ command: String) async throws -> [String] {
    await acquire()
    defer { release() }
    try Task.checkCancellation()

    let transport = self.transport
    let timeout = self.timeout
    let raw: String
    do {
      raw = try await withThrowingTaskGroup(of: String.self) { group in
        group.addTask {
          try await transport.command(command)
        }
        group.addTask {
          try await Task.sleep(for: timeout)
          throw Elm327Error.timeout
        }
        defer { group.cancelAll() }
        guard let first = try await group.next() else {
          throw Elm327Error.timeout
        }
        return first
      }
    } catch let error as Elm327Error {
      throw error
    } catch is CancellationError {
      if Task.isCancelled {
        throw CancellationError()
      }
      throw Elm327Error.timeout
    } catch {
      throw Elm327Error.transport(error.localizedDescription)
    }

    let lines = try Elm327Response.lines(raw: raw, command: command)
    try Elm327Response.checkErrors(lines, command: command)
    return lines
  }

  private func payload(for command: String, marker: [UInt8]) async throws -> [UInt8] {
    let lines = try await perform(command)
    return try Elm327Response.payload(lines: lines, marker: marker)
  }

  /// One-command-at-a-time gate that survives the actor's suspension points.
  private func acquire() async {
    if !isBusy {
      isBusy = true
      return
    }
    await withCheckedContinuation { continuation in
      waiters.append(continuation)
    }
  }

  private func release() {
    if waiters.isEmpty {
      isBusy = false
    } else {
      waiters.removeFirst().resume()
    }
  }
}
