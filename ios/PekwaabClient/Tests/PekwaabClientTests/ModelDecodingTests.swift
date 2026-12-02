import XCTest
@testable import PekwaabClient

final class ModelDecodingTests: XCTestCase {
  func testDecodesDocumentedVehicleProfile() throws {
    let json = """
      {
        "kind": "electric",
        "battery_kwh_usable": 60.0,
        "reference_consumption_wh_per_km": 160.0,
        "fuel_l_per_100km": null,
        "tank_liters": null,
        "mass_kg": 1900.0,
        "drag_area": 0.62,
        "battery_soc_percent": 72.0
      }
      """

    let profile = try JSONDecoder().decode(VehicleProfile.self, from: Data(json.utf8))
    XCTAssertEqual(profile.kind, .electric)
    XCTAssertEqual(profile.batteryKwhUsable, 60.0)
    XCTAssertEqual(profile.referenceConsumptionWhPerKm, 160.0)
    XCTAssertNil(profile.fuelLPer100km)
    XCTAssertNil(profile.tankLiters)
    XCTAssertEqual(profile.massKg, 1900.0)
    XCTAssertEqual(profile.dragArea, 0.62)
    XCTAssertEqual(profile.socPercent, 72.0)
  }

  func testAcceptsServiceSocFieldName() throws {
    let json = """
      { "kind": "hybrid", "mass_kg": 1900, "drag_area": 0.62, "soc_percent": 55.5 }
      """

    let profile = try JSONDecoder().decode(VehicleProfile.self, from: Data(json.utf8))
    XCTAssertEqual(profile.kind, .hybrid)
    XCTAssertEqual(profile.socPercent, 55.5)
  }

  func testEncodesBothSocFieldNames() throws {
    let profile = VehicleProfile(kind: .electric, massKg: 1900, dragArea: 0.62, socPercent: 72)
    let data = try JSONEncoder().encode(profile)
    let object = try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [String: Any])

    XCTAssertEqual(object["battery_soc_percent"] as? Double, 72)
    XCTAssertEqual(object["soc_percent"] as? Double, 72)
  }

  func testEncodesKindAsSnakeCase() throws {
    let profile = VehicleProfile(kind: .combustion)
    let data = try JSONEncoder().encode(profile)
    let object = try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [String: Any])

    XCTAssertEqual(object["kind"] as? String, "combustion")
  }

  func testDecodesDocumentedTripEstimate() throws {
    let json = """
      {
        "distance_m": 12345.6,
        "duration_s": 900,
        "average_speed_kmh": 49.4,
        "energy_wh": 2100.0,
        "fuel_liters": null,
        "breakdown": { "rolling_wh": 800, "aero_wh": 700, "grade_wh": 300, "aux_wh": 300 },
        "altitude_gain_m": 120.0
      }
      """

    let estimate = try JSONDecoder().decode(TripEstimate.self, from: Data(json.utf8))

    XCTAssertEqual(estimate.distanceM, 12_345.6)
    XCTAssertEqual(estimate.durationS, 900)
    XCTAssertEqual(estimate.averageSpeedKmh, 49.4)
    XCTAssertEqual(estimate.energyWh, 2100)
    XCTAssertNil(estimate.fuelLiters)
    XCTAssertEqual(estimate.breakdown, EnergyBreakdown(
      rollingWh: 800, aeroWh: 700, gradeWh: 300, auxWh: 300))
    XCTAssertEqual(estimate.altitudeGainM, 120)
  }

  func testDecodesFuelEstimate() throws {
    let json = """
      {
        "distance_m": 1000,
        "duration_s": 60,
        "average_speed_kmh": 60,
        "energy_wh": null,
        "fuel_liters": 1.4,
        "breakdown": { "rolling_wh": 10, "aero_wh": 20, "grade_wh": -5, "aux_wh": 5 },
        "altitude_gain_m": 0
      }
      """

    let estimate = try JSONDecoder().decode(TripEstimate.self, from: Data(json.utf8))
    XCTAssertNil(estimate.energyWh)
    XCTAssertEqual(estimate.fuelLiters, 1.4)
    XCTAssertEqual(estimate.breakdown.gradeWh, -5)
  }

  func testTripPointRoundTripsWithSnakeCase() throws {
    let point = TripPoint(lat: -23.55, lon: -46.63, altitudeM: 760, timestampMs: 1_730_000_000_000)
    let data = try JSONEncoder().encode(point)
    let object = try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [String: Any])

    XCTAssertEqual(object["lat"] as? Double, -23.55)
    XCTAssertEqual(object["lon"] as? Double, -46.63)
    XCTAssertEqual(object["altitude_m"] as? Double, 760)
    XCTAssertEqual(object["timestamp_ms"] as? Int64, 1_730_000_000_000)

    let decoded = try JSONDecoder().decode(TripPoint.self, from: data)
    XCTAssertEqual(decoded, point)
  }

  func testVehicleKindRoundTripsDocumentedValues() throws {
    for kind in VehicleKind.allCases {
      let data = try JSONEncoder().encode(VehicleProfile(kind: kind))
      let decoded = try JSONDecoder().decode(VehicleProfile.self, from: data)
      XCTAssertEqual(decoded.kind, kind)
    }
  }
}
