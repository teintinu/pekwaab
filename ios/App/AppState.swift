import Combine
import CoreLocation
import Foundation
import PekwaabClient

/// Coordinates CoreLocation, the API client, the offline cache and the retry queue.
///
/// The energy formula is never duplicated here: the UI only displays what
/// `POST /v1/trips/estimate` returned, and keeps the last persisted answer when offline.
@MainActor
final class AppState: ObservableObject {
  static let shared = AppState()

  struct ConnectionCheck: Equatable, Sendable {
    let succeeded: Bool
    let message: String
  }

  let settings: BackendSettings

  // Trip
  @Published private(set) var isTracking = false
  @Published private(set) var speedKmh: Double = 0
  @Published private(set) var altitudeM: Double?
  @Published private(set) var distanceM: Double = 0
  @Published private(set) var recentPoints: [TripPoint] = []
  @Published private(set) var lastFix: CLLocation?
  @Published private(set) var locationStatus: CLAuthorizationStatus
  @Published private(set) var locationMessage: String?

  // Estimate
  @Published private(set) var estimate: TripEstimate?
  @Published private(set) var estimateUpdatedAt: Date?
  @Published private(set) var estimateIsCached = false
  @Published private(set) var estimateError: String?

  // Vehicle
  @Published private(set) var vehicle: VehicleProfile?
  @Published private(set) var vehicleCachedAt: Date?
  @Published private(set) var vehicleIsCached = false
  @Published private(set) var vehicleError: String?

  // Hazards
  @Published private(set) var hazards: [Hazard] = []
  @Published private(set) var hazardsUpdatedAt: Date?
  @Published private(set) var hazardsIsCached = false
  @Published private(set) var hazardsError: String?
  @Published private(set) var hazardNotice: String?
  @Published private(set) var isRefreshingHazards = false
  @Published private(set) var isReportingHazard = false
  @Published private(set) var votingHazardIDs: Set<String> = []

  // Connectivity and offline queue
  @Published private(set) var isOnline = true
  @Published private(set) var pendingReportCount = 0
  @Published private(set) var exhaustedReportCount = 0
  @Published private(set) var isFlushingReports = false
  @Published private(set) var syncError: String?

  private let tracker: LocationTracker
  private let network: NetworkMonitor
  private let store: OfflineStore?
  private let reportQueue: HazardReportQueue
  private var estimateTask: Task<Void, Never>?
  private var hazardsTask: Task<Void, Never>?
  private var queueTask: Task<Void, Never>?
  private var lastHazardPreload: (coordinate: CLLocationCoordinate2D, at: Date)?

  private enum CacheFile {
    static let vehicle = "vehicle.json"
    static let hazards = "hazards.json"
    static let estimate = "estimate.json"
  }

  private init(settings: BackendSettings = BackendSettings()) {
    let tracker = LocationTracker()
    let network = NetworkMonitor()
    let store = OfflineStore.applicationSupportDirectory().map { OfflineStore(directory: $0) }

    self.settings = settings
    self.tracker = tracker
    self.network = network
    self.store = store
    self.reportQueue = HazardReportQueue(store: store)
    self.locationStatus = tracker.authorizationStatus
    self.isOnline = network.isOnline

    wireTracker()
    wireNetwork()
    Task { [weak self] in
      await self?.bootstrap()
    }
  }

  // MARK: - Bootstrapping

  private func bootstrap() async {
    await restoreCaches()
    await updateQueueCounts()
    startQueueFlushLoop()
    await loadVehicle()
  }

  private func wireTracker() {
    tracker.onUpdate = { [weak self] update in
      self?.apply(update)
    }
    tracker.onAuthorizationChange = { [weak self] status in
      self?.locationStatus = status
    }
    tracker.onError = { [weak self] message in
      self?.locationMessage = message
    }
  }

  private func wireNetwork() {
    network.onChange = { [weak self] online in
      guard let self else { return }
      self.isOnline = online
      if online {
        Task { @MainActor [weak self] in
          await self?.flushPendingReports()
          await self?.refreshHazards()
          await self?.loadVehicle()
        }
      } else {
        // Data fetched earlier is now a cache; the UI labels it instead of pretending it is live.
        if self.estimate != nil {
          self.estimateIsCached = true
        }
        if !self.hazards.isEmpty {
          self.hazardsIsCached = true
        }
        if self.vehicle != nil {
          self.vehicleIsCached = true
        }
      }
    }
  }

  private func restoreCaches() async {
    guard let store else { return }

    if let cached = await store.load(Cached<VehicleProfile>.self, from: CacheFile.vehicle) {
      vehicle = cached.value
      vehicleIsCached = true
      vehicleCachedAt = cached.savedAt
    }
    if let cached = await store.load(Cached<[Hazard]>.self, from: CacheFile.hazards) {
      hazards = cached.value
      hazardsIsCached = true
      hazardsUpdatedAt = cached.savedAt
    }
    if let cached = await store.load(Cached<TripEstimate>.self, from: CacheFile.estimate) {
      estimate = cached.value
      estimateIsCached = true
      estimateUpdatedAt = cached.savedAt
    }
  }

  private func apply(_ update: LocationTracker.Update) {
    speedKmh = update.speedKmh
    altitudeM = update.altitudeM
    distanceM = update.distanceM
    recentPoints = update.recentPoints
    lastFix = update.fix

    if isTracking && shouldPreloadHazards(at: update.fix.coordinate) {
      lastHazardPreload = (update.fix.coordinate, Date())
      Task { [weak self] in
        await self?.refreshHazards()
      }
    }
  }

  private func shouldPreloadHazards(at coordinate: CLLocationCoordinate2D) -> Bool {
    guard let last = lastHazardPreload else { return true }
    if Date().timeIntervalSince(last.at) > 120 {
      return true
    }
    let previous = CLLocation(latitude: last.coordinate.latitude, longitude: last.coordinate.longitude)
    let current = CLLocation(latitude: coordinate.latitude, longitude: coordinate.longitude)
    return current.distance(from: previous) > 1_000
  }

  // MARK: - Tracking

  func startTracking() {
    guard !isTracking else { return }
    isTracking = true
    locationMessage = nil
    estimateError = nil
    speedKmh = 0
    altitudeM = nil
    distanceM = 0
    recentPoints = []
    lastHazardPreload = nil

    // Values from the previous trip stay visible but are labelled cached until fresh data
    // arrives; stale data must never look live.
    if estimate != nil {
      estimateIsCached = true
    }
    if !hazards.isEmpty {
      hazardsIsCached = true
    }

    tracker.start()
    startEstimateLoop()
    startHazardsLoop()
  }

  func stopTracking() {
    guard isTracking else { return }
    isTracking = false
    tracker.stop()
    estimateTask?.cancel()
    estimateTask = nil
    hazardsTask?.cancel()
    hazardsTask = nil
    speedKmh = 0
  }

  func resetTrip() {
    stopTracking()
    distanceM = 0
    speedKmh = 0
    altitudeM = nil
    recentPoints = []
    tracker.reset()
    estimateError = nil
    if estimate != nil {
      estimateIsCached = true
    }
  }

  private func startEstimateLoop() {
    estimateTask?.cancel()
    estimateTask = Task { @MainActor [weak self] in
      while !Task.isCancelled {
        await self?.refreshEstimate()
        do {
          try await Task.sleep(for: .seconds(10))
        } catch {
          return
        }
      }
    }
  }

  private func startHazardsLoop() {
    hazardsTask?.cancel()
    hazardsTask = Task { @MainActor [weak self] in
      while !Task.isCancelled {
        await self?.refreshHazards()
        do {
          try await Task.sleep(for: .seconds(60))
        } catch {
          return
        }
      }
    }
  }

  /// Sends the recent fixes to the API. On failure the last cached estimate stays visible and is
  /// labelled as cached; no local energy formula is used as a fallback.
  func refreshEstimate() async {
    guard isTracking, recentPoints.count >= 2 else { return }
    guard let client = settings.client else {
      estimateError = AppLocalization.string("Set a valid backend URL in Settings.")
      return
    }

    do {
      let result = try await client.estimate(points: recentPoints)
      guard isTracking else { return }
      estimate = result
      estimateUpdatedAt = Date()
      estimateIsCached = false
      estimateError = nil
      await cache(result, as: CacheFile.estimate)
    } catch {
      guard isTracking else { return }
      if estimate != nil {
        estimateIsCached = true
        estimateError = nil
      } else {
        estimateError = AppLocalization.errorText(error)
      }
    }
  }

  // MARK: - Location

  func currentLocation() async -> CLLocation? {
    if let lastFix, abs(lastFix.timestamp.timeIntervalSinceNow) < 30 {
      return lastFix
    }
    if let fix = await tracker.requestCurrentLocation() {
      lastFix = fix
      return fix
    }
    return nil
  }

  private func locationHint() -> String {
    switch locationStatus {
    case .notDetermined:
      return AppLocalization.string("Allow location access to find hazards nearby.")
    case .denied, .restricted:
      return AppLocalization.string("Location access is denied. Enable it in iOS Settings to find hazards nearby.")
    default:
      return AppLocalization.string("Waiting for a GPS fix…")
    }
  }

  // MARK: - Vehicle

  func loadVehicle() async {
    guard let client = settings.client else {
      if vehicle != nil {
        vehicleIsCached = true
      } else {
        vehicleError = AppLocalization.string("Set a valid backend URL in Settings.")
      }
      return
    }

    do {
      let profile = try await client.vehicle()
      vehicle = profile
      vehicleError = nil
      if let profile {
        vehicleIsCached = false
        vehicleCachedAt = nil
        await cache(profile, as: CacheFile.vehicle)
      } else {
        vehicleIsCached = false
        vehicleCachedAt = nil
        await store?.remove(CacheFile.vehicle)
      }
    } catch {
      if vehicle != nil {
        vehicleIsCached = true
        vehicleError = nil
      } else {
        vehicleError = AppLocalization.errorText(error)
      }
    }
  }

  func saveVehicle(_ profile: VehicleProfile) async throws {
    guard let client = settings.client else {
      throw PekwaabClientError.invalidURL
    }
    let saved = try await client.saveVehicle(profile)
    vehicle = saved
    vehicleIsCached = false
    vehicleCachedAt = nil
    vehicleError = nil
    await cache(saved, as: CacheFile.vehicle)
    OBD2State.shared.vehicleProfileWasSaved()
  }

  /// Mirrors a profile returned by `POST /v1/obd2/telemetry` so the Vehicle tab and the offline
  /// cache show the same state of charge the server just stored.
  func telemetryDidUpdate(_ profile: VehicleProfile) async {
    vehicle = profile
    vehicleIsCached = false
    vehicleCachedAt = nil
    vehicleError = nil
    await cache(profile, as: CacheFile.vehicle)
  }

  // MARK: - Hazards

  func refreshHazards() async {
    guard !isRefreshingHazards else { return }
    isRefreshingHazards = true
    defer { isRefreshingHazards = false }

    guard let client = settings.client else {
      hazardsError = AppLocalization.string("Set a valid backend URL in Settings.")
      return
    }
    guard let fix = await currentLocation() else {
      hazardsError = locationHint()
      if !hazards.isEmpty {
        hazardsIsCached = true
      }
      return
    }

    let boundingBox = BoundingBox(
      centerLatitude: fix.coordinate.latitude,
      centerLongitude: fix.coordinate.longitude,
      radiusMeters: 2_000
    )

    do {
      let found = try await client.hazards(in: boundingBox)
      hazards = sorted(found, around: fix)
      hazardsUpdatedAt = Date()
      hazardsIsCached = false
      hazardsError = nil
      await cache(hazards, as: CacheFile.hazards)
    } catch {
      if hazards.isEmpty {
        hazardsError = AppLocalization.errorText(error)
      } else {
        hazardsIsCached = true
        hazardsError = nil
      }
    }
  }

  func distanceMeters(to hazard: Hazard) -> Double? {
    guard let lastFix else { return nil }
    return distanceMeters(from: lastFix, to: hazard)
  }

  private func distanceMeters(from fix: CLLocation, to hazard: Hazard) -> Double {
    CLLocation(latitude: hazard.lat, longitude: hazard.lon).distance(from: fix)
  }

  private func sorted(_ hazards: [Hazard], around fix: CLLocation) -> [Hazard] {
    hazards.sorted { distanceMeters(from: fix, to: $0) < distanceMeters(from: fix, to: $1) }
  }

  @discardableResult
  func reportHazard(kind: HazardKind) async -> Bool {
    guard !isReportingHazard else { return false }
    isReportingHazard = true
    defer { isReportingHazard = false }

    hazardsError = nil
    hazardNotice = nil

    guard let fix = await currentLocation() else {
      hazardsError = locationHint()
      return false
    }

    let key = UUID().uuidString
    let report = HazardReportRequest(
      kind: kind,
      lat: fix.coordinate.latitude,
      lon: fix.coordinate.longitude,
      altitudeM: fix.verticalAccuracy >= 0 ? fix.altitude : nil,
      timestampMs: Int64(fix.timestamp.timeIntervalSince1970 * 1000)
    )

    do {
      try await reportQueue.enqueue(report, idempotencyKey: key)
    } catch {
      hazardsError = AppLocalization.string("Could not save the report for later: \(AppLocalization.errorText(error))")
      return false
    }
    await updateQueueCounts()

    guard isOnline, settings.client != nil else {
      hazardNotice = AppLocalization.string("\(kind.title) saved offline. It will upload when the backend is reachable.")
      return true
    }

    await flushPendingReports()
    let pending = await reportQueue.pending()
    if pending.contains(where: { $0.idempotencyKey == key }) {
      hazardNotice = AppLocalization.string("\(kind.title) saved. It will be retried automatically.")
    } else {
      hazardNotice = AppLocalization.string("\(kind.title) reported.")
    }
    return true
  }

  func vote(_ hazard: Hazard, _ vote: HazardVote) async {
    guard !votingHazardIDs.contains(hazard.id) else { return }
    guard isOnline else {
      hazardsError = AppLocalization.string("Voting needs a connection. The hazard list stays available offline.")
      return
    }
    guard let client = settings.client else {
      hazardsError = AppLocalization.string("Set a valid backend URL in Settings.")
      return
    }

    votingHazardIDs.insert(hazard.id)
    defer { votingHazardIDs.remove(hazard.id) }

    do {
      let updated = try await client.vote(hazardID: hazard.id, vote: vote)
      if let index = hazards.firstIndex(where: { $0.id == updated.id }) {
        hazards[index] = updated
        await cache(hazards, as: CacheFile.hazards)
      } else {
        await refreshHazards()
      }
      hazardsError = nil
    } catch {
      hazardsError = AppLocalization.errorText(error)
    }
  }

  // MARK: - Offline queue

  /// Uploads due reports oldest-first and records retryable failures with backoff.
  func flushPendingReports() async {
    guard isOnline, !isFlushingReports, let client = settings.client else { return }
    isFlushingReports = true
    defer { isFlushingReports = false }

    let nowMs = Self.currentTimeMs()
    let due = await reportQueue.due(at: nowMs)
    guard !due.isEmpty else {
      return
    }

    var sentAny = false
    for entry in due {
      do {
        _ = try await client.reportHazard(
          entry.reportRequest(),
          idempotencyKey: entry.idempotencyKey
        )
        try? await reportQueue.remove(entry.idempotencyKey)
        sentAny = true
        syncError = nil
      } catch {
        // Domain rule: every failure increments attempts and stays queued; after five attempts
        // the report is kept for a manual retry or discard.
        try? await reportQueue.markFailed(
          entry.idempotencyKey,
          error: AppLocalization.errorText(error),
          at: Self.currentTimeMs()
        )
        syncError = AppLocalization.errorText(error)
      }
    }

    await updateQueueCounts()
    if sentAny {
      await refreshHazards()
    }
  }

  func retryExhaustedReports() async {
    let exhausted = await reportQueue.exhausted()
    for entry in exhausted {
      try? await reportQueue.resetAttempts(entry.idempotencyKey)
    }
    await updateQueueCounts()
    await flushPendingReports()
  }

  func discardExhaustedReports() async {
    let exhausted = await reportQueue.exhausted()
    for entry in exhausted {
      try? await reportQueue.remove(entry.idempotencyKey)
    }
    await updateQueueCounts()
  }

  private func updateQueueCounts() async {
    pendingReportCount = await reportQueue.pendingCount()
    exhaustedReportCount = await reportQueue.exhausted().count
  }

  private func startQueueFlushLoop() {
    queueTask?.cancel()
    queueTask = Task { @MainActor [weak self] in
      while !Task.isCancelled {
        await self?.flushPendingReports()
        do {
          try await Task.sleep(for: .seconds(15))
        } catch {
          return
        }
      }
    }
  }

  private static func currentTimeMs() -> Int64 {
    Int64(Date().timeIntervalSince1970 * 1000)
  }

  // MARK: - Settings

  @discardableResult
  func applyBaseURL(_ raw: String) -> Bool {
    guard let url = PekwaabClient.normalizedBaseURL(from: raw) else {
      return false
    }
    settings.baseURLString = url.absoluteString
    vehicleError = nil
    hazardsError = nil
    Task { @MainActor [weak self] in
      await self?.loadVehicle()
      if self?.isTracking == true {
        await self?.refreshEstimate()
        await self?.refreshHazards()
      }
    }
    return true
  }

  func checkConnection(_ raw: String) async -> ConnectionCheck {
    guard let client = PekwaabClient(baseURLString: raw) else {
      return ConnectionCheck(
        succeeded: false,
        message: AppLocalization.string("Enter a full http:// or https:// URL.")
      )
    }
    do {
      let health = try await client.health()
      return ConnectionCheck(
        succeeded: true,
        message: AppLocalization.string("Connected — API \(health.version)")
      )
    } catch {
      return ConnectionCheck(succeeded: false, message: AppLocalization.errorText(error))
    }
  }

  /// Clears transient, already-localized messages when the user changes the app language. Static
  /// UI text updates through the SwiftUI environment; this prevents a stale banner in the previous
  /// language from surviving until the next request.
  func localizationDidChange() {
    locationMessage = nil
    estimateError = nil
    vehicleError = nil
    hazardsError = nil
    hazardNotice = nil
    syncError = nil
  }

  // MARK: - Cache helpers

  private func cache<Value: Codable & Sendable>(_ value: Value, as fileName: String) async {
    guard let store else { return }
    try? await store.save(Cached(value: value), as: fileName)
  }
}
