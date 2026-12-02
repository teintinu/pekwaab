import CoreLocation
import Foundation
import PekwaabClient

/// Owns CoreLocation, turns fixes into trip points and accumulates display distance.
///
/// Nothing here talks to the backend: estimates come from the API in `AppState`, so the energy
/// formula exists only in the domain behind `/v1/trips/estimate`.
@MainActor
final class LocationTracker: NSObject {
  struct Update {
    let fix: CLLocation
    let speedKmh: Double
    let altitudeM: Double?
    let distanceM: Double
    let recentPoints: [TripPoint]
  }

  var onUpdate: (@MainActor (Update) -> Void)?
  var onAuthorizationChange: (@MainActor (CLAuthorizationStatus) -> Void)?
  var onError: (@MainActor (String) -> Void)?

  private let manager: CLLocationManager
  private var points: [TripPoint] = []
  private var distanceM: Double = 0
  private var lastAcceptedFix: CLLocation?
  private var oneShotContinuation: CheckedContinuation<CLLocation?, Never>?
  private var oneShotTimeout: Task<Void, Never>?

  private(set) var isTracking = false
  private(set) var authorizationStatus: CLAuthorizationStatus

  override init() {
    let manager = CLLocationManager()
    self.manager = manager
    self.authorizationStatus = manager.authorizationStatus
    super.init()

    manager.delegate = self
    manager.desiredAccuracy = kCLLocationAccuracyBestForNavigation
    manager.activityType = .automotiveNavigation
    manager.distanceFilter = 5
    manager.pausesLocationUpdatesAutomatically = false
  }

  func start() {
    reset()
    isTracking = true
    switch manager.authorizationStatus {
    case .notDetermined:
      manager.requestWhenInUseAuthorization()
    case .authorizedAlways, .authorizedWhenInUse:
      manager.startUpdatingLocation()
    default:
      onError?(AppLocalization.string("Location access is denied. Enable it in iOS Settings to track a trip."))
    }
  }

  func stop() {
    isTracking = false
    manager.stopUpdatingLocation()
  }

  func reset() {
    points = []
    distanceM = 0
  }

  /// Returns a fresh fix, or the last one when it is younger than 30 seconds.
  ///
  /// `requestLocation()` triggers `didUpdateLocations`; a 10 second timeout keeps a stale
  /// request from leaving a continuation suspended forever.
  func requestCurrentLocation() async -> CLLocation? {
    if let lastAcceptedFix,
       abs(lastAcceptedFix.timestamp.timeIntervalSinceNow) < 30
    {
      return lastAcceptedFix
    }

    switch manager.authorizationStatus {
    case .notDetermined:
      manager.requestWhenInUseAuthorization()
      return nil
    case .authorizedAlways, .authorizedWhenInUse:
      break
    default:
      return nil
    }

    return await withCheckedContinuation { continuation in
      finishOneShot(with: nil)
      oneShotContinuation = continuation
      oneShotTimeout?.cancel()
      oneShotTimeout = Task { @MainActor [weak self] in
        do {
          try await Task.sleep(for: .seconds(10))
        } catch {
          return
        }
        self?.finishOneShot(with: nil)
      }
      manager.requestLocation()
    }
  }

  private func finishOneShot(with fix: CLLocation?) {
    oneShotTimeout?.cancel()
    oneShotTimeout = nil
    guard let continuation = oneShotContinuation else {
      return
    }
    oneShotContinuation = nil
    continuation.resume(returning: fix)
  }

  private func handle(locations: [CLLocation]) {
    guard let fix = locations.last(where: {
      $0.horizontalAccuracy >= 0 && $0.horizontalAccuracy <= 100
    }) else {
      return
    }

    lastAcceptedFix = fix
    if oneShotContinuation != nil {
      finishOneShot(with: fix)
    }

    guard isTracking else {
      return
    }

    let timestampMs = Int64((fix.timestamp.timeIntervalSince1970 * 1000).rounded())
    let altitudeM = fix.verticalAccuracy >= 0 ? fix.altitude : nil

    if let previous = points.last {
      guard timestampMs > previous.timestampMs else {
        return
      }
      let previousLocation = CLLocation(latitude: previous.lat, longitude: previous.lon)
      let segmentM = previousLocation.distance(from: fix)
      let seconds = Double(timestampMs - previous.timestampMs) / 1000
      // The domain rejects fixes implying more than 90 m/s; drop them instead of poisoning
      // the trip with a tunnel/urban-canyon jump.
      if seconds > 0 && segmentM / seconds > 90 {
        return
      }
      distanceM += segmentM
    }

    let point = TripPoint(
      lat: fix.coordinate.latitude,
      lon: fix.coordinate.longitude,
      altitudeM: altitudeM,
      timestampMs: timestampMs
    )
    points.append(point)

    let speedKmh = fix.speed >= 0 ? max(0, fix.speed) * 3.6 : 0
    onUpdate?(
      Update(
        fix: fix,
        speedKmh: speedKmh,
        altitudeM: altitudeM,
        distanceM: distanceM,
        recentPoints: Array(points.suffix(120))
      )
    )
  }
}

extension LocationTracker: CLLocationManagerDelegate {
  // CoreLocation delivers delegate callbacks on the run loop of the thread that created the
  // manager, which is the main actor here.
  nonisolated func locationManager(
    _ manager: CLLocationManager,
    didUpdateLocations locations: [CLLocation]
  ) {
    MainActor.assumeIsolated {
      handle(locations: locations)
    }
  }

  nonisolated func locationManagerDidChangeAuthorization(_ manager: CLLocationManager) {
    MainActor.assumeIsolated {
      // Use the main-actor-owned property instead of the callback parameter so nothing
      // non-Sendable crosses into the isolated closure.
      let status = self.manager.authorizationStatus
      authorizationStatus = status
      onAuthorizationChange?(status)

      if isTracking {
        switch status {
        case .authorizedAlways, .authorizedWhenInUse:
          self.manager.startUpdatingLocation()
        case .denied, .restricted:
          onError?(AppLocalization.string("Location access is denied. Enable it in iOS Settings to track a trip."))
        default:
          break
        }
      }
    }
  }

  nonisolated func locationManager(
    _ manager: CLLocationManager,
    didFailWithError error: any Error
  ) {
    MainActor.assumeIsolated {
      finishOneShot(with: nil)
      if (error as? CLError)?.code != .locationUnknown {
        onError?(AppLocalization.string("Location error: \(AppLocalization.errorText(error))"))
      }
    }
  }
}
