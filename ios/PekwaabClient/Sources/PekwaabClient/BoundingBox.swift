import Foundation

/// A geographic bounding box in the order the API expects: `minLon,minLat,maxLon,maxLat`.
public struct BoundingBox: Equatable, Sendable {
  public let minLat: Double
  public let minLon: Double
  public let maxLat: Double
  public let maxLon: Double

  public init(minLat: Double, minLon: Double, maxLat: Double, maxLon: Double) {
    self.minLat = minLat
    self.minLon = minLon
    self.maxLat = maxLat
    self.maxLon = maxLon
  }

  /// A square-ish box around a point, used for "nearby hazards".
  ///
  /// The longitude delta is widened by `1 / cos(latitude)` so the box stays roughly
  /// `radiusMeters` wide at any latitude. It is clamped at the poles and antimeridian.
  public init(centerLatitude: Double, centerLongitude: Double, radiusMeters: Double) {
    let metersPerDegree = 111_320.0
    let latitudeDelta = radiusMeters / metersPerDegree
    let latitudeRadians = centerLatitude * Double.pi / 180
    let cosine = max(cos(latitudeRadians), 0.01)
    let longitudeDelta = radiusMeters / (metersPerDegree * cosine)

    minLat = max(-90, centerLatitude - latitudeDelta)
    maxLat = min(90, centerLatitude + latitudeDelta)
    minLon = max(-180, centerLongitude - longitudeDelta)
    maxLon = min(180, centerLongitude + longitudeDelta)
  }

  /// Value of the `bbox` query item. Fixed-point formatting is locale independent.
  public var queryValue: String {
    let values = [minLon, minLat, maxLon, maxLat]
    return values.map { String(format: "%.6f", $0) }.joined(separator: ",")
  }
}
