import Foundation

// MARK: - Cached payloads

/// A JSON payload plus the moment it was stored.
///
/// Persisting the timestamp is what lets the UI say "cached at 12:34" instead of pretending that
/// offline data is live.
public struct Cached<Value: Codable & Sendable>: Codable, Sendable {
  public let value: Value
  public let savedAtMs: Int64

  public init(value: Value, savedAt: Date = Date()) {
    self.value = value
    self.savedAtMs = Int64(savedAt.timeIntervalSince1970 * 1000)
  }

  public var savedAt: Date {
    Date(timeIntervalSince1970: Double(savedAtMs) / 1000)
  }
}

// MARK: - Durable JSON store

/// Small actor-owned JSON store in Application Support.
///
/// Files are written atomically. A missing or unreadable file decodes to `nil`: an offline cache
/// is an optimisation, never the source of truth.
public actor OfflineStore {
  public let directory: URL
  private let fileManager = FileManager.default

  public init(directory: URL) {
    self.directory = directory
  }

  /// Default cache directory: `Application Support/Pekwaab`.
  public static func applicationSupportDirectory(appName: String = "Pekwaab") -> URL? {
    guard let base = FileManager.default.urls(
      for: .applicationSupportDirectory,
      in: .userDomainMask
    ).first else {
      return nil
    }
    return base.appendingPathComponent(appName, isDirectory: true)
  }

  public func load<Value: Codable & Sendable>(
    _ type: Value.Type,
    from fileName: String
  ) -> Value? {
    let url = directory.appendingPathComponent(fileName, isDirectory: false)
    guard let data = try? Data(contentsOf: url) else {
      return nil
    }
    return try? JSONDecoder().decode(Value.self, from: data)
  }

  public func save<Value: Codable & Sendable>(
    _ value: Value,
    as fileName: String
  ) throws {
    try fileManager.createDirectory(at: directory, withIntermediateDirectories: true)
    let data = try JSONEncoder().encode(value)
    try data.write(
      to: directory.appendingPathComponent(fileName, isDirectory: false),
      options: .atomic
    )
  }

  public func remove(_ fileName: String) {
    try? fileManager.removeItem(at: directory.appendingPathComponent(fileName, isDirectory: false))
  }
}

// MARK: - Offline hazard report queue

/// A hazard report that has not been accepted by the backend yet.
///
/// The same `idempotencyKey` is reused on every retry and sent as the `Idempotency-Key` header.
public struct PendingHazardReport: Codable, Equatable, Identifiable, Sendable {
  /// Domain rule (`SyncOfflineHazards`): reports at this many failed uploads stop retrying
  /// automatically. The UI must offer a manual retry or discard.
  public static let maxUploadAttempts = 5

  public let idempotencyKey: String
  public let kind: HazardKind
  public let lat: Double
  public let lon: Double
  public let altitudeM: Double?
  public let createdAtMs: Int64
  public var attempts: Int
  public var lastAttemptAtMs: Int64?
  public var lastError: String?

  public var id: String { idempotencyKey }

  public init(
    idempotencyKey: String,
    kind: HazardKind,
    lat: Double,
    lon: Double,
    altitudeM: Double? = nil,
    createdAtMs: Int64 = Int64(Date().timeIntervalSince1970 * 1000),
    attempts: Int = 0,
    lastAttemptAtMs: Int64? = nil,
    lastError: String? = nil
  ) {
    self.idempotencyKey = idempotencyKey
    self.kind = kind
    self.lat = lat
    self.lon = lon
    self.altitudeM = altitudeM
    self.createdAtMs = createdAtMs
    self.attempts = attempts
    self.lastAttemptAtMs = lastAttemptAtMs
    self.lastError = lastError
  }

  public var createdAt: Date {
    Date(timeIntervalSince1970: Double(createdAtMs) / 1000)
  }

  public func reportRequest() -> HazardReportRequest {
    // The report timestamp is the capture time; the server defaults it from its own clock when
    // absent, but keeping the capture time makes replay deterministic.
    HazardReportRequest(
      kind: kind,
      lat: lat,
      lon: lon,
      altitudeM: altitudeM,
      timestampMs: createdAtMs
    )
  }

  public var isExhausted: Bool {
    attempts >= Self.maxUploadAttempts
  }

  /// Exponential backoff: 5 s, 10 s, 20 s, 40 s, 80 s, 160 s, then capped at 5 minutes.
  public static func retryDelayMs(attempts: Int) -> Int64 {
    let exponent = max(0, attempts - 1)
    let delay = 5_000.0 * pow(2.0, Double(exponent))
    return Int64(min(delay, 300_000.0))
  }

  /// Whether the report may be retried automatically at `nowMs`.
  ///
  /// Exhausted reports stay queued but are skipped until the user retries them manually.
  public func isDue(at nowMs: Int64) -> Bool {
    guard !isExhausted else {
      return false
    }
    guard let lastAttemptAtMs else {
      return true
    }
    return nowMs >= lastAttemptAtMs + Self.retryDelayMs(attempts: attempts)
  }
}

/// Durable FIFO queue for reports created while the backend is unreachable.
public actor HazardReportQueue {
  private let store: OfflineStore?
  private let fileName: String
  private var entries: [PendingHazardReport] = []
  private var hasLoaded = false

  public init(store: OfflineStore? = nil, fileName: String = "pending-hazard-reports.json") {
    self.store = store
    self.fileName = fileName
  }

  public func pending() async -> [PendingHazardReport] {
    await ensureLoaded()
    return entries.sorted { ($0.createdAtMs, $0.idempotencyKey) < ($1.createdAtMs, $1.idempotencyKey) }
  }

  public func pendingCount() async -> Int {
    await ensureLoaded()
    return entries.count
  }

  /// Entries whose backoff has elapsed, oldest capture first.
  public func due(at nowMs: Int64) async -> [PendingHazardReport] {
    await ensureLoaded()
    return entries
      .filter { $0.isDue(at: nowMs) }
      .sorted { ($0.createdAtMs, $0.idempotencyKey) < ($1.createdAtMs, $1.idempotencyKey) }
  }

  /// Reports that reached `MAX_UPLOAD_ATTEMPTS`; they are kept for a manual retry or discard.
  public func exhausted() async -> [PendingHazardReport] {
    await ensureLoaded()
    return entries
      .filter { $0.isExhausted }
      .sorted { ($0.createdAtMs, $0.idempotencyKey) < ($1.createdAtMs, $1.idempotencyKey) }
  }

  @discardableResult
  public func enqueue(
    _ report: HazardReportRequest,
    idempotencyKey: String = UUID().uuidString,
    createdAtMs: Int64 = Int64(Date().timeIntervalSince1970 * 1000)
  ) async throws -> PendingHazardReport {
    await ensureLoaded()
    let entry = PendingHazardReport(
      idempotencyKey: idempotencyKey,
      kind: report.kind,
      lat: report.lat,
      lon: report.lon,
      altitudeM: report.altitudeM,
      createdAtMs: createdAtMs
    )
    entries.append(entry)
    try await persist()
    return entry
  }

  /// Removes an entry after the backend accepted it, or after a permanent (4xx) rejection.
  public func remove(_ idempotencyKey: String) async throws {
    await ensureLoaded()
    entries.removeAll { $0.idempotencyKey == idempotencyKey }
    try await persist()
  }

  /// Manual retry: clears the attempt budget for one entry.
  public func resetAttempts(_ idempotencyKey: String) async throws {
    await ensureLoaded()
    guard let index = entries.firstIndex(where: { $0.idempotencyKey == idempotencyKey }) else {
      return
    }
    entries[index].attempts = 0
    entries[index].lastAttemptAtMs = nil
    entries[index].lastError = nil
    try await persist()
  }

  /// Records a retryable failure and starts the next backoff window.
  public func markFailed(
    _ idempotencyKey: String,
    error: String,
    at nowMs: Int64
  ) async throws {
    await ensureLoaded()
    guard let index = entries.firstIndex(where: { $0.idempotencyKey == idempotencyKey }) else {
      return
    }
    entries[index].attempts += 1
    entries[index].lastAttemptAtMs = nowMs
    entries[index].lastError = error
    try await persist()
  }

  private func ensureLoaded() async {
    guard !hasLoaded else {
      return
    }
    hasLoaded = true
    guard let store else {
      return
    }
    entries = await store.load([PendingHazardReport].self, from: fileName) ?? []
  }

  private func persist() async throws {
    guard let store else {
      return
    }
    try await store.save(entries, as: fileName)
  }
}
