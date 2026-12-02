import Combine
import Foundation
import PekwaabClient

/// Owns the CoreBluetooth OBD-II link, the ELM327 client and the live gauge poll.
///
/// Bluetooth work happens in ``CoreBluetoothTransport``/``Elm327Client``; this type only translates
/// their async results into published state for SwiftUI and persists the last adapter identifier so
/// a reconnect survives an app restart. It never derives vehicle rules locally.
@MainActor
final class OBD2State: ObservableObject {
  static let shared = OBD2State()

  private static let lastPeripheralKey = "pekwaab.obd2.lastPeripheralIdentifier"
  private static let lastAdapterNameKey = "pekwaab.obd2.lastAdapterName"

  // Link
  @Published private(set) var isScanning = false
  @Published private(set) var isConnecting = false
  @Published private(set) var isConnected = false
  @Published private(set) var adapterName: String?
  @Published private(set) var adapters: [OBD2Adapter] = []
  @Published private(set) var lastPeripheralIdentifier: UUID?
  @Published private(set) var lastAdapterName: String?
  private enum LinkStatus: Equatable {
    case notConnected
    case scanning
    case found(Int)
    case noAdapters
    case ready
    case connecting(String)
    case connected
    case disconnected
    case connectionLost
  }

  @Published private var linkStatus: LinkStatus = .notConnected

  /// Human-readable link status, rebuilt in the current app language.
  var statusMessage: String {
    switch linkStatus {
    case .notConnected: return AppLocalization.string("Not connected")
    case .scanning: return AppLocalization.string("Scanning for Bluetooth LE adapters…")
    case .found(let count): return AppLocalization.string("\(count) adapters found")
    case .noAdapters: return AppLocalization.string("No adapters found")
    case .ready: return AppLocalization.string("Ready to connect")
    case .connecting(let name): return AppLocalization.string("Connecting to \(name)…")
    case .connected: return AppLocalization.string("Connected")
    case .disconnected: return AppLocalization.string("Disconnected")
    case .connectionLost: return AppLocalization.string("Connection lost")
    }
  }

  // Live telemetry
  @Published private(set) var speedKmh: Double?
  @Published private(set) var rpm: Double?
  @Published private(set) var fuelPercent: Double?
  @Published private(set) var coolantC: Double?
  @Published private(set) var voltage: Double?
  @Published private(set) var batterySocPercent: Double?
  @Published private(set) var updatedAt: Date?

  // Telemetry sync
  @Published private(set) var lastTelemetrySyncAt: Date?
  @Published private(set) var serverProfileNotConfigured = false

  // Diagnostics
  @Published private(set) var dtcs: [String] = []
  @Published private(set) var hasReadDTCs = false
  @Published private(set) var isReadingDTCs = false

  @Published private(set) var errorMessage: String?

  private let defaults: UserDefaults
  private let transport: CoreBluetoothTransport
  private let client: Elm327Client
  private var scanTask: Task<Void, Never>?
  private var pollTask: Task<Void, Never>?
  private var telemetryThrottle = TelemetryThrottle()
  private var isSendingTelemetry = false

  private init() {
    let defaults = UserDefaults.standard
    let transport = CoreBluetoothTransport()

    self.defaults = defaults
    self.transport = transport
    self.client = Elm327Client(transport: transport)
    self.lastPeripheralIdentifier = defaults
      .string(forKey: Self.lastPeripheralKey)
      .flatMap(UUID.init(uuidString:))
    self.lastAdapterName = defaults.string(forKey: Self.lastAdapterNameKey)
  }

  // MARK: - Scanning

  func startScan() {
    guard !isScanning else { return }
    isScanning = true
    adapters = []
    errorMessage = nil
    linkStatus = .scanning

    scanTask?.cancel()
    scanTask = Task { @MainActor [weak self] in
      guard let self else { return }
      do {
        try await self.transport.startScan()
      } catch {
        self.isScanning = false
        self.errorMessage = AppLocalization.errorText(error)
        self.linkStatus = .notConnected
        return
      }

      for await found in self.transport.adapterStream() {
        self.adapters = found
        if !found.isEmpty {
          self.linkStatus = .found(found.count)
        }
      }

      self.isScanning = false
      if !self.isConnected && !self.isConnecting {
        self.linkStatus = self.adapters.isEmpty ? .noAdapters : .ready
      }
    }
  }

  func stopScan() {
    scanTask?.cancel()
    scanTask = nil
    transport.stopScan()
    isScanning = false
    if !isConnected && !isConnecting {
      linkStatus = adapters.isEmpty ? .notConnected : .ready
    }
  }

  // MARK: - Connecting

  func connect(_ adapter: OBD2Adapter) {
    beginConnect(identifier: adapter.id, name: adapter.name)
  }

  func reconnectLastAdapter() {
    guard let identifier = lastPeripheralIdentifier else { return }
    beginConnect(identifier: identifier, name: lastAdapterName ?? AppLocalization.string("Last adapter"))
  }

  private func beginConnect(identifier: UUID, name: String) {
    guard !isConnecting, !isConnected else { return }
    stopScan()
    isConnecting = true
    errorMessage = nil
    linkStatus = .connecting(name)

    Task { @MainActor [weak self] in
      guard let self else { return }
      do {
        try await self.transport.connect(to: identifier)
        try await self.client.initialize()

        self.adapterName = name
        self.isConnected = true
        self.isConnecting = false
        self.linkStatus = .connected
        self.lastPeripheralIdentifier = identifier
        self.lastAdapterName = name
        self.defaults.set(identifier.uuidString, forKey: Self.lastPeripheralKey)
        self.defaults.set(name, forKey: Self.lastAdapterNameKey)
        self.errorMessage = nil
        self.updatedAt = Date()
        self.startPolling()
      } catch {
        self.finishWithError(error)
      }
    }
  }

  func disconnect() {
    pollTask?.cancel()
    pollTask = nil
    transport.disconnect()
    isConnected = false
    isConnecting = false
    adapterName = nil
    clearTelemetry()
    linkStatus = lastPeripheralIdentifier == nil ? .notConnected : .disconnected
  }

  private func finishWithError(_ error: Error) {
    pollTask?.cancel()
    pollTask = nil
    transport.disconnect()
    isConnecting = false
    isConnected = false
    adapterName = nil
    linkStatus = .notConnected
    errorMessage = AppLocalization.errorText(error)
  }

  private func handleLinkLoss() {
    guard isConnected else { return }
    pollTask?.cancel()
    pollTask = nil
    isConnected = false
    adapterName = nil
    linkStatus = .connectionLost
    errorMessage = AppLocalization.errorText(Elm327Error.notConnected)
  }

  private func clearTelemetry() {
    speedKmh = nil
    rpm = nil
    fuelPercent = nil
    coolantC = nil
    voltage = nil
    batterySocPercent = nil
    dtcs = []
    hasReadDTCs = false
    updatedAt = nil
  }

  // MARK: - Live gauges

  private func startPolling() {
    pollTask?.cancel()
    pollTask = Task { @MainActor [weak self] in
      guard let self else { return }
      var tick = 0
      while !Task.isCancelled && self.isConnected {
        await self.readGauges(tick: tick)
        tick += 1
        do {
          try await Task.sleep(for: .seconds(1))
        } catch {
          return
        }
      }
    }
  }

  private func readGauges(tick: Int) async {
    guard isConnected else { return }

    let speed = await read { try await client.speedKmh() }
    speedKmh = speed
    let engineRPM = await read { try await client.rpm() }
    rpm = engineRPM

    if tick == 0 || tick % 5 == 0 {
      let coolant = await read { try await client.coolantC() }
      coolantC = coolant
      let fuel = await read { try await client.fuelPercent() }
      fuelPercent = fuel
      let soc = await read { try await client.batterySocPercent() }
      batterySocPercent = soc
    }
    if tick == 0 || tick % 10 == 0 {
      let volts = await read { try await client.voltage() }
      voltage = volts
    }

    if isConnected {
      updatedAt = Date()
    }
    sendTelemetryIfDue()
  }

  /// Fire-and-forget telemetry sync. The HTTP request runs in its own task so a slow or unreachable
  /// backend can never delay the gauge poll. Failures are ignored; a `404` means the server has no
  /// vehicle profile, so sending stops until the app restarts or a profile is saved.
  private func sendTelemetryIfDue() {
    guard isConnected, !serverProfileNotConfigured, !isSendingTelemetry else { return }
    guard let batterySocPercent else { return }

    let sample = OBD2Telemetry(
      socPercent: batterySocPercent,
      speedKmh: speedKmh,
      rpm: rpm,
      voltage: voltage
    )
    guard telemetryThrottle.shouldSend(socPercent: batterySocPercent, at: Date()) else { return }

    isSendingTelemetry = true
    Task { @MainActor [weak self] in
      guard let self else { return }
      defer { self.isSendingTelemetry = false }
      guard let client = AppState.shared.settings.client else { return }

      do {
        if let profile = try await client.applyTelemetry(sample) {
          self.serverProfileNotConfigured = false
          self.lastTelemetrySyncAt = Date()
          await AppState.shared.telemetryDidUpdate(profile)
        } else {
          self.serverProfileNotConfigured = true
          self.lastTelemetrySyncAt = nil
        }
      } catch {
        // Fire-and-forget: the next throttled tick tries again without surfacing a gauge error.
      }
    }
  }

  /// A profile was saved, so a previous `404` is no longer authoritative. Resetting the throttle
  /// lets the next state-of-charge sample sync immediately instead of waiting for the interval.
  func vehicleProfileWasSaved() {
    serverProfileNotConfigured = false
    lastTelemetrySyncAt = nil
    telemetryThrottle = TelemetryThrottle()
  }

  /// Reads one gauge. `NO DATA`/`?` mean the vehicle does not expose that PID, which is not an
  /// error; every other failure is surfaced and a dropped link stops the poll.
  private func read(_ operation: () async throws -> Double) async -> Double? {
    do {
      return try await operation()
    } catch let error as Elm327Error {
      switch error {
      case .noData, .unsupportedCommand:
        return nil
      case .notConnected:
        handleLinkLoss()
        return nil
      default:
        record(error)
        return nil
      }
    } catch {
      record(error)
      return nil
    }
  }

  private func record(_ error: Error) {
    let message = AppLocalization.errorText(error)
    if errorMessage != message {
      errorMessage = message
    }
  }

  /// Clears the last error (already localized) when the app language changes.
  func localizationDidChange() {
    errorMessage = nil
  }

  // MARK: - Diagnostics

  /// Reads mode `03`. Called from the screen's button; it queues behind the gauge poll.
  func refreshDTCs() async {
    guard isConnected, !isReadingDTCs else { return }
    isReadingDTCs = true
    defer { isReadingDTCs = false }

    do {
      dtcs = try await client.storedDTCs()
      hasReadDTCs = true
      updatedAt = Date()
    } catch let error as Elm327Error {
      switch error {
      case .noData, .unsupportedCommand:
        dtcs = []
        hasReadDTCs = true
        errorMessage = AppLocalization.string("This vehicle does not report stored trouble codes.")
      case .notConnected:
        handleLinkLoss()
      default:
        record(error)
      }
    } catch {
      record(error)
    }
  }
}
