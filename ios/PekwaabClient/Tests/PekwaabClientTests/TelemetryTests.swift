import Foundation
import XCTest
@testable import PekwaabClient

// MARK: - Throttle

final class TelemetryThrottleTests: XCTestCase {
  private let start = Date(timeIntervalSince1970: 1_700_000_000)

  func testMissingStateOfChargeNeverSends() {
    var throttle = TelemetryThrottle()

    XCTAssertFalse(throttle.shouldSend(socPercent: nil, at: start))
    XCTAssertFalse(throttle.shouldSend(socPercent: nil, at: start.addingTimeInterval(3_600)))
  }

  func testNonFiniteStateOfChargeNeverSends() {
    var throttle = TelemetryThrottle()

    XCTAssertFalse(throttle.shouldSend(socPercent: .nan, at: start))
    XCTAssertFalse(throttle.shouldSend(socPercent: .infinity, at: start))
  }

  func testFirstStateOfChargeSendsImmediately() {
    var throttle = TelemetryThrottle()

    XCTAssertTrue(throttle.shouldSend(socPercent: 64, at: start))
  }

  func testStableStateOfChargeWaitsForTheInterval() {
    var throttle = TelemetryThrottle()

    XCTAssertTrue(throttle.shouldSend(socPercent: 64, at: start))
    XCTAssertFalse(throttle.shouldSend(socPercent: 64, at: start.addingTimeInterval(29.9)))
  }

  func testSendsAgainWhenTheIntervalElapses() {
    var throttle = TelemetryThrottle()

    XCTAssertTrue(throttle.shouldSend(socPercent: 64, at: start))
    XCTAssertTrue(throttle.shouldSend(socPercent: 64, at: start.addingTimeInterval(30)))
  }

  func testOnePointChangeBypassesTheInterval() {
    var throttle = TelemetryThrottle()

    XCTAssertTrue(throttle.shouldSend(socPercent: 64, at: start))
    XCTAssertTrue(throttle.shouldSend(socPercent: 65, at: start.addingTimeInterval(1)))
  }

  func testChangeBelowOnePointStillWaits() {
    var throttle = TelemetryThrottle()

    XCTAssertTrue(throttle.shouldSend(socPercent: 64, at: start))
    XCTAssertFalse(throttle.shouldSend(socPercent: 64.99, at: start.addingTimeInterval(1)))
  }

  func testChangeIsMeasuredFromTheLastSentSample() {
    var throttle = TelemetryThrottle()

    XCTAssertTrue(throttle.shouldSend(socPercent: 64, at: start))
    XCTAssertFalse(throttle.shouldSend(socPercent: 64.6, at: start.addingTimeInterval(1)))
    XCTAssertTrue(throttle.shouldSend(socPercent: 65, at: start.addingTimeInterval(2)))
  }

  func testChangeIsAbsoluteInBothDirections() {
    var throttle = TelemetryThrottle()

    XCTAssertTrue(throttle.shouldSend(socPercent: 64, at: start))
    XCTAssertTrue(throttle.shouldSend(socPercent: 62.9, at: start.addingTimeInterval(1)))
  }

  func testClockGoingBackwardDoesNotTriggerTheInterval() {
    var throttle = TelemetryThrottle()

    XCTAssertTrue(throttle.shouldSend(socPercent: 64, at: start))
    XCTAssertFalse(throttle.shouldSend(socPercent: 64, at: start.addingTimeInterval(-10)))
  }
}

// MARK: - HTTP

final class TelemetryHTTPTests: XCTestCase {
  private func makeSession() -> URLSession {
    let configuration = URLSessionConfiguration.ephemeral
    configuration.protocolClasses = [MockURLProtocol.self]
    return URLSession(configuration: configuration)
  }

  private func makeClient() -> PekwaabClient {
    PekwaabClient(baseURLString: "http://127.0.0.1:8080", session: makeSession())!
  }

  func testApplyTelemetryPostsTheSampleAndDecodesTheUpdatedProfile() async throws {
    MockURLProtocol.handler = { request in
      XCTAssertEqual(request.httpMethod, "POST")
      XCTAssertEqual(request.url?.path, "/v1/obd2/telemetry")
      XCTAssertEqual(request.value(forHTTPHeaderField: "Content-Type"), "application/json")

      guard let body = MockURLProtocol.bodyData(from: request),
            let json = try? JSONSerialization.jsonObject(with: body) as? [String: Any]
      else {
        XCTFail("missing request body")
        return .json("{}", status: 400)
      }
      XCTAssertEqual((json["soc_percent"] as? NSNumber)?.doubleValue, 61)
      XCTAssertEqual((json["speed_kmh"] as? NSNumber)?.doubleValue, 72)
      XCTAssertEqual((json["rpm"] as? NSNumber)?.doubleValue, 2_100)
      XCTAssertEqual((json["voltage"] as? NSNumber)?.doubleValue, 13.8)
      XCTAssertEqual(json.count, 4)

      return .json(
        """
        {
          "kind": "electric",
          "battery_kwh_usable": 60.0,
          "reference_consumption_wh_per_km": 160.0,
          "mass_kg": 1900.0,
          "drag_area": 0.62,
          "soc_percent": 61.0
        }
        """
      )
    }

    let profile = try await makeClient().applyTelemetry(
      OBD2Telemetry(socPercent: 61, speedKmh: 72, rpm: 2_100, voltage: 13.8)
    )

    XCTAssertEqual(profile?.kind, .electric)
    XCTAssertEqual(profile?.socPercent, 61)
    XCTAssertEqual(profile?.batteryKwhUsable, 60)
  }

  func testApplyTelemetryOmitsGaugesTheVehicleDidNotReport() async throws {
    MockURLProtocol.handler = { request in
      guard let body = MockURLProtocol.bodyData(from: request),
            let json = try? JSONSerialization.jsonObject(with: body) as? [String: Any]
      else {
        XCTFail("missing request body")
        return .json("{}", status: 400)
      }
      XCTAssertEqual(json.count, 1)
      XCTAssertEqual((json["soc_percent"] as? NSNumber)?.doubleValue, 55.5)
      return .json(#"{"kind":"hybrid","soc_percent":55.5}"#)
    }

    let profile = try await makeClient().applyTelemetry(OBD2Telemetry(socPercent: 55.5))

    XCTAssertEqual(profile?.kind, .hybrid)
    XCTAssertEqual(profile?.socPercent, 55.5)
  }

  func testApplyTelemetryTreats404AsNoConfiguredProfile() async throws {
    MockURLProtocol.handler = { request in
      XCTAssertEqual(request.url?.path, "/v1/obd2/telemetry")
      return .json(#"{"error":"vehicle not configured"}"#, status: 404)
    }

    let profile = try await makeClient().applyTelemetry(OBD2Telemetry(socPercent: 48))

    XCTAssertNil(profile)
  }

  func testApplyTelemetrySurfacesAnInvalidStateOfCharge() async throws {
    MockURLProtocol.handler = { _ in
      .json(#"{"error":"telemetry SoC out of range"}"#, status: 400)
    }

    do {
      _ = try await makeClient().applyTelemetry(OBD2Telemetry(socPercent: 200))
      XCTFail("expected a server error")
    } catch let error as PekwaabClientError {
      XCTAssertEqual(
        error,
        .server(status: 400, message: "telemetry SoC out of range")
      )
    } catch {
      XCTFail("unexpected error: \(error)")
    }
  }
}
