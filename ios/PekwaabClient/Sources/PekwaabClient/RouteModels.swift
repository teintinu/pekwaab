import Foundation

// MARK: - Geometry

/// A position exchanged with the routing, estimate and charging endpoints.
///
/// The API serialises altitude as `altitude_m` and the observation time as `timestamp_ms`.
/// Route geometry may not carry altitude; callers keep it optional and the estimate service then
/// treats the segment as flat.
public struct GeoPoint: Codable, Equatable, Sendable {
  public let lat: Double
  public let lon: Double
  public let altitudeM: Double?
  public let timestampMs: Int64

  public init(
    lat: Double,
    lon: Double,
    altitudeM: Double? = nil,
    timestampMs: Int64 = 0
  ) {
    self.lat = lat
    self.lon = lon
    self.altitudeM = altitudeM
    self.timestampMs = timestampMs
  }

  private enum CodingKeys: String, CodingKey {
    case lat
    case lon
    case altitudeM = "altitude_m"
    case timestampMs = "timestamp_ms"
  }

  /// Current Unix time in milliseconds, the unit every Pekwaab timestamp uses.
  public static func nowMilliseconds() -> Int64 {
    Int64((Date().timeIntervalSince1970 * 1000).rounded())
  }

  /// Great-circle distance in metres (haversine, earth radius 6 371 km).
  public func distanceMeters(to other: GeoPoint) -> Double {
    let earthRadiusM = 6_371_000.0
    let lat1 = lat * Double.pi / 180
    let lat2 = other.lat * Double.pi / 180
    let deltaLat = lat2 - lat1
    let deltaLon = (other.lon - lon) * Double.pi / 180
    let h = pow(sin(deltaLat / 2), 2)
      + cos(lat1) * cos(lat2) * pow(sin(deltaLon / 2), 2)
    return 2 * earthRadiusM * asin(min(1, sqrt(h)))
  }

  /// The same position as a trip point, used by `POST /v1/trips/estimate`.
  public var tripPoint: TripPoint {
    TripPoint(lat: lat, lon: lon, altitudeM: altitudeM, timestampMs: timestampMs)
  }
}

// MARK: - Route

/// A planned route returned by `POST /v1/route`.
///
/// `geometry` is the polyline the app draws. `distanceM` and `durationS` are the provider's totals;
/// `averageSpeedKmh` is derived for display only. `steps` is optional in the payload: backends that
/// do not provide turn-by-turn guidance, and route snapshots cached before steps existed, decode as
/// an empty list instead of failing.
public struct Route: Codable, Equatable, Sendable {
  /// The estimate service accepts a bounded number of points; clients thin longer polylines before
  /// sending them.
  public static let maxEstimatePoints = 120

  public let geometry: [GeoPoint]
  public let distanceM: Double
  public let durationS: Double
  public let steps: [RouteStep]

  public init(
    geometry: [GeoPoint],
    distanceM: Double,
    durationS: Double,
    steps: [RouteStep] = []
  ) {
    self.geometry = geometry
    self.distanceM = distanceM
    self.durationS = durationS
    self.steps = steps
  }

  private enum CodingKeys: String, CodingKey {
    case geometry
    case distanceM = "distance_m"
    case durationS = "duration_s"
    case steps
  }

  public init(from decoder: Decoder) throws {
    let container = try decoder.container(keyedBy: CodingKeys.self)
    geometry = try container.decode([GeoPoint].self, forKey: .geometry)
    distanceM = try container.decode(Double.self, forKey: .distanceM)
    durationS = try container.decode(Double.self, forKey: .durationS)
    steps = try container.decodeIfPresent([RouteStep].self, forKey: .steps) ?? []
  }

  public var averageSpeedKmh: Double {
    guard durationS > 0 else { return 0 }
    return distanceM / durationS * 3.6
  }

  /// Bounding box of the polyline, used for the traffic query and the offline snapshot.
  public var boundingBox: BoundingBox? {
    BoundingBox(containing: geometry)
  }

  /// Thins the polyline to at most ``maxEstimatePoints`` vertices and assigns timestamps.
  ///
  /// Points are sampled by arc length so the shape is preserved, then timestamped with at least
  /// ``minimumSpacingSeconds`` between consecutive fixes. On a long route a fixed one-second cadence
  /// would imply an impossible speed (the domain rejects segments above 90 m/s), so the spacing is
  /// scaled by the route's own duration when one second would be too tight. The API's estimate only
  /// uses the timestamps for sampling, so this keeps the physical check meaningful.
  public func thinnedPoints(
    maxPoints: Int = Route.maxEstimatePoints,
    minimumSpacingSeconds: Double = 1,
    startTimestampMs: Int64 = GeoPoint.nowMilliseconds()
  ) -> [GeoPoint] {
    guard !geometry.isEmpty else { return [] }
    let count = min(max(2, maxPoints), geometry.count)
    guard count > 1 else {
      return [point(at: 0, timestampMs: startTimestampMs)]
    }

    let selected = sampledIndices(count: count)
    guard selected.count > 1 else {
      return selected.map { point(at: $0, timestampMs: startTimestampMs) }
    }

    let cumulative = cumulativeDistances()
    let total = cumulative.last ?? 0
    let effectiveDurationS = durationS > 0
      ? durationS
      : total / (70 / 3.6) // The demo provider's fallback speed, only used if the API omits it.
    let minimumSpacingMs = Int64((max(0.001, minimumSpacingSeconds) * 1000).rounded())
    let averageSpacingMs = max(
      minimumSpacingMs,
      Int64((effectiveDurationS * 1000 / Double(selected.count - 1)).rounded())
    )

    var points: [GeoPoint] = []
    points.reserveCapacity(selected.count)
    var previousTimestamp = startTimestampMs

    for (position, index) in selected.enumerated() {
      // The points themselves were sampled by arc length, so an even timestamp cadence matches
      // distance travelled without accumulating rounding drift along the polyline.
      let fraction = Double(position) / Double(selected.count - 1)
      let target = startTimestampMs + Int64((effectiveDurationS * 1000 * fraction).rounded())
      let timestamp = position == 0 ? startTimestampMs : max(target, previousTimestamp + averageSpacingMs)
      previousTimestamp = timestamp
      points.append(point(at: index, timestampMs: timestamp))
    }
    return points
  }

  /// The same thinned geometry as `TripPoint`s for `POST /v1/trips/estimate`.
  public func thinnedTripPoints(
    maxPoints: Int = Route.maxEstimatePoints,
    minimumSpacingSeconds: Double = 1,
    startTimestampMs: Int64 = GeoPoint.nowMilliseconds()
  ) -> [TripPoint] {
    thinnedPoints(
      maxPoints: maxPoints,
      minimumSpacingSeconds: minimumSpacingSeconds,
      startTimestampMs: startTimestampMs
    ).map(\.tripPoint)
  }

  private func point(at index: Int, timestampMs: Int64) -> GeoPoint {
    let point = geometry[index]
    return GeoPoint(
      lat: point.lat,
      lon: point.lon,
      altitudeM: point.altitudeM,
      timestampMs: timestampMs
    )
  }

  private func cumulativeDistances() -> [Double] {
    var cumulative = [Double](repeating: 0, count: geometry.count)
    guard geometry.count > 1 else { return cumulative }
    var total = 0.0
    for index in 1..<geometry.count {
      total += geometry[index - 1].distanceMeters(to: geometry[index])
      cumulative[index] = total
    }
    return cumulative
  }

  /// At most `count` unique vertex indices, evenly spaced by arc length.
  private func sampledIndices(count: Int) -> [Int] {
    if count >= geometry.count {
      return Array(geometry.indices)
    }
    let cumulative = cumulativeDistances()
    let total = cumulative.last ?? 0
    guard total > 0 else {
      return (0..<count).map { Int((Double($0) * Double(geometry.count - 1) / Double(count - 1)).rounded()) }
    }

    var indices: [Int] = []
    var cursor = 0
    var lastIndex = -1
    for position in 0..<count {
      let target = total * Double(position) / Double(count - 1)
      while cursor < geometry.count - 1 && cumulative[cursor] < target {
        cursor += 1
      }
      if cursor == lastIndex {
        continue
      }
      lastIndex = cursor
      indices.append(cursor)
    }
    // Degenerate geometry can collapse several targets onto one vertex; keep both ends.
    if indices.count < 2 {
      return [0, geometry.count - 1]
    }
    if indices.first != 0 {
      indices.insert(0, at: 0)
    }
    if indices.last != geometry.count - 1 {
      indices.append(geometry.count - 1)
    }
    return indices
  }
}

// MARK: - Places

/// Coarse place category, matching the domain enum.
public enum PlaceKind: String, Codable, CaseIterable, Sendable {
  case fuel
  case charging
  case food
  case parking
  case lodging
  case shop
  case attraction
  case other
}

/// A search result returned by `GET /v1/search`.
public struct Place: Codable, Equatable, Identifiable, Sendable {
  public let id: String
  public let name: String
  public let kind: PlaceKind
  public let lat: Double
  public let lon: Double
  public let address: String?

  public init(
    id: String,
    name: String,
    kind: PlaceKind,
    lat: Double,
    lon: Double,
    address: String? = nil
  ) {
    self.id = id
    self.name = name
    self.kind = kind
    self.lat = lat
    self.lon = lon
    self.address = address
  }

  public var geoPoint: GeoPoint {
    GeoPoint(lat: lat, lon: lon)
  }
}

// MARK: - Traffic

/// Kind of traffic disruption, matching the domain enum.
public enum TrafficKind: String, Codable, CaseIterable, Sendable {
  case jam
  case accident
  case construction
  case roadClosure = "road_closure"
  case hazard
  case weather
}

/// A provider-agnostic traffic incident returned by `GET /v1/traffic`.
///
/// `source` is part of the payload so clients can respect each provider's licence and attribution.
public struct TrafficIncident: Codable, Equatable, Identifiable, Sendable {
  public let id: String
  public let kind: TrafficKind
  public let lat: Double
  public let lon: Double
  /// 1 (light) to 3 (blocked).
  public let severity: Int
  public let delayS: Int?
  public let reportedAtMs: Int64
  public let expiresAtMs: Int64
  public let source: String

  public init(
    id: String,
    kind: TrafficKind,
    lat: Double,
    lon: Double,
    severity: Int,
    delayS: Int? = nil,
    reportedAtMs: Int64,
    expiresAtMs: Int64,
    source: String
  ) {
    self.id = id
    self.kind = kind
    self.lat = lat
    self.lon = lon
    self.severity = severity
    self.delayS = delayS
    self.reportedAtMs = reportedAtMs
    self.expiresAtMs = expiresAtMs
    self.source = source
  }

  private enum CodingKeys: String, CodingKey {
    case id
    case kind
    case lat
    case lon
    case severity
    case delayS = "delay_s"
    case reportedAtMs = "reported_at_ms"
    case expiresAtMs = "expires_at_ms"
    case source
  }

  public var geoPoint: GeoPoint {
    GeoPoint(lat: lat, lon: lon, timestampMs: reportedAtMs)
  }
}

// MARK: - Charging

/// Connector standards understood by the charging service.
public enum ConnectorType: String, Codable, CaseIterable, Sendable {
  case type2
  case ccs2
  case chademo
  case nacs
  case schuko
}

/// A charging station relevant for planning.
public struct ChargingStation: Codable, Equatable, Identifiable, Sendable {
  public let id: String
  public let name: String
  public let lat: Double
  public let lon: Double
  /// Maximum power of the fastest connector, kW.
  public let powerKw: Double
  public let connectors: [ConnectorType]
  public let pricePerKwh: Double?
  public let available: Int?
  public let total: Int?

  public init(
    id: String,
    name: String,
    lat: Double,
    lon: Double,
    powerKw: Double,
    connectors: [ConnectorType],
    pricePerKwh: Double? = nil,
    available: Int? = nil,
    total: Int? = nil
  ) {
    self.id = id
    self.name = name
    self.lat = lat
    self.lon = lon
    self.powerKw = powerKw
    self.connectors = connectors
    self.pricePerKwh = pricePerKwh
    self.available = available
    self.total = total
  }

  private enum CodingKeys: String, CodingKey {
    case id
    case name
    case lat
    case lon
    case powerKw = "power_kw"
    case connectors
    case pricePerKwh = "price_per_kwh"
    case available
    case total
  }
}

/// One recommended charging stop.
public struct ChargingStop: Codable, Equatable, Identifiable, Sendable {
  public let station: ChargingStation
  /// Distance from the route start, in metres.
  public let atDistanceM: Double
  public let arrivalSocPercent: Double
  public let departureSocPercent: Double
  public let chargeMinutes: Double

  public init(
    station: ChargingStation,
    atDistanceM: Double,
    arrivalSocPercent: Double,
    departureSocPercent: Double,
    chargeMinutes: Double
  ) {
    self.station = station
    self.atDistanceM = atDistanceM
    self.arrivalSocPercent = arrivalSocPercent
    self.departureSocPercent = departureSocPercent
    self.chargeMinutes = chargeMinutes
  }

  public var id: String {
    "\(station.id)-\(Int(atDistanceM.rounded()))"
  }

  private enum CodingKeys: String, CodingKey {
    case station
    case atDistanceM = "at_distance_m"
    case arrivalSocPercent = "arrival_soc_percent"
    case departureSocPercent = "departure_soc_percent"
    case chargeMinutes = "charge_minutes"
  }
}

/// Response of `POST /v1/charging/plan`.
public struct ChargingPlan: Codable, Equatable, Sendable {
  public let stops: [ChargingStop]
  public let totalChargeMinutes: Double
  public let totalDistanceM: Double
  public let feasible: Bool

  public init(
    stops: [ChargingStop],
    totalChargeMinutes: Double,
    totalDistanceM: Double,
    feasible: Bool
  ) {
    self.stops = stops
    self.totalChargeMinutes = totalChargeMinutes
    self.totalDistanceM = totalDistanceM
    self.feasible = feasible
  }

  private enum CodingKeys: String, CodingKey {
    case stops
    case totalChargeMinutes = "total_charge_minutes"
    case totalDistanceM = "total_distance_m"
    case feasible
  }
}

/// Body of `POST /v1/charging/plan`.
///
/// `reservePercent` and `startSocPercent` are optional; the service defaults them to 10% and 80%
/// when omitted. Passing the saved vehicle's state of charge gives a more useful plan.
public struct ChargingPlanRequest: Codable, Equatable, Sendable {
  public let points: [GeoPoint]
  public let reservePercent: Double?
  public let startSocPercent: Double?

  public init(
    points: [GeoPoint],
    reservePercent: Double? = nil,
    startSocPercent: Double? = nil
  ) {
    self.points = points
    self.reservePercent = reservePercent
    self.startSocPercent = startSocPercent
  }

  private enum CodingKeys: String, CodingKey {
    case points
    case reservePercent = "reserve_percent"
    case startSocPercent = "start_soc_percent"
  }
}
