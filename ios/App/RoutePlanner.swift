import Combine
import Foundation
import PekwaabClient

/// Plans a route, its energy estimate and charging stops, and keeps the last result available
/// offline.
///
/// All business numbers (energy, state of charge, charging stops, traffic) come from the Pekwaab
/// API. This type only orchestrates requests, keeps the UI state and persists one
/// ``RouteSnapshot`` in Application Support for the Route tab and CarPlay.
@MainActor
final class RoutePlanner: ObservableObject {
  static let shared = RoutePlanner(settings: AppState.shared.settings)

  // Selection and results
  @Published private(set) var destination: Place?
  @Published private(set) var route: Route?
  @Published private(set) var estimate: TripEstimate?
  @Published private(set) var chargingPlan: ChargingPlan?
  @Published private(set) var traffic: [TrafficIncident] = []

  // Search
  @Published private(set) var searchResults: [Place] = []
  @Published private(set) var isSearching = false
  @Published private(set) var searchError: String?

  // Planning and freshness
  @Published private(set) var isPlanning = false
  @Published private(set) var isCached = false
  @Published private(set) var trafficIsCached = false
  @Published private(set) var savedAt: Date?
  @Published private(set) var routeError: String?
  @Published private(set) var estimateNote: String?
  @Published private(set) var chargingNote: String?

  private let settings: BackendSettings
  private let cache: RouteCache?
  private var hasRestored = false
  private var searchToken = 0

  init(settings: BackendSettings) {
    self.settings = settings
    self.cache = OfflineStore.applicationSupportDirectory().map { directory in
      RouteCache(store: OfflineStore(directory: directory))
    }
  }

  // MARK: - Restore

  /// Loads the last snapshot once, so the Route tab and CarPlay can show it before any network call.
  func restoreIfNeeded() async {
    guard !hasRestored else { return }
    hasRestored = true
    guard let cache, let snapshot = await cache.load() else { return }
    apply(snapshot, cached: true)
  }

  // MARK: - Search

  /// Searches places for the Route tab. The caller debounces keystrokes; stale answers are dropped.
  func search(query: String, bbox: BoundingBox?) async {
    let trimmed = query.trimmingCharacters(in: .whitespacesAndNewlines)
    guard trimmed.count >= 2 else {
      clearSearch()
      return
    }
    guard let client = settings.client else {
      searchResults = []
      searchError = AppLocalization.string("Set a valid backend URL in Settings.")
      return
    }

    searchToken += 1
    let token = searchToken
    isSearching = true
    searchError = nil
    defer {
      if token == searchToken {
        isSearching = false
      }
    }

    do {
      let results = try await client.searchPlaces(query: trimmed, bbox: bbox, limit: 10)
      guard token == searchToken, !Task.isCancelled else { return }
      searchResults = results
      searchError = results.isEmpty
        ? AppLocalization.string("No places found for “\(trimmed)”.")
        : nil
    } catch {
      guard token == searchToken, !Task.isCancelled else { return }
      searchResults = []
      searchError = AppLocalization.errorText(error)
    }
  }

  func clearSearch() {
    searchToken += 1
    searchResults = []
    searchError = nil
    isSearching = false
  }

  func selectDestination(_ place: Place) {
    destination = place
    routeError = nil
    clearSearch()
  }

  func clearDestination() {
    destination = nil
  }

  // MARK: - Planning

  /// Plans a route from the current position to `place`.
  ///
  /// The route is requested first so the map can draw it immediately. The energy estimate and the
  /// charging plan are best-effort: a failure keeps the route and records a note. If the route
  /// request itself fails, the last persisted snapshot is restored and labelled cached.
  func plan(to place: Place) async {
    guard !isPlanning else { return }
    guard let client = settings.client else {
      routeError = AppLocalization.string("Set a valid backend URL in Settings.")
      return
    }
    guard let fix = await AppState.shared.currentLocation() else {
      routeError = AppLocalization.string("Waiting for a GPS fix. Allow location access, then try again.")
      return
    }

    isPlanning = true
    defer { isPlanning = false }
    routeError = nil
    estimateNote = nil
    chargingNote = nil
    destination = place

    let origin = GeoPoint(
      lat: fix.coordinate.latitude,
      lon: fix.coordinate.longitude,
      altitudeM: fix.verticalAccuracy >= 0 ? fix.altitude : nil,
      timestampMs: Int64((fix.timestamp.timeIntervalSince1970 * 1000).rounded())
    )
    let destinationPoint = GeoPoint(lat: place.lat, lon: place.lon)

    do {
      let planned = try await client.planRoute(waypoints: [origin, destinationPoint])
      route = planned
      isCached = false
      estimate = nil
      chargingPlan = nil
      traffic = []
      trafficIsCached = false

      let thinned = planned.thinnedPoints()

      if thinned.count >= 2 {
        do {
          estimate = try await client.estimate(points: thinned.map(\.tripPoint))
        } catch {
          estimateNote = AppLocalization.errorText(error)
        }
      } else {
        estimateNote = AppLocalization.string("The route is too short to estimate energy.")
      }

      if estimate != nil && thinned.count >= 2 {
        var profile: VehicleProfile?
        do {
          profile = try await client.vehicle()
        } catch {
          profile = nil
        }
        do {
          // Charging projects stations onto the route, so it gets the full polyline; only the
          // estimate endpoint needs the bounded 120-point sample.
          chargingPlan = try await client.planCharging(
            points: planned.geometry,
            startSocPercent: profile?.socPercent
          )
        } catch {
          chargingNote = AppLocalization.errorText(error)
        }
      } else if estimate == nil {
        chargingNote = AppLocalization.string("Charging stops need a route energy estimate.")
      }

      var incidents: [TrafficIncident] = []
      var incidentsAreCached = false
      if let boundingBox = planned.boundingBox?.expanded(byMeters: 2_000) {
        do {
          incidents = try await client.traffic(bbox: boundingBox)
        } catch {
          if let cached = await cache?.load(), !cached.traffic.isEmpty {
            incidents = cached.traffic
            incidentsAreCached = true
          } else {
            routeError = AppLocalization.string("Traffic unavailable: \(AppLocalization.errorText(error))")
          }
        }
      }
      traffic = incidents
      trafficIsCached = incidentsAreCached

      let snapshot = RouteSnapshot(
        origin: origin,
        destination: place,
        route: planned,
        estimate: estimate,
        chargingPlan: chargingPlan,
        traffic: incidents
      )
      savedAt = snapshot.savedAt
      await persist(snapshot)
    } catch {
      if let cached = await cache?.load() {
        apply(cached, cached: true)
        routeError = AppLocalization.string(
          "\(AppLocalization.errorText(error)) Showing the cached route saved at \(PekwaabFormat.time(cached.savedAt))."
        )
      } else {
        routeError = AppLocalization.errorText(error)
        if route != nil {
          isCached = true
        }
      }
    }
  }

  /// Clears the planned route and its persisted snapshot. Other caches (vehicle, hazards) stay.
  func clear() async {
    guard !isPlanning else { return }
    destination = nil
    route = nil
    estimate = nil
    chargingPlan = nil
    traffic = []
    searchResults = []
    searchError = nil
    routeError = nil
    estimateNote = nil
    chargingNote = nil
    savedAt = nil
    isCached = false
    trafficIsCached = false
    searchToken += 1
    await cache?.clear()
  }

  // MARK: - Derived display values

  /// Arrival time implied by the stored plan (plan time plus route duration).
  var etaDate: Date? {
    guard let route, let savedAt else { return nil }
    return savedAt.addingTimeInterval(route.durationS)
  }

  /// Whether the route carries altitude; without it the API assumes a flat road.
  var routeHasAltitude: Bool {
    route?.geometry.contains(where: { $0.altitudeM != nil }) ?? false
  }

  var chargingStops: [ChargingStop] {
    chargingPlan?.stops ?? []
  }

  /// One-line summary shared with CarPlay.
  var summaryLine: String? {
    guard let route else { return nil }
    return AppLocalization.string(
      "\(PekwaabFormat.distance(route.distanceM)) · \(PekwaabFormat.duration(route.durationS)) · ETA \(PekwaabFormat.time(etaDate))"
    )
  }

  /// Clears transient, already-localized notes when the app language changes.
  func localizationDidChange() {
    searchError = nil
    routeError = nil
    estimateNote = nil
    chargingNote = nil
  }

  // MARK: - Helpers

  private func apply(_ snapshot: RouteSnapshot, cached: Bool) {
    destination = snapshot.destination
    route = snapshot.route
    estimate = snapshot.estimate
    chargingPlan = snapshot.chargingPlan
    traffic = snapshot.traffic
    savedAt = snapshot.savedAt
    isCached = cached
    trafficIsCached = cached && !snapshot.traffic.isEmpty
    estimateNote = snapshot.estimate == nil
      ? AppLocalization.string("No energy estimate was saved with this route.")
      : nil
    chargingNote = snapshot.chargingPlan == nil
      ? AppLocalization.string("No charging plan was saved with this route.")
      : nil
  }

  private func persist(_ snapshot: RouteSnapshot) async {
    guard let cache else { return }
    try? await cache.save(snapshot)
  }
}
