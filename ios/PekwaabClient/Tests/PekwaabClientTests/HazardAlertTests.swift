import Foundation
import XCTest

@testable import PekwaabClient

// MARK: - Decoding

final class HazardAlertDecodingTests: XCTestCase {
  private func decode(_ json: String) throws -> [HazardAlert] {
    try JSONDecoder().decode([HazardAlert].self, from: Data(json.utf8))
  }

  func testDecodesDocumentedAlert() throws {
    let json = """
      [
        {
          "hazard_id": "00000000-0000-0000-0000-000000000001",
          "kind": "pothole",
          "distance_m": 222.0,
          "bearing_deg": 90.0,
          "eta_s": 22.0
        }
      ]
      """

    let alerts = try decode(json)
    XCTAssertEqual(alerts.count, 1)

    let alert = try XCTUnwrap(alerts.first)
    XCTAssertEqual(alert.hazardID, "00000000-0000-0000-0000-000000000001")
    XCTAssertEqual(alert.id, alert.hazardID)
    XCTAssertEqual(alert.kind, .pothole)
    XCTAssertEqual(alert.distanceM, 222.0, accuracy: 1e-12)
    XCTAssertEqual(alert.bearingDeg, 90.0, accuracy: 1e-12)
    XCTAssertEqual(alert.etaS, 22.0)
  }

  func testDecodesEmptyList() throws {
    XCTAssertEqual(try decode("[]"), [])
  }

  func testMissingETADecodesAsNil() throws {
    let json = """
      [
        {
          "hazard_id": "id",
          "kind": "road_closure",
          "distance_m": 50.0,
          "bearing_deg": 12.5
        }
      ]
      """

    let alert = try XCTUnwrap(try decode(json).first)
    XCTAssertEqual(alert.kind, .roadClosure)
    XCTAssertNil(alert.etaS)
  }

  func testUnknownKindFallsBackToUnknown() throws {
    let json = """
      [
        {
          "hazard_id": "id",
          "kind": "sinkhole",
          "distance_m": 10.0,
          "bearing_deg": 180.0,
          "eta_s": 2.0
        }
      ]
      """

    let alert = try XCTUnwrap(try decode(json).first)
    XCTAssertEqual(alert.kind, .unknown)
    XCTAssertEqual(alert.distanceM, 10.0, accuracy: 1e-12)
    XCTAssertEqual(alert.etaS, 2.0)
  }
}

// MARK: - Announcement policy

final class HazardAlertTrackerTests: XCTestCase {
  private func alert(_ id: String, distance: Double) -> HazardAlert {
    HazardAlert(
      hazardID: id,
      kind: .pothole,
      distanceM: distance,
      bearingDeg: 90,
      etaS: distance / 10
    )
  }

  func testAnnouncesNearestNewAlert() {
    var tracker = HazardAlertTracker()
    let far = alert("far", distance: 400)
    let near = alert("near", distance: 120)

    let announcement = tracker.update(alerts: [far, near])

    XCTAssertEqual(announcement?.hazardID, "near")
    XCTAssertEqual(tracker.alerts, [far, near])
    XCTAssertEqual(tracker.announcedIDs, ["near"])
  }

  func testDoesNotRepeatTheSameHazard() {
    var tracker = HazardAlertTracker()
    let first = alert("hazard-1", distance: 300)

    XCTAssertEqual(tracker.update(alerts: [first])?.hazardID, "hazard-1")
    XCTAssertNil(tracker.update(alerts: [first]))
    XCTAssertEqual(tracker.announcedIDs, ["hazard-1"])
  }

  func testAnnouncesTheNextHazardAfterTheFirst() {
    var tracker = HazardAlertTracker()
    let first = alert("hazard-1", distance: 300)
    let second = alert("hazard-2", distance: 80)

    XCTAssertEqual(tracker.update(alerts: [first])?.hazardID, "hazard-1")
    XCTAssertEqual(tracker.update(alerts: [first, second])?.hazardID, "hazard-2")
    XCTAssertEqual(tracker.announcedIDs, ["hazard-1", "hazard-2"])
  }

  func testMutedTrackerKeepsAlertsWithoutAnnouncing() {
    var tracker = HazardAlertTracker(isMuted: true)
    let hazard = alert("hazard-1", distance: 250)

    XCTAssertNil(tracker.update(alerts: [hazard]))
    XCTAssertEqual(tracker.alerts, [hazard])
    XCTAssertTrue(tracker.announcedIDs.isEmpty)
  }

  func testUnmutingAnnouncesThePendingHazard() {
    var tracker = HazardAlertTracker(isMuted: true)
    let hazard = alert("hazard-1", distance: 250)

    XCTAssertNil(tracker.update(alerts: [hazard]))
    tracker.setMuted(false)

    XCTAssertEqual(tracker.update(alerts: [hazard])?.hazardID, "hazard-1")
    XCTAssertEqual(tracker.announcedIDs, ["hazard-1"])
  }

  func testResetClearsTheSessionButKeepsMute() {
    var tracker = HazardAlertTracker(isMuted: true)
    let hazard = alert("hazard-1", distance: 250)
    tracker.setMuted(false)
    XCTAssertEqual(tracker.update(alerts: [hazard])?.hazardID, "hazard-1")

    tracker.setMuted(true)
    tracker.reset()

    XCTAssertTrue(tracker.alerts.isEmpty)
    XCTAssertTrue(tracker.announcedIDs.isEmpty)
    XCTAssertTrue(tracker.isMuted)
    XCTAssertEqual(tracker.update(alerts: [hazard]), nil)
  }
}
