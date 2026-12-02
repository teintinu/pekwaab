import Foundation

// MARK: - Turn-by-turn steps

/// A maneuver kind returned by `POST /v1/route`.
///
/// The enum is deliberately closed: an unknown value from a newer backend decodes as
/// ``RouteManeuver/unknown`` instead of failing the whole route, so a client that predates a new
/// maneuver can still draw the polyline and show the instruction text.
public enum RouteManeuver: String, CaseIterable, Codable, Sendable {
  case depart
  case turn
  case continueRoute = "continue"
  case newName = "new_name"
  case merge
  case fork
  case roundabout
  case ramp
  case arrive
  case unknown

  public init(from decoder: Decoder) throws {
    let raw = try decoder.singleValueContainer().decode(String.self)
    self = RouteManeuver(rawValue: raw) ?? .unknown
  }
}

/// The side of the road a maneuver applies to.
public enum RouteModifier: String, CaseIterable, Codable, Sendable {
  case left
  case right
  case slightLeft = "slight_left"
  case slightRight = "slight_right"
  case sharpLeft = "sharp_left"
  case sharpRight = "sharp_right"
  case straight
  case uTurn = "u_turn"
}

/// One turn-by-turn instruction from `POST /v1/route`.
///
/// The backend may omit `modifier` and `road_name`; both stay optional. Decoding is also tolerant of
/// a missing instruction, distance or duration (they default to an empty string or zero) and of an
/// unknown `maneuver` or `modifier`, so a partially populated response never fails the route.
public struct RouteStep: Codable, Equatable, Sendable {
  public let instruction: String
  public let maneuver: RouteManeuver
  public let modifier: RouteModifier?
  public let roadName: String?
  /// Length of this step, i.e. the distance travelled until the next maneuver.
  public let distanceM: Double
  public let durationS: Double

  public init(
    instruction: String,
    maneuver: RouteManeuver = .unknown,
    modifier: RouteModifier? = nil,
    roadName: String? = nil,
    distanceM: Double = 0,
    durationS: Double = 0
  ) {
    self.instruction = instruction
    self.maneuver = maneuver
    self.modifier = modifier
    self.roadName = roadName
    self.distanceM = distanceM
    self.durationS = durationS
  }

  private enum CodingKeys: String, CodingKey {
    case instruction
    case maneuver
    case modifier
    case roadName = "road_name"
    case distanceM = "distance_m"
    case durationS = "duration_s"
  }

  public init(from decoder: Decoder) throws {
    let container = try decoder.container(keyedBy: CodingKeys.self)
    instruction = try container.decodeIfPresent(String.self, forKey: .instruction) ?? ""
    maneuver = (try container.decodeIfPresent(String.self, forKey: .maneuver))
      .flatMap(RouteManeuver.init(rawValue:)) ?? .unknown
    modifier = (try container.decodeIfPresent(String.self, forKey: .modifier))
      .flatMap(RouteModifier.init(rawValue:))
    let road = try container.decodeIfPresent(String.self, forKey: .roadName)?
      .trimmingCharacters(in: .whitespacesAndNewlines)
    roadName = road?.isEmpty == false ? road : nil
    distanceM = try container.decodeIfPresent(Double.self, forKey: .distanceM) ?? 0
    durationS = try container.decodeIfPresent(Double.self, forKey: .durationS) ?? 0
  }
}

// MARK: - Guidance

/// Pure turn-by-turn state for a planned route.
///
/// The type has no UIKit, audio or location dependency: callers project a ``GeoPoint`` onto the
/// route polyline and receive the travelled distance, the current and next step and the
/// announcements that should be spoken. ``announcements(at:)`` is the only mutating entry point; it
/// remembers which triggers already fired so repeated GPS fixes cannot repeat an announcement.
///
/// Announcement policy:
/// - the first fix announces the current step (guidance start);
/// - entering a new step announces that step (step change);
/// - 300 m before the next step announces an advance warning for that step;
/// - reaching the end of the route announces arrival once.
///
/// Each step is announced at most once. The 300 m advance warning consumes the step, so crossing the
/// maneuver does not repeat it; a step entered without a preceding warning (a short step, a fix that
/// jumps over the warning window, or guidance started mid-step) is announced by the step-change
/// trigger instead. Later fixes, standing still and reversing never repeat an announcement.
public struct RouteGuidance: Sendable {
  /// Distance before a maneuver at which the advance warning is spoken.
  public static let approachDistanceM: Double = 300
  /// The route counts as arrived within this many metres of its end.
  public static let arrivalThresholdM: Double = 25

  /// The point on the route closest to the current location.
  public struct Progress: Equatable, Sendable {
    public let travelledDistanceM: Double
    public let totalDistanceM: Double
    public let currentStepIndex: Int?
    public let nextStepIndex: Int?
    /// Distance from the current position to the start of the next step, if any.
    public let distanceToNextStepM: Double?
    public let isArrived: Bool

    public var remainingDistanceM: Double {
      max(0, totalDistanceM - travelledDistanceM)
    }
  }

  /// A trigger produced by ``announcements(at:)``. The associated step index refers to
  /// ``RouteGuidance/steps``.
  public enum Announcement: Equatable, Hashable, Sendable {
    case guidanceStarted(stepIndex: Int)
    case stepChanged(stepIndex: Int)
    case approachingTurn(stepIndex: Int, distanceM: Double)
    case arrived
  }

  public let route: Route
  public let steps: [RouteStep]
  /// Distance from the route start at which each step begins.
  public let stepStartDistances: [Double]
  /// Total distance used for progress and arrival. Prefers the provider's `distance_m`, then the
  /// step distances, then the polyline length.
  public let totalDistanceM: Double

  private let polylineDistances: [Double]
  private let polylineLengthM: Double
  private let arrivalDistanceM: Double

  // Trigger bookkeeping. The value semantics of the struct keep this deterministic: tests can copy
  // a session or reset it without side effects.
  private var didStart = false
  private var didArrive = false
  private var lastCurrentStepIndex: Int?
  private var announcedSteps: Set<Int> = []

  public init(route: Route) {
    self.route = route
    self.steps = route.steps
    self.polylineDistances = Self.cumulativeDistances(for: route.geometry)
    self.polylineLengthM = polylineDistances.last ?? 0

    var starts: [Double] = []
    starts.reserveCapacity(steps.count)
    var offset = 0.0
    for step in steps {
      starts.append(offset)
      offset += Self.sanitized(step.distanceM)
    }
    self.stepStartDistances = starts

    let stepsLength = offset
    if route.distanceM > 0 {
      self.totalDistanceM = route.distanceM
    } else if stepsLength > 0 {
      self.totalDistanceM = stepsLength
    } else {
      self.totalDistanceM = polylineLengthM
    }

    if totalDistanceM > 0 && polylineLengthM > 0 {
      // The provider's total and the geometry rarely disagree, but when they do the projection can
      // never pass the polyline's own length. Arrival uses the shorter of the two so it still fires.
      self.arrivalDistanceM = min(totalDistanceM, polylineLengthM)
    } else {
      self.arrivalDistanceM = totalDistanceM
    }
  }

  /// Distance travelled along the route to the point closest to `location`.
  ///
  /// The location is projected onto every segment in a local equirectangular plane and the nearest
  /// projection wins. A position off the road therefore reports progress along the road rather
  /// than a straight-line distance to the first vertex.
  public func travelledDistanceM(from location: GeoPoint) -> Double {
    guard route.geometry.count > 1 else { return 0 }

    var bestOffset = Double.infinity
    var bestAlong = 0.0
    for index in 0..<(route.geometry.count - 1) {
      let start = route.geometry[index]
      let end = route.geometry[index + 1]
      let projection = Self.project(location, from: start, to: end)
      let segmentLength = polylineDistances[index + 1] - polylineDistances[index]
      let along = polylineDistances[index] + projection.fraction * segmentLength
      if projection.offset < bestOffset - 1e-9
        || (abs(projection.offset - bestOffset) <= 1e-9 && along < bestAlong)
      {
        bestOffset = projection.offset
        bestAlong = along
      }
    }
    return min(max(bestAlong, 0), polylineLengthM)
  }

  /// Everything the UI needs for the current fix.
  public func progress(at location: GeoPoint) -> Progress {
    let travelled = travelledDistanceM(from: location)
    let arrived = arrivalDistanceM > 0 && travelled >= arrivalDistanceM - Self.arrivalThresholdM

    var current: Int?
    if !steps.isEmpty {
      current = 0
      for (index, start) in stepStartDistances.enumerated() where travelled + 1e-3 >= start {
        current = index
      }
      if arrived, let last = steps.indices.last, steps[last].maneuver == .arrive {
        current = last
      }
    }

    let next = current.flatMap { $0 + 1 < steps.count ? $0 + 1 : nil }
    let distanceToNext = next.map { max(0, stepStartDistances[$0] - travelled) }

    return Progress(
      travelledDistanceM: travelled,
      totalDistanceM: totalDistanceM,
      currentStepIndex: current,
      nextStepIndex: next,
      distanceToNextStepM: distanceToNext,
      isArrived: arrived
    )
  }

  /// Evaluates the triggers for one fix. Call this once per location update while guidance is
  /// active; a step or trigger is never emitted twice.
  public mutating func announcements(at location: GeoPoint) -> [Announcement] {
    guard !steps.isEmpty else { return [] }
    let progress = progress(at: location)
    var result: [Announcement] = []

    if !didStart {
      didStart = true
      if let index = progress.currentStepIndex, rememberStep(index) {
        result.append(.guidanceStarted(stepIndex: index))
      }
    } else if let index = progress.currentStepIndex, index != lastCurrentStepIndex,
              rememberStep(index)
    {
      result.append(.stepChanged(stepIndex: index))
    }
    lastCurrentStepIndex = progress.currentStepIndex

    if !progress.isArrived,
       let next = progress.nextStepIndex,
       let distance = progress.distanceToNextStepM,
       distance <= Self.approachDistanceM,
       steps[next].maneuver != .arrive,
       rememberStep(next)
    {
      result.append(.approachingTurn(stepIndex: next, distanceM: distance))
    }

    if progress.isArrived, !didArrive {
      didArrive = true
      result.append(.arrived)
    }

    return result
  }

  /// Clears trigger bookkeeping so a new guidance session starts from scratch.
  public mutating func reset() {
    didStart = false
    didArrive = false
    lastCurrentStepIndex = nil
    announcedSteps.removeAll()
  }

  // MARK: - Helpers

  /// Returns true the first time a step is announced. The arrival step is announced by `.arrived`
  /// rather than as a maneuver.
  private mutating func rememberStep(_ index: Int) -> Bool {
    guard steps.indices.contains(index), steps[index].maneuver != .arrive else { return false }
    return announcedSteps.insert(index).inserted
  }

  private static func sanitized(_ distance: Double) -> Double {
    distance.isFinite ? max(0, distance) : 0
  }

  private static func cumulativeDistances(for geometry: [GeoPoint]) -> [Double] {
    guard !geometry.isEmpty else { return [] }
    var distances = [Double](repeating: 0, count: geometry.count)
    guard geometry.count > 1 else { return distances }
    var total = 0.0
    for index in 1..<geometry.count {
      total += geometry[index - 1].distanceMeters(to: geometry[index])
      distances[index] = total
    }
    return distances
  }

  /// Projects `point` onto the local metric line `start` → `end`.
  ///
  /// The plane is centred on the segment start, which is accurate enough over a single route
  /// segment and avoids a dependency on MapKit in the platform-light client.
  private static func project(
    _ point: GeoPoint,
    from start: GeoPoint,
    to end: GeoPoint
  ) -> (fraction: Double, offset: Double) {
    let metresPerDegreeLat = 111_320.0
    let metresPerDegreeLon = 111_320.0 * cos(start.lat * Double.pi / 180)
    let segmentX = (end.lon - start.lon) * metresPerDegreeLon
    let segmentY = (end.lat - start.lat) * metresPerDegreeLat
    let pointX = (point.lon - start.lon) * metresPerDegreeLon
    let pointY = (point.lat - start.lat) * metresPerDegreeLat

    let lengthSquared = segmentX * segmentX + segmentY * segmentY
    let fraction = lengthSquared > 0
      ? min(max((pointX * segmentX + pointY * segmentY) / lengthSquared, 0), 1)
      : 0
    let offsetX = pointX - fraction * segmentX
    let offsetY = pointY - fraction * segmentY
    return (fraction, (offsetX * offsetX + offsetY * offsetY).squareRoot())
  }
}
