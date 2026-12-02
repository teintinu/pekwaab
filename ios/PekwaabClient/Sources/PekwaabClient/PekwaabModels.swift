import Foundation

// MARK: - Health

/// Response of `GET /health`.
public struct HealthStatus: Codable, Equatable, Sendable {
  public let status: String
  public let version: String

  public init(status: String, version: String) {
    self.status = status
    self.version = version
  }
}

// MARK: - Vehicle

/// Powertrain family, matching the domain enum.
public enum VehicleKind: String, Codable, CaseIterable, Sendable {
  case electric
  case combustion
  case hybrid
}

/// The vehicle profile exchanged with `GET/PUT /v1/vehicle`.
///
/// `docs/API.md` names the state of charge `battery_soc_percent`, while the current axum service
/// serialises the domain field as `soc_percent`. The decoder accepts either, and the encoder emits
/// both so the client works against the documented contract and the running service.
public struct VehicleProfile: Codable, Equatable, Sendable {
  public var kind: VehicleKind
  public var batteryKwhUsable: Double?
  public var referenceConsumptionWhPerKm: Double?
  public var fuelLPer100km: Double?
  public var tankLiters: Double?
  public var massKg: Double?
  public var dragArea: Double?
  public var socPercent: Double?

  public init(
    kind: VehicleKind = .electric,
    batteryKwhUsable: Double? = nil,
    referenceConsumptionWhPerKm: Double? = nil,
    fuelLPer100km: Double? = nil,
    tankLiters: Double? = nil,
    massKg: Double? = nil,
    dragArea: Double? = nil,
    socPercent: Double? = nil
  ) {
    self.kind = kind
    self.batteryKwhUsable = batteryKwhUsable
    self.referenceConsumptionWhPerKm = referenceConsumptionWhPerKm
    self.fuelLPer100km = fuelLPer100km
    self.tankLiters = tankLiters
    self.massKg = massKg
    self.dragArea = dragArea
    self.socPercent = socPercent
  }

  private enum CodingKeys: String, CodingKey {
    case kind
    case batteryKwhUsable = "battery_kwh_usable"
    case referenceConsumptionWhPerKm = "reference_consumption_wh_per_km"
    case fuelLPer100km = "fuel_l_per_100km"
    case tankLiters = "tank_liters"
    case massKg = "mass_kg"
    case dragArea = "drag_area"
    case socPercent = "battery_soc_percent"
    case socPercentServer = "soc_percent"
  }

  public init(from decoder: any Decoder) throws {
    let container = try decoder.container(keyedBy: CodingKeys.self)
    kind = try container.decode(VehicleKind.self, forKey: .kind)
    batteryKwhUsable = try container.decodeIfPresent(Double.self, forKey: .batteryKwhUsable)
    referenceConsumptionWhPerKm = try container.decodeIfPresent(
      Double.self, forKey: .referenceConsumptionWhPerKm)
    fuelLPer100km = try container.decodeIfPresent(Double.self, forKey: .fuelLPer100km)
    tankLiters = try container.decodeIfPresent(Double.self, forKey: .tankLiters)
    massKg = try container.decodeIfPresent(Double.self, forKey: .massKg)
    dragArea = try container.decodeIfPresent(Double.self, forKey: .dragArea)
    let documentedSoc = try container.decodeIfPresent(Double.self, forKey: .socPercent)
    let serviceSoc = try container.decodeIfPresent(Double.self, forKey: .socPercentServer)
    socPercent = documentedSoc ?? serviceSoc
  }

  public func encode(to encoder: any Encoder) throws {
    var container = encoder.container(keyedBy: CodingKeys.self)
    try container.encode(kind, forKey: .kind)
    try container.encodeIfPresent(batteryKwhUsable, forKey: .batteryKwhUsable)
    try container.encodeIfPresent(referenceConsumptionWhPerKm, forKey: .referenceConsumptionWhPerKm)
    try container.encodeIfPresent(fuelLPer100km, forKey: .fuelLPer100km)
    try container.encodeIfPresent(tankLiters, forKey: .tankLiters)
    try container.encodeIfPresent(massKg, forKey: .massKg)
    try container.encodeIfPresent(dragArea, forKey: .dragArea)
    try container.encodeIfPresent(socPercent, forKey: .socPercent)
    try container.encodeIfPresent(socPercent, forKey: .socPercentServer)
  }
}

// MARK: - Trips

/// One GPS fix sent to `POST /v1/trips/estimate`.
public struct TripPoint: Codable, Equatable, Sendable {
  public let lat: Double
  public let lon: Double
  public let altitudeM: Double?
  public let timestampMs: Int64

  public init(lat: Double, lon: Double, altitudeM: Double?, timestampMs: Int64) {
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
}

public struct TripEstimateRequest: Codable, Equatable, Sendable {
  public let points: [TripPoint]

  public init(points: [TripPoint]) {
    self.points = points
  }
}

/// Per-phenomenon energy split in watt-hours. `gradeWh` is negative on descents.
public struct EnergyBreakdown: Codable, Equatable, Sendable {
  public let rollingWh: Double
  public let aeroWh: Double
  public let gradeWh: Double
  public let auxWh: Double

  public init(rollingWh: Double, aeroWh: Double, gradeWh: Double, auxWh: Double) {
    self.rollingWh = rollingWh
    self.aeroWh = aeroWh
    self.gradeWh = gradeWh
    self.auxWh = auxWh
  }

  private enum CodingKeys: String, CodingKey {
    case rollingWh = "rolling_wh"
    case aeroWh = "aero_wh"
    case gradeWh = "grade_wh"
    case auxWh = "aux_wh"
  }
}

/// Response of `POST /v1/trips/estimate`.
///
/// `energyWh` is set for electric/hybrid profiles, `fuelLiters` for combustion/hybrid ones.
/// `socAfterPercent` is computed by the service when the profile has a usable battery capacity and
/// state of charge; it is optional because it is absent for fuel-only trips.
public struct TripEstimate: Codable, Equatable, Sendable {
  public let distanceM: Double
  public let durationS: Double
  public let averageSpeedKmh: Double
  public let energyWh: Double?
  public let fuelLiters: Double?
  public let breakdown: EnergyBreakdown
  public let altitudeGainM: Double
  public let socAfterPercent: Double?

  public init(
    distanceM: Double,
    durationS: Double,
    averageSpeedKmh: Double,
    energyWh: Double?,
    fuelLiters: Double?,
    breakdown: EnergyBreakdown,
    altitudeGainM: Double,
    socAfterPercent: Double? = nil
  ) {
    self.distanceM = distanceM
    self.durationS = durationS
    self.averageSpeedKmh = averageSpeedKmh
    self.energyWh = energyWh
    self.fuelLiters = fuelLiters
    self.breakdown = breakdown
    self.altitudeGainM = altitudeGainM
    self.socAfterPercent = socAfterPercent
  }

  private enum CodingKeys: String, CodingKey {
    case distanceM = "distance_m"
    case durationS = "duration_s"
    case averageSpeedKmh = "average_speed_kmh"
    case energyWh = "energy_wh"
    case fuelLiters = "fuel_liters"
    case breakdown
    case altitudeGainM = "altitude_gain_m"
    case socAfterPercent = "soc_after_percent"
  }
}

// MARK: - Hazards

/// Kinds of community hazard. `police` is deliberately absent, as in the domain.
public enum HazardKind: String, Codable, CaseIterable, Sendable {
  case accident
  case hazard
  case pothole
  case roadClosure = "road_closure"
  case construction
  case stoppedVehicle = "stopped_vehicle"
  case flooding
  case debris
  case animal
}

/// A community road hazard returned by `GET /v1/hazards`.
public struct Hazard: Codable, Equatable, Identifiable, Sendable {
  public let id: String
  public let kind: HazardKind
  public let lat: Double
  public let lon: Double
  public let reportedAtMs: Int64
  public let expiresAtMs: Int64
  public let confidence: Double
  public let confirmations: Int
  public let denials: Int

  public init(
    id: String,
    kind: HazardKind,
    lat: Double,
    lon: Double,
    reportedAtMs: Int64,
    expiresAtMs: Int64,
    confidence: Double,
    confirmations: Int,
    denials: Int
  ) {
    self.id = id
    self.kind = kind
    self.lat = lat
    self.lon = lon
    self.reportedAtMs = reportedAtMs
    self.expiresAtMs = expiresAtMs
    self.confidence = confidence
    self.confirmations = confirmations
    self.denials = denials
  }

  private enum CodingKeys: String, CodingKey {
    case id
    case kind
    case lat
    case lon
    case reportedAtMs = "reported_at_ms"
    case expiresAtMs = "expires_at_ms"
    case confidence
    case confirmations
    case denials
  }
}

/// Kind of a proximity alert returned by `GET /v1/alerts`.
///
/// Unlike ``HazardKind`` this enum is forward compatible: a kind this client does not know yet
/// decodes as ``unknown`` instead of failing the whole alert list.
public enum HazardAlertKind: String, Codable, CaseIterable, Sendable {
  case accident
  case hazard
  case pothole
  case roadClosure = "road_closure"
  case construction
  case stoppedVehicle = "stopped_vehicle"
  case flooding
  case debris
  case animal
  case unknown

  public init(from decoder: any Decoder) throws {
    let raw = try decoder.singleValueContainer().decode(String.self)
    self = HazardAlertKind(rawValue: raw) ?? .unknown
  }
}

/// One hazard ahead of the driver, as returned by `GET /v1/alerts`.
///
/// The service already applies the look-ahead/heading filtering and returns at most five alerts,
/// nearest first. `eta_s` is optional because it is derived from the optional `speed_mps`; the
/// other fields are always present.
public struct HazardAlert: Codable, Equatable, Identifiable, Sendable {
  public var id: String { hazardID }

  public let hazardID: String
  public let kind: HazardAlertKind
  public let distanceM: Double
  public let bearingDeg: Double
  public let etaS: Double?

  public init(
    hazardID: String,
    kind: HazardAlertKind,
    distanceM: Double,
    bearingDeg: Double,
    etaS: Double? = nil
  ) {
    self.hazardID = hazardID
    self.kind = kind
    self.distanceM = distanceM
    self.bearingDeg = bearingDeg
    self.etaS = etaS
  }

  private enum CodingKeys: String, CodingKey {
    case hazardID = "hazard_id"
    case kind
    case distanceM = "distance_m"
    case bearingDeg = "bearing_deg"
    case etaS = "eta_s"
  }

  public init(from decoder: any Decoder) throws {
    let container = try decoder.container(keyedBy: CodingKeys.self)
    hazardID = try container.decode(String.self, forKey: .hazardID)
    kind = try container.decode(HazardAlertKind.self, forKey: .kind)
    distanceM = try container.decode(Double.self, forKey: .distanceM)
    bearingDeg = try container.decode(Double.self, forKey: .bearingDeg)
    etaS = try container.decodeIfPresent(Double.self, forKey: .etaS)
  }
}

public enum HazardVote: String, Codable, CaseIterable, Sendable {
  case confirm
  case deny
}

public struct HazardVoteRequest: Codable, Equatable, Sendable {
  public let vote: HazardVote

  public init(vote: HazardVote) {
    self.vote = vote
  }
}

/// Body of `POST /v1/hazards`. The optional altitude/timestamp let the domain account for climbs
/// and keep the report time when the server clock differs; the service defaults the timestamp.
public struct HazardReportRequest: Codable, Equatable, Sendable {
  public let kind: HazardKind
  public let lat: Double
  public let lon: Double
  public let altitudeM: Double?
  public let timestampMs: Int64?

  public init(
    kind: HazardKind,
    lat: Double,
    lon: Double,
    altitudeM: Double? = nil,
    timestampMs: Int64? = nil
  ) {
    self.kind = kind
    self.lat = lat
    self.lon = lon
    self.altitudeM = altitudeM
    self.timestampMs = timestampMs
  }

  private enum CodingKeys: String, CodingKey {
    case kind
    case lat
    case lon
    case altitudeM = "altitude_m"
    case timestampMs = "timestamp_ms"
  }
}
