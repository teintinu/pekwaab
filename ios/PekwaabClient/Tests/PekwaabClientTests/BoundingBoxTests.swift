import XCTest
@testable import PekwaabClient

final class BoundingBoxTests: XCTestCase {
  func testQueryValueUsesLonLatOrderWithFixedFormatting() {
    let box = BoundingBox(minLat: 10, minLon: 20, maxLat: 30, maxLon: 40)
    XCTAssertEqual(box.queryValue, "20.000000,10.000000,40.000000,30.000000")
  }

  func testRadiusBoxWrapsCenter() throws {
    let centerLatitude = -23.55
    let centerLongitude = -46.63
    let box = BoundingBox(
      centerLatitude: centerLatitude,
      centerLongitude: centerLongitude,
      radiusMeters: 2_000
    )

    XCTAssertLessThan(box.minLat, centerLatitude)
    XCTAssertGreaterThan(box.maxLat, centerLatitude)
    XCTAssertLessThan(box.minLon, centerLongitude)
    XCTAssertGreaterThan(box.maxLon, centerLongitude)

    // 2000 m is roughly 0.018 degrees of latitude.
    XCTAssertEqual(box.maxLat - box.minLat, 0.0359, accuracy: 0.002)
    // Around 24 degrees south a degree of longitude is shorter, so the box must be wider.
    XCTAssertGreaterThan(box.maxLon - box.minLon, box.maxLat - box.minLat)
  }

  func testRadiusBoxClampsAtPoles() {
    let north = BoundingBox(centerLatitude: 89.999, centerLongitude: 179.999, radiusMeters: 100_000)
    XCTAssertEqual(north.maxLat, 90)
    XCTAssertEqual(north.maxLon, 180)

    let south = BoundingBox(centerLatitude: -89.999, centerLongitude: -179.999, radiusMeters: 100_000)
    XCTAssertEqual(south.minLat, -90)
    XCTAssertEqual(south.minLon, -180)
  }
}
