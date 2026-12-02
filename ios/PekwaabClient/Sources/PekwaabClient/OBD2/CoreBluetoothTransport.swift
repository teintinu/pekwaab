#if canImport(CoreBluetooth)
import CoreBluetooth
import Foundation
import os

/// `NSLock.lock()` is unavailable from async contexts. This tiny unfair lock keeps the delegate and
/// continuation bridge readable without wrapping every critical section in a closure; it is never
/// held across an `await`.
private final class OBD2Lock: @unchecked Sendable {
  private let pointer: UnsafeMutablePointer<os_unfair_lock>

  init() {
    pointer = UnsafeMutablePointer<os_unfair_lock>.allocate(capacity: 1)
    pointer.initialize(to: os_unfair_lock())
  }

  deinit {
    pointer.deinitialize(count: 1)
    pointer.deallocate()
  }

  func lock() {
    os_unfair_lock_lock(pointer)
  }

  func unlock() {
    os_unfair_lock_unlock(pointer)
  }
}


/// CoreBluetooth transport for Bluetooth LE ELM327-compatible adapters.
///
/// Scans for adapters whose name contains `ELM327`, `OBD` or `V-Link` (or that advertise the
/// vendor `FFE0` service), connects, discovers the `FFE0`/`FFE1` UART pair with the `FFF0`/`FFF1`
/// fallback, enables notifications and writes commands with response. Delegate callbacks arrive on
/// a private serial queue and are bridged into `async`/`await` with checked continuations.
///
/// A classic Bluetooth (SPP/RFCOMM) ELM327 cannot be opened by CoreBluetooth; see the iOS README.
public final class CoreBluetoothTransport: NSObject, OBD2Transport, @unchecked Sendable {
  private static let serviceUUIDString = "FFE0"
  private static let fallbackServiceUUIDString = "FFF0"
  private static let characteristicUUIDString = "FFE1"
  private static let fallbackCharacteristicUUIDString = "FFF1"
  private static let nameHints = ["ELM327", "OBD", "V-LINK", "VLINK", "OBDII", "OBD2"]
  private static let maxResponseBytes = 8 * 1024

  /// Computed so no non-Sendable `CBUUID` is shared as global state.
  private static var serviceUUID: CBUUID { CBUUID(string: serviceUUIDString) }
  private static var fallbackServiceUUID: CBUUID { CBUUID(string: fallbackServiceUUIDString) }
  private static var characteristicUUID: CBUUID { CBUUID(string: characteristicUUIDString) }
  private static var fallbackCharacteristicUUID: CBUUID {
    CBUUID(string: fallbackCharacteristicUUIDString)
  }

  private struct AdapterWaiter {
    let identifier: UUID?
    let continuation: CheckedContinuation<OBD2Adapter, Error>
  }

  private struct PendingCommand {
    let token: UUID
    let continuation: CheckedContinuation<String, Error>
    var buffer: Data
  }

  private let queue = DispatchQueue(label: "app.pekwaab.obd2.bluetooth")
  private let lock = OBD2Lock()

  // Central / scan state
  private var central: CBCentralManager?
  private var centralState: CBManagerState = .unknown
  private var readyWaiters: [UUID: CheckedContinuation<Void, Error>] = [:]
  private var adapters: [UUID: OBD2Adapter] = [:]
  private var peripherals: [UUID: CBPeripheral] = [:]
  private var adapterWaiters: [UUID: AdapterWaiter] = [:]
  private var adapterContinuation: AsyncStream<[OBD2Adapter]>.Continuation?
  private var adapterStreamGeneration = 0
  private var isScanning = false

  // Connection state
  private var targetPeripheral: CBPeripheral?
  private var writeCharacteristic: CBCharacteristic?
  private var writeType: CBCharacteristicWriteType = .withResponse
  private var isReady = false
  private var connectContinuation: CheckedContinuation<Void, Error>?
  private var connectTimeoutTask: Task<Void, Never>?

  // Command state
  private var pendingCommand: PendingCommand?
  private var cancelledCommands: Set<UUID> = []

  public override init() {
    super.init()
  }

  // MARK: - Scanning

  /// Starts an unfiltered scan; the delegate keeps only ELM327/OBD/V-Link names and FFE0 advertisers.
  ///
  /// Awaiting this method only waits for Bluetooth to become available. Discovered adapters are
  /// published through ``adapterStream()``.
  public func startScan() async throws {
    let central = try await poweredCentral()
    lock.lock()
    if isScanning {
      lock.unlock()
      return
    }
    isScanning = true
    adapters.removeAll()
    lock.unlock()

    emitAdapters()
    central.scanForPeripherals(withServices: nil, options: nil)
  }

  /// Stops scanning and ends the current ``adapterStream()``.
  public func stopScan() {
    lock.lock()
    let central = self.central
    isScanning = false
    let continuation = adapterContinuation
    adapterContinuation = nil
    adapterStreamGeneration += 1
    lock.unlock()

    central?.stopScan()
    continuation?.finish()
  }

  /// Adapter updates while scanning. The current list is yielded immediately and the newest list
  /// is buffered when the consumer is slow.
  public func adapterStream() -> AsyncStream<[OBD2Adapter]> {
    AsyncStream(bufferingPolicy: .bufferingNewest(1)) { continuation in
      self.lock.lock()
      self.adapterStreamGeneration += 1
      let generation = self.adapterStreamGeneration
      self.adapterContinuation = continuation
      let current = self.sortedAdaptersLocked()
      self.lock.unlock()

      continuation.yield(current)
      continuation.onTermination = { [weak self] _ in
        guard let self else { return }
        self.lock.lock()
        if self.adapterStreamGeneration == generation {
          self.adapterContinuation = nil
          self.adapterStreamGeneration += 1
        }
        self.lock.unlock()
      }
    }
  }

  // MARK: - Connecting

  /// Connects to the first discovered adapter (strongest signal), scanning when necessary.
  public func connect() async throws {
    let central = try await poweredCentral()

    lock.lock()
    let known = bestAdapterLocked()
    lock.unlock()

    var adapter = known
    if adapter == nil {
      try await startScan()
      adapter = try await waitForAdapter(identifier: nil)
    }
    guard let adapter else {
      throw Elm327Error.noAdapterFound
    }

    stopScan()
    try await connectToPeripheral(identifier: adapter.id, central: central)
  }

  /// Connects to a specific adapter, including one remembered from a previous launch.
  ///
  /// The system can retrieve a known peripheral UUID without scanning; a scan is only started when
  /// that fails (for example after the adapter was paired with another phone).
  public func connect(to identifier: UUID) async throws {
    let central = try await poweredCentral()

    lock.lock()
    var peripheral = peripherals[identifier]
    lock.unlock()

    if peripheral == nil {
      peripheral = central.retrievePeripherals(withIdentifiers: [identifier]).first
    }

    if peripheral == nil {
      try await startScan()
      _ = try await waitForAdapter(identifier: identifier)
      stopScan()
      lock.lock()
      peripheral = peripherals[identifier]
      lock.unlock()
    } else {
      stopScan()
    }

    guard let peripheral else {
      throw Elm327Error.noAdapterFound
    }
    try await performConnect(peripheral, central: central)
  }

  private func connectToPeripheral(identifier: UUID, central: CBCentralManager) async throws {
    lock.lock()
    var peripheral = peripherals[identifier]
    lock.unlock()

    if peripheral == nil {
      peripheral = central.retrievePeripherals(withIdentifiers: [identifier]).first
    }
    guard let peripheral else {
      throw Elm327Error.noAdapterFound
    }
    try await performConnect(peripheral, central: central)
  }

  private func performConnect(_ peripheral: CBPeripheral, central: CBCentralManager) async throws {
    lock.lock()
    guard connectContinuation == nil else {
      lock.unlock()
      throw Elm327Error.transport("Another adapter connection is already in progress.")
    }
    targetPeripheral = peripheral
    writeCharacteristic = nil
    isReady = false
    lock.unlock()

    peripheral.delegate = self

    try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<Void, Error>) in
      lock.lock()
      connectContinuation = continuation
      connectTimeoutTask?.cancel()
      connectTimeoutTask = Task { [weak self] in
        try? await Task.sleep(for: .seconds(15))
        self?.connectTimedOut()
      }
      lock.unlock()

      central.connect(peripheral, options: nil)
    }
  }

  /// Closes the link. The last peripheral identifier is kept by the caller for a reconnect.
  public func disconnect() {
    lock.lock()
    let central = self.central
    let peripheral = targetPeripheral
    let pending = pendingCommand
    pendingCommand = nil
    let connect = connectContinuation
    connectContinuation = nil
    let timeout = connectTimeoutTask
    connectTimeoutTask = nil
    targetPeripheral = nil
    writeCharacteristic = nil
    isReady = false
    lock.unlock()

    timeout?.cancel()
    if let peripheral, let central {
      central.cancelPeripheralConnection(peripheral)
    }
    pending?.continuation.resume(throwing: Elm327Error.notConnected)
    connect?.resume(throwing: Elm327Error.notConnected)
    stopScan()
  }

  // MARK: - Commands

  /// Writes `text` + `\r` with response and resolves when the adapter's `>` prompt arrives.
  public func command(_ text: String) async throws -> String {
    try Task.checkCancellation()
    let token = UUID()
    defer {
      lock.lock()
      cancelledCommands.remove(token)
      lock.unlock()
    }

    return try await withTaskCancellationHandler {
      try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<String, Error>) in
        lock.lock()
        if cancelledCommands.remove(token) != nil {
          lock.unlock()
          continuation.resume(throwing: CancellationError())
          return
        }
        guard isReady, let peripheral = targetPeripheral, let characteristic = writeCharacteristic else {
          lock.unlock()
          continuation.resume(throwing: Elm327Error.notConnected)
          return
        }
        guard pendingCommand == nil else {
          lock.unlock()
          continuation.resume(throwing: Elm327Error.transport("A command is already in flight."))
          return
        }

        pendingCommand = PendingCommand(token: token, continuation: continuation, buffer: Data())
        let writeType = self.writeType
        lock.unlock()

        peripheral.writeValue(Data((text + "\r").utf8), for: characteristic, type: writeType)

        Task { [weak self] in
          try? await Task.sleep(for: .seconds(10))
          self?.finishCommand(token, with: .failure(.timeout))
        }
      }
    } onCancel: {
      self.cancelCommand(token)
    }
  }

  // MARK: - Bluetooth plumbing

  private func poweredCentral() async throws -> CBCentralManager {
    let central = ensureCentral()
    try await awaitBluetoothReady()
    return central
  }

  private func ensureCentral() -> CBCentralManager {
    lock.lock()
    defer { lock.unlock() }
    if let central {
      return central
    }
    let manager = CBCentralManager(
      delegate: self,
      queue: queue,
      options: [CBCentralManagerOptionShowPowerAlertKey: true]
    )
    central = manager
    return manager
  }

  private func awaitBluetoothReady() async throws {
    let token = UUID()
    try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<Void, Error>) in
      lock.lock()
      if centralState == .poweredOn {
        lock.unlock()
        continuation.resume()
        return
      }
      if let error = Self.unavailableError(for: centralState) {
        lock.unlock()
        continuation.resume(throwing: error)
        return
      }
      readyWaiters[token] = continuation
      lock.unlock()

      Task { [weak self] in
        try? await Task.sleep(for: .seconds(10))
        self?.timeoutReadyWaiter(token)
      }
    }
  }

  private func timeoutReadyWaiter(_ token: UUID) {
    lock.lock()
    let waiter = readyWaiters.removeValue(forKey: token)
    lock.unlock()
    waiter?.resume(
      throwing: Elm327Error.bluetoothUnavailable("Bluetooth did not become ready in time.")
    )
  }

  private func waitForAdapter(identifier: UUID?) async throws -> OBD2Adapter {
    let token = UUID()
    return try await withCheckedThrowingContinuation {
      (continuation: CheckedContinuation<OBD2Adapter, Error>) in
      lock.lock()
      if let identifier {
        if let adapter = adapterLocked(identifier) {
          lock.unlock()
          continuation.resume(returning: adapter)
          return
        }
      } else if let best = bestAdapterLocked() {
        lock.unlock()
        continuation.resume(returning: best)
        return
      }
      adapterWaiters[token] = AdapterWaiter(identifier: identifier, continuation: continuation)
      lock.unlock()

      Task { [weak self] in
        try? await Task.sleep(for: .seconds(15))
        self?.timeoutAdapterWaiter(token)
      }
    }
  }

  private func timeoutAdapterWaiter(_ token: UUID) {
    lock.lock()
    let waiter = adapterWaiters.removeValue(forKey: token)
    lock.unlock()
    waiter?.continuation.resume(throwing: Elm327Error.noAdapterFound)
  }

  private func adapterLocked(_ identifier: UUID) -> OBD2Adapter? {
    if let adapter = adapters[identifier] {
      return adapter
    }
    guard let peripheral = peripherals[identifier] else {
      return nil
    }
    return OBD2Adapter(
      id: identifier,
      name: peripheral.name ?? "OBD-II adapter",
      rssi: nil
    )
  }

  private func bestAdapterLocked() -> OBD2Adapter? {
    adapters.values.max { lhs, rhs in
      (lhs.rssi ?? -1_000) < (rhs.rssi ?? -1_000)
    }
  }

  private func isTarget(_ peripheral: CBPeripheral) -> Bool {
    lock.lock()
    defer { lock.unlock() }
    return targetPeripheral?.identifier == peripheral.identifier
  }

  private func sortedAdaptersLocked() -> [OBD2Adapter] {
    adapters.values.sorted { lhs, rhs in
      let order = lhs.name.localizedCaseInsensitiveCompare(rhs.name)
      if order != .orderedSame {
        return order == .orderedAscending
      }
      return lhs.id.uuidString < rhs.id.uuidString
    }
  }

  private func emitAdapters() {
    lock.lock()
    let continuation = adapterContinuation
    let list = sortedAdaptersLocked()
    lock.unlock()
    continuation?.yield(list)
  }

  private func finishCommand(_ token: UUID, with result: Result<String, Elm327Error>) {
    lock.lock()
    guard let pending = pendingCommand, pending.token == token else {
      lock.unlock()
      return
    }
    pendingCommand = nil
    lock.unlock()

    switch result {
    case .success(let text):
      pending.continuation.resume(returning: text)
    case .failure(let error):
      pending.continuation.resume(throwing: error)
    }
  }

  private func cancelCommand(_ token: UUID) {
    lock.lock()
    if let pending = pendingCommand, pending.token == token {
      pendingCommand = nil
      lock.unlock()
      pending.continuation.resume(throwing: CancellationError())
    } else {
      cancelledCommands.insert(token)
      lock.unlock()
    }
  }

  private func completePending(_ error: Elm327Error) {
    lock.lock()
    let pending = pendingCommand
    pendingCommand = nil
    lock.unlock()
    pending?.continuation.resume(throwing: error)
  }

  private func connectTimedOut() {
    lock.lock()
    let continuation = connectContinuation
    connectContinuation = nil
    let timeout = connectTimeoutTask
    connectTimeoutTask = nil
    let peripheral = targetPeripheral
    let central = self.central
    targetPeripheral = nil
    writeCharacteristic = nil
    isReady = false
    lock.unlock()

    timeout?.cancel()
    if let peripheral, let central {
      central.cancelPeripheralConnection(peripheral)
    }
    continuation?.resume(throwing: Elm327Error.timeout)
  }

  private func finishConnect(_ result: Result<Void, Elm327Error>) {
    lock.lock()
    let continuation = connectContinuation
    connectContinuation = nil
    let timeout = connectTimeoutTask
    connectTimeoutTask = nil
    if case .success = result {
      isReady = true
    } else {
      isReady = false
    }
    lock.unlock()

    timeout?.cancel()
    guard let continuation else {
      return
    }
    switch result {
    case .success:
      continuation.resume()
    case .failure(let error):
      continuation.resume(throwing: error)
    }
  }

  private func failConnect(_ error: Elm327Error) {
    lock.lock()
    let peripheral = targetPeripheral
    let central = self.central
    lock.unlock()

    finishConnect(.failure(error))
    if let peripheral, let central {
      central.cancelPeripheralConnection(peripheral)
    }
  }

  private static func unavailableError(for state: CBManagerState) -> Elm327Error? {
    switch state {
    case .poweredOff:
      return .bluetoothUnavailable(
        "Bluetooth is off. Turn it on in Control Center or Settings, then try again."
      )
    case .unauthorized:
      return .bluetoothUnavailable(
        "Bluetooth access is denied. Allow it for Pekwaab in iOS Settings."
      )
    case .unsupported:
      return .bluetoothUnavailable("This device does not support Bluetooth LE.")
    default:
      return nil
    }
  }
}

// MARK: - CBCentralManagerDelegate

extension CoreBluetoothTransport: CBCentralManagerDelegate {
  public func centralManagerDidUpdateState(_ central: CBCentralManager) {
    let state = central.state

    lock.lock()
    centralState = state
    var waiters: [CheckedContinuation<Void, Error>] = []
    switch state {
    case .poweredOn, .poweredOff, .unauthorized, .unsupported:
      waiters = Array(readyWaiters.values)
      readyWaiters.removeAll()
    default:
      break
    }
    lock.unlock()

    if state == .poweredOn {
      for waiter in waiters {
        waiter.resume()
      }
      return
    }

    guard let error = Self.unavailableError(for: state) else {
      return
    }
    for waiter in waiters {
      waiter.resume(throwing: error)
    }
    completePending(error)
    failConnect(error)
  }

  public func centralManager(
    _ central: CBCentralManager,
    didDiscover peripheral: CBPeripheral,
    advertisementData: [String: Any],
    rssi RSSI: NSNumber
  ) {
    let name =
      peripheral.name
      ?? (advertisementData[CBAdvertisementDataLocalNameKey] as? String)
      ?? "OBD-II adapter"
    let advertised = advertisementData[CBAdvertisementDataServiceUUIDsKey] as? [CBUUID] ?? []
    let matchesService = advertised.contains {
      $0 == Self.serviceUUID || $0 == Self.fallbackServiceUUID
    }
    let matchesName = Self.nameHints.contains { name.localizedCaseInsensitiveContains($0) }
    let candidate = OBD2Adapter(id: peripheral.identifier, name: name, rssi: RSSI.intValue)

    var resumed: [(CheckedContinuation<OBD2Adapter, Error>, OBD2Adapter)] = []
    var emit = false
    lock.lock()
    peripherals[peripheral.identifier] = peripheral
    if matchesService || matchesName {
      adapters[peripheral.identifier] = candidate
      emit = true
    }

    var matchedTokens: [UUID] = []
    for (token, waiter) in adapterWaiters {
      if let identifier = waiter.identifier {
        if identifier == peripheral.identifier {
          matchedTokens.append(token)
        }
      } else if matchesService || matchesName {
        matchedTokens.append(token)
      }
    }
    for token in matchedTokens {
      if let waiter = adapterWaiters.removeValue(forKey: token) {
        resumed.append((waiter.continuation, candidate))
      }
    }
    lock.unlock()

    if emit {
      emitAdapters()
    }
    for (continuation, adapter) in resumed {
      continuation.resume(returning: adapter)
    }
  }

  public func centralManager(_ central: CBCentralManager, didConnect peripheral: CBPeripheral) {
    lock.lock()
    let isOurTarget = targetPeripheral?.identifier == peripheral.identifier
    lock.unlock()

    guard isOurTarget else {
      central.cancelPeripheralConnection(peripheral)
      return
    }
    peripheral.discoverServices([Self.serviceUUID, Self.fallbackServiceUUID])
  }

  public func centralManager(
    _ central: CBCentralManager,
    didFailToConnect peripheral: CBPeripheral,
    error: (any Error)?
  ) {
    guard isTarget(peripheral) else {
      return
    }
    failConnect(.transport(error?.localizedDescription ?? "The adapter refused the connection."))
  }

  public func centralManager(
    _ central: CBCentralManager,
    didDisconnectPeripheral peripheral: CBPeripheral,
    error: (any Error)?
  ) {
    lock.lock()
    let wasTarget = targetPeripheral?.identifier == peripheral.identifier
    if wasTarget {
      targetPeripheral = nil
      writeCharacteristic = nil
      isReady = false
    }
    lock.unlock()

    guard wasTarget else {
      return
    }
    completePending(.notConnected)
    finishConnect(.failure(error.map { .transport($0.localizedDescription) } ?? .notConnected))
  }
}

// MARK: - CBPeripheralDelegate

extension CoreBluetoothTransport: CBPeripheralDelegate {
  public func peripheral(_ peripheral: CBPeripheral, didDiscoverServices error: (any Error)?) {
    guard isTarget(peripheral) else {
      return
    }
    if let error {
      failConnect(.transport(error.localizedDescription))
      return
    }
    let services = peripheral.services ?? []
    let service =
      services.first { $0.uuid == Self.serviceUUID }
      ?? services.first { $0.uuid == Self.fallbackServiceUUID }

    guard let service else {
      failConnect(
        .malformed("The adapter does not expose the FFE0 or FFF0 Bluetooth LE service.")
      )
      return
    }
    peripheral.discoverCharacteristics(
      [Self.characteristicUUID, Self.fallbackCharacteristicUUID],
      for: service
    )
  }

  public func peripheral(
    _ peripheral: CBPeripheral,
    didDiscoverCharacteristicsFor service: CBService,
    error: (any Error)?
  ) {
    guard isTarget(peripheral) else {
      return
    }
    if let error {
      failConnect(.transport(error.localizedDescription))
      return
    }

    let characteristics = service.characteristics ?? []
    let preferred = [Self.characteristicUUID, Self.fallbackCharacteristicUUID]

    let notify =
      characteristics.first {
        preferred.contains($0.uuid)
          && ($0.properties.contains(.notify) || $0.properties.contains(.indicate))
      }
      ?? characteristics.first {
        $0.properties.contains(.notify) || $0.properties.contains(.indicate)
      }
    let write =
      characteristics.first {
        preferred.contains($0.uuid)
          && ($0.properties.contains(.write) || $0.properties.contains(.writeWithoutResponse))
      }
      ?? characteristics.first {
        $0.properties.contains(.write) || $0.properties.contains(.writeWithoutResponse)
      }

    guard let notify, let write else {
      failConnect(
        .malformed("The adapter does not expose a notify/write characteristic (FFE1/FFF1).")
      )
      return
    }

    lock.lock()
    writeCharacteristic = write
    writeType = write.properties.contains(.write) ? .withResponse : .withoutResponse
    lock.unlock()

    peripheral.setNotifyValue(true, for: notify)
  }

  public func peripheral(
    _ peripheral: CBPeripheral,
    didUpdateNotificationStateFor characteristic: CBCharacteristic,
    error: (any Error)?
  ) {
    guard isTarget(peripheral) else {
      return
    }
    if let error {
      failConnect(.transport(error.localizedDescription))
      return
    }
    guard characteristic.isNotifying else {
      failConnect(.malformed("The adapter did not enable notifications."))
      return
    }
    finishConnect(.success(()))
  }

  public func peripheral(
    _ peripheral: CBPeripheral,
    didWriteValueFor characteristic: CBCharacteristic,
    error: (any Error)?
  ) {
    guard isTarget(peripheral) else {
      return
    }
    if let error {
      completePending(.transport(error.localizedDescription))
    }
  }

  public func peripheral(
    _ peripheral: CBPeripheral,
    didUpdateValueFor characteristic: CBCharacteristic,
    error: (any Error)?
  ) {
    guard isTarget(peripheral) else {
      return
    }
    if let error {
      completePending(.transport(error.localizedDescription))
      return
    }
    guard let data = characteristic.value, !data.isEmpty else {
      return
    }

    lock.lock()
    guard var pending = pendingCommand else {
      lock.unlock()
      return
    }
    pending.buffer.append(data)

    if pending.buffer.contains(0x3E) {
      pendingCommand = nil
      lock.unlock()
      pending.continuation.resume(returning: String(decoding: pending.buffer, as: UTF8.self))
    } else if pending.buffer.count > Self.maxResponseBytes {
      pendingCommand = nil
      lock.unlock()
      pending.continuation.resume(
        throwing: Elm327Error.malformed("The adapter response exceeded \(Self.maxResponseBytes) bytes.")
      )
    } else {
      pendingCommand = pending
      lock.unlock()
    }
  }
}
#endif
