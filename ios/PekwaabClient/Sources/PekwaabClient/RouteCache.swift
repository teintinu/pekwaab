import Foundation

// MARK: - Route snapshot

/// The last planned route with everything the Route tab and CarPlay show for it.
///
/// Persisting one value keeps the route, its estimate, the charging plan and the traffic snapshot
/// consistent with each other. `savedAtMs` is the moment the snapshot was stored, so offline screens
/// can say when the data was cached instead of presenting it as live.
public struct RouteSnapshot: Codable, Equatable, Sendable {
  public let origin: GeoPoint?
  public let destination: Place?
  public let route: Route
  public let estimate: TripEstimate?
  public let chargingPlan: ChargingPlan?
  public let traffic: [TrafficIncident]
  public let savedAtMs: Int64

  public init(
    origin: GeoPoint? = nil,
    destination: Place? = nil,
    route: Route,
    estimate: TripEstimate? = nil,
    chargingPlan: ChargingPlan? = nil,
    traffic: [TrafficIncident] = [],
    savedAt: Date = Date()
  ) {
    self.origin = origin
    self.destination = destination
    self.route = route
    self.estimate = estimate
    self.chargingPlan = chargingPlan
    self.traffic = traffic
    self.savedAtMs = Int64((savedAt.timeIntervalSince1970 * 1000).rounded())
  }

  public var savedAt: Date {
    Date(timeIntervalSince1970: Double(savedAtMs) / 1000)
  }

  /// Arrival time implied by the stored plan (route start plus the route duration).
  public var arrivalDate: Date {
    savedAt.addingTimeInterval(route.durationS)
  }
}

// MARK: - Durable route cache

/// Stores the last ``RouteSnapshot`` as JSON in Application Support.
///
/// The cache is an optimisation, never the source of truth: a missing, unreadable or outdated file
/// decodes to `nil`, and planning still works without it. It lives next to the other Pekwaab cache
/// files (`vehicle.json`, `hazards.json`, `estimate.json`).
public actor RouteCache {
  public let fileName: String
  private let store: OfflineStore

  public init(store: OfflineStore, fileName: String = "route.json") {
    self.store = store
    self.fileName = fileName
  }

  public func save(_ snapshot: RouteSnapshot) async throws {
    try await store.save(snapshot, as: fileName)
  }

  public func load() async -> RouteSnapshot? {
    await store.load(RouteSnapshot.self, from: fileName)
  }

  public func clear() async {
    await store.remove(fileName)
  }
}
