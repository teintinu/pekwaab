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

  /// A box that contains every point, or `nil` for an empty list.
  public init?(containing points: [GeoPoint]) {
    guard let first = points.first else { return nil }
    var lowestLat = first.lat
    var lowestLon = first.lon
    var highestLat = first.lat
    var highestLon = first.lon
    for point in points.dropFirst() {
      lowestLat = min(lowestLat, point.lat)
      lowestLon = min(lowestLon, point.lon)
      highestLat = max(highestLat, point.lat)
      highestLon = max(highestLon, point.lon)
    }
    self.init(
      minLat: max(-90, lowestLat),
      minLon: max(-180, lowestLon),
      maxLat: min(90, highestLat),
      maxLon: min(180, highestLon)
    )
  }

  /// Value of the `bbox` query item. Fixed-point formatting is locale independent.
  public var queryValue: String {
    let values = [minLon, minLat, maxLon, maxLat]
    return values.map { String(format: "%.6f", $0) }.joined(separator: ",")
  }

  /// Grows the box by roughly `meters` on every side.
  ///
  /// The longitude padding is widened by `1 / cos(latitude)` so the corridor keeps its width away
  /// from the equator, and results are clamped to valid coordinates.
  public func expanded(byMeters meters: Double) -> BoundingBox {
    let metersPerDegree = 111_320.0
    let latitudeDelta = meters / metersPerDegree
    let centerLatitude = (minLat + maxLat) / 2
    let cosine = max(cos(centerLatitude * Double.pi / 180), 0.01)
    let longitudeDelta = meters / (metersPerDegree * cosine)
    return BoundingBox(
      minLat: max(-90, minLat - latitudeDelta),
      minLon: max(-180, minLon - longitudeDelta),
      maxLat: min(90, maxLat + latitudeDelta),
      maxLon: min(180, maxLon + longitudeDelta)
    )
  }
}
