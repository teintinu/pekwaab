import XCTest
@testable import PekwaabClient

final class HazardDecodingTests: XCTestCase {
  private func decodeHazard(_ json: String) throws -> Hazard {
    try JSONDecoder().decode(Hazard.self, from: Data(json.utf8))
  }

  func testDecodesDocumentedHazard() throws {
    let json = """
      {
        "id": "00000000-0000-0000-0000-000000000001",
        "kind": "pothole",
        "lat": -23.55,
        "lon": -46.63,
        "reported_at_ms": 1730000000000,
        "expires_at_ms": 1732592000000,
        "confidence": 0.6,
        "confirmations": 2,
        "denials": 1
      }
      """

    let hazard = try decodeHazard(json)

    XCTAssertEqual(hazard.id, "00000000-0000-0000-0000-000000000001")
    XCTAssertEqual(hazard.kind, .pothole)
    XCTAssertEqual(hazard.lat, -23.55, accuracy: 1e-12)
    XCTAssertEqual(hazard.lon, -46.63, accuracy: 1e-12)
    XCTAssertEqual(hazard.reportedAtMs, 1_730_000_000_000)
    XCTAssertEqual(hazard.expiresAtMs, 1_732_592_000_000)
    XCTAssertEqual(hazard.confidence, 0.6, accuracy: 1e-12)
    XCTAssertEqual(hazard.confirmations, 2)
    XCTAssertEqual(hazard.denials, 1)
  }

  func testDecodesEveryDocumentedKind() throws {
    let rawKinds = [
      "accident",
      "hazard",
      "pothole",
      "road_closure",
      "construction",
      "stopped_vehicle",
      "flooding",
      "debris",
      "animal",
    ]

    for rawKind in rawKinds {
      let json = """
        {
          "id": "id-\(rawKind)",
          "kind": "\(rawKind)",
          "lat": 1.0,
          "lon": 2.0,
          "reported_at_ms": 1,
          "expires_at_ms": 2,
          "confidence": 0.5,
          "confirmations": 0,
          "denials": 0
        }
        """
      let hazard = try decodeHazard(json)
      XCTAssertEqual(hazard.kind.rawValue, rawKind)
    }

    XCTAssertEqual(HazardKind.allCases.count, rawKinds.count)
    XCTAssertNil(HazardKind(rawValue: "police"))
  }

  func testUnknownKindFailsClosed() {
    let json = """
      {
        "id": "id",
        "kind": "police",
        "lat": 1,
        "lon": 2,
        "reported_at_ms": 1,
        "expires_at_ms": 2,
        "confidence": 0.5,
        "confirmations": 0,
        "denials": 0
      }
      """

    XCTAssertThrowsError(try decodeHazard(json))
  }

  func testMissingRequiredFieldFails() {
    let json = """
      { "id": "id", "kind": "pothole", "lat": 1, "lon": 2 }
      """

    XCTAssertThrowsError(try decodeHazard(json))
  }

  func testHazardRoundTrips() throws {
    let hazard = Hazard(
      id: "abc",
      kind: .stoppedVehicle,
      lat: -23.5,
      lon: -46.6,
      reportedAtMs: 100,
      expiresAtMs: 200,
      confidence: 0.7,
      confirmations: 3,
      denials: 0
    )

    let data = try JSONEncoder().encode(hazard)
    let decoded = try JSONDecoder().decode(Hazard.self, from: data)
    XCTAssertEqual(decoded, hazard)
  }

  func testHazardVoteDecodesDocumentedValues() throws {
    XCTAssertEqual(try JSONDecoder().decode(HazardVote.self, from: Data(#""confirm""#.utf8)), .confirm)
    XCTAssertEqual(try JSONDecoder().decode(HazardVote.self, from: Data(#""deny""#.utf8)), .deny)
  }
}
