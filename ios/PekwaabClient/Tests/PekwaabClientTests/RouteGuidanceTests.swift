import Foundation
import XCTest

@testable import PekwaabClient

// MARK: - Fixtures

private enum GuidanceFixtures {
  /// Metres per degree of latitude for the earth radius used by `GeoPoint.distanceMeters`.
  static let metresPerDegree = 111_194.93

  static func point(atMeters metres: Double, eastMeters: Double = 0) -> GeoPoint {
    GeoPoint(
      lat: metres / metresPerDegree,
      lon: eastMeters / metresPerDegree
    )
  }

  /// A north-going route whose vertex spacing and steps line up with the requested distances.
  static func route(
    stepDistances: [Double],
    maneuvers: [RouteManeuver],
    modifiers: [RouteModifier?] = [],
    total: Double? = nil
  ) -> Route {
    let totalDistance = total ?? stepDistances.reduce(0, +)
    var geometry = stride(from: 0.0, through: totalDistance, by: 50).map { point(atMeters: $0) }
    if geometry.last.map({ abs($0.lat * metresPerDegree - totalDistance) > 0.01 }) ?? true {
      geometry.append(point(atMeters: totalDistance))
    }

    let steps = stepDistances.indices.map { index in
      RouteStep(
        instruction: "Step \(index)",
        maneuver: maneuvers[index],
        modifier: modifiers.indices.contains(index) ? modifiers[index] : nil,
        roadName: "Rua \(index)",
        distanceM: stepDistances[index],
        durationS: stepDistances[index] / 10
      )
    }
    return Route(
      geometry: geometry,
      distanceM: totalDistance,
      durationS: totalDistance / 10,
      steps: steps
    )
  }

  /// depart 500 m, turn 500 m, arrive at 1 000 m.
  static func standardRoute() -> Route {
    route(
      stepDistances: [500, 500, 0],
      maneuvers: [.depart, .turn, .arrive],
      modifiers: [nil, .right, nil]
    )
  }
}

// MARK: - Step decoding

final class RouteStepDecodingTests: XCTestCase {
  func testDecodesDocumentedSteps() throws {
    let json = """
      {
        "geometry": [
          {"lat": -23.55, "lon": -46.63, "timestamp_ms": 0},
          {"lat": -23.50, "lon": -46.60, "timestamp_ms": 1000}
        ],
        "distance_m": 1000.0,
        "duration_s": 90.0,
        "steps": [
          {
            "instruction": "Turn right onto Rua A",
            "maneuver": "turn",
            "modifier": "right",
            "road_name": "Rua A",
            "distance_m": 500.0,
            "duration_s": 60.0
          },
          {
            "instruction": "You have arrived",
            "maneuver": "arrive",
            "distance_m": 0.0,
            "duration_s": 0.0
          }
        ]
      }
      """

    let route = try JSONDecoder().decode(Route.self, from: Data(json.utf8))

    XCTAssertEqual(route.steps.count, 2)
    let turn = route.steps[0]
    XCTAssertEqual(turn.instruction, "Turn right onto Rua A")
    XCTAssertEqual(turn.maneuver, .turn)
    XCTAssertEqual(turn.modifier, .right)
    XCTAssertEqual(turn.roadName, "Rua A")
    XCTAssertEqual(turn.distanceM, 500)
    XCTAssertEqual(turn.durationS, 60)

    let arrival = route.steps[1]
    XCTAssertEqual(arrival.maneuver, .arrive)
    XCTAssertNil(arrival.modifier)
    XCTAssertNil(arrival.roadName)
    XCTAssertEqual(arrival.distanceM, 0)
  }

  func testMissingStepsModifierAndRoadNameAreTolerated() throws {
    let json = """
      {
        "geometry": [{"lat": 0, "lon": 0, "timestamp_ms": 0}, {"lat": 0.01, "lon": 0, "timestamp_ms": 0}],
        "distance_m": 1112.0,
        "duration_s": 60.0,
        "steps": [
          {"instruction": "Head north", "maneuver": "depart", "distance_m": 1112.0}
        ]
      }
      """

    let route = try JSONDecoder().decode(Route.self, from: Data(json.utf8))
    XCTAssertEqual(route.steps.count, 1)
    XCTAssertNil(route.steps[0].modifier)
    XCTAssertNil(route.steps[0].roadName)

    let withoutSteps = try JSONDecoder().decode(
      Route.self,
      from: Data(
        """
        {
          "geometry": [{"lat": 0, "lon": 0, "timestamp_ms": 0}, {"lat": 0.01, "lon": 0, "timestamp_ms": 0}],
          "distance_m": 1112.0,
          "duration_s": 60.0
        }
        """.utf8
      )
    )
    XCTAssertEqual(withoutSteps.steps, [])
  }

  func testNullStepsDecodeAsAnEmptyList() throws {
    let json = """
      {
        "geometry": [{"lat": 0, "lon": 0, "timestamp_ms": 0}, {"lat": 0.01, "lon": 0, "timestamp_ms": 0}],
        "distance_m": 1112.0,
        "duration_s": 60.0,
        "steps": null
      }
      """

    let route = try JSONDecoder().decode(Route.self, from: Data(json.utf8))
    XCTAssertEqual(route.steps, [])
  }

  func testUnknownManeuverAndModifierAreTolerated() throws {
    let json = """
      {
        "instruction": "Use the teleporter",
        "maneuver": "teleport",
        "modifier": "sideways",
        "road_name": "  ",
        "distance_m": 10.0,
        "duration_s": 2.0
      }
      """

    let step = try JSONDecoder().decode(RouteStep.self, from: Data(json.utf8))
    XCTAssertEqual(step.maneuver, .unknown)
    XCTAssertNil(step.modifier)
    XCTAssertNil(step.roadName)
    XCTAssertEqual(step.instruction, "Use the teleporter")
  }

  func testEveryManeuverAndModifierRoundTripsThroughItsRawValue() throws {
    for maneuver in RouteManeuver.allCases {
      let step = RouteStep(instruction: "Test", maneuver: maneuver, distanceM: 1)
      let data = try JSONEncoder().encode(step)
      let object = try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [String: Any])
      XCTAssertEqual(object["maneuver"] as? String, maneuver.rawValue)
      XCTAssertEqual(try JSONDecoder().decode(RouteStep.self, from: data).maneuver, maneuver)
    }

    for modifier in RouteModifier.allCases {
      let step = RouteStep(
        instruction: "Test",
        maneuver: .turn,
        modifier: modifier,
        distanceM: 1
      )
      let data = try JSONEncoder().encode(step)
      let object = try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [String: Any])
      XCTAssertEqual(object["modifier"] as? String, modifier.rawValue)
      XCTAssertEqual(try JSONDecoder().decode(RouteStep.self, from: data).modifier, modifier)
    }
  }

  func testRouteWithStepsRoundTripsWithSnakeCaseKeys() throws {
    let route = GuidanceFixtures.standardRoute()
    let data = try JSONEncoder().encode(route)
    let object = try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [String: Any])
    let steps = try XCTUnwrap(object["steps"] as? [[String: Any]])

    XCTAssertEqual(steps.count, 3)
    XCTAssertEqual(steps[1]["maneuver"] as? String, "turn")
    XCTAssertEqual(steps[1]["modifier"] as? String, "right")
    XCTAssertEqual(steps[1]["road_name"] as? String, "Rua 1")
    XCTAssertEqual(steps[1]["distance_m"] as? Double, 500)
    XCTAssertEqual(try JSONDecoder().decode(Route.self, from: data), route)
  }
}

// MARK: - Guidance math

final class RouteGuidanceTests: XCTestCase {
  private let accuracy = 1.0

  func testTravelledDistanceAtStartIsZero() {
    let guidance = RouteGuidance(route: GuidanceFixtures.standardRoute())
    XCTAssertEqual(
      guidance.travelledDistanceM(from: GuidanceFixtures.point(atMeters: 0)),
      0,
      accuracy: accuracy
    )
  }

  func testTravelledDistanceProjectsOntoThePolyline() {
    let guidance = RouteGuidance(route: GuidanceFixtures.standardRoute())
    XCTAssertEqual(
      guidance.travelledDistanceM(from: GuidanceFixtures.point(atMeters: 620)),
      620,
      accuracy: accuracy
    )
  }

  func testTravelledDistanceClampsAfterTheEnd() {
    let guidance = RouteGuidance(route: GuidanceFixtures.standardRoute())
    XCTAssertEqual(
      guidance.travelledDistanceM(from: GuidanceFixtures.point(atMeters: 1_400)),
      1_000,
      accuracy: accuracy
    )
  }

  func testOffRoutePositionProjectsSidewaysOntoTheRoute() {
    let guidance = RouteGuidance(route: GuidanceFixtures.standardRoute())
    let beside = GuidanceFixtures.point(atMeters: 250, eastMeters: 50)
    XCTAssertEqual(guidance.travelledDistanceM(from: beside), 250, accuracy: accuracy)
  }

  func testCurrentAndNextStepFollowStepDistances() throws {
    let guidance = RouteGuidance(route: GuidanceFixtures.standardRoute())
    let progress = guidance.progress(at: GuidanceFixtures.point(atMeters: 620))

    XCTAssertEqual(progress.currentStepIndex, 1)
    XCTAssertEqual(progress.nextStepIndex, 2)
    XCTAssertEqual(try XCTUnwrap(progress.distanceToNextStepM), 380, accuracy: 0.5)
    XCTAssertEqual(progress.remainingDistanceM, 380, accuracy: accuracy)
    XCTAssertFalse(progress.isArrived)
  }

  func testExactStepBoundaryBelongsToTheNextStep() throws {
    let guidance = RouteGuidance(route: GuidanceFixtures.standardRoute())
    let progress = guidance.progress(at: GuidanceFixtures.point(atMeters: 500))

    XCTAssertEqual(progress.currentStepIndex, 1)
    XCTAssertEqual(progress.nextStepIndex, 2)
    XCTAssertEqual(try XCTUnwrap(progress.distanceToNextStepM), 500, accuracy: 0.5)
  }

  func testGuidanceStartAnnouncesTheCurrentStepOnlyOnce() {
    var guidance = RouteGuidance(route: GuidanceFixtures.standardRoute())
    let first = guidance.announcements(at: GuidanceFixtures.point(atMeters: 0))
    XCTAssertEqual(first, [.guidanceStarted(stepIndex: 0)])

    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 10)), [])
    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 20)), [])
    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 100)), [])
  }

  func testStepChangeAnnouncesEachStepOnlyOnce() {
    var guidance = RouteGuidance(route: GuidanceFixtures.standardRoute())

    XCTAssertEqual(
      guidance.announcements(at: GuidanceFixtures.point(atMeters: 10)),
      [.guidanceStarted(stepIndex: 0)]
    )
    XCTAssertEqual(
      guidance.announcements(at: GuidanceFixtures.point(atMeters: 510)),
      [.stepChanged(stepIndex: 1)]
    )
    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 520)), [])

    // Reversing into an already-announced step must not repeat it.
    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 10)), [])
    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 510)), [])
  }

  func testApproachWarningFiresAtThreeHundredMetresOnlyOnce() {
    var guidance = RouteGuidance(route: GuidanceFixtures.standardRoute())

    XCTAssertEqual(
      guidance.announcements(at: GuidanceFixtures.point(atMeters: 0)),
      [.guidanceStarted(stepIndex: 0)]
    )
    // 350 m before the second step: too early.
    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 150)), [])
    // Within 300 m: one advance warning.
    let warned = guidance.announcements(at: GuidanceFixtures.point(atMeters: 210))
    XCTAssertEqual(warned.count, 1)
    guard case .approachingTurn(let stepIndex, let distance) = warned.first else {
      return XCTFail("expected an approach warning, got \(warned)")
    }
    XCTAssertEqual(stepIndex, 1)
    XCTAssertEqual(distance, 290, accuracy: 1)
    // Later fixes inside the same window must not repeat the warning.
    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 220)), [])
    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 260)), [])
  }

  func testArrivalIsAnnouncedOnlyOnce() {
    var guidance = RouteGuidance(route: GuidanceFixtures.standardRoute())

    XCTAssertEqual(
      guidance.announcements(at: GuidanceFixtures.point(atMeters: 0)),
      [.guidanceStarted(stepIndex: 0)]
    )
    XCTAssertEqual(
      guidance.announcements(at: GuidanceFixtures.point(atMeters: 510)),
      [.stepChanged(stepIndex: 1)]
    )
    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 900)), [])
    XCTAssertEqual(
      guidance.announcements(at: GuidanceFixtures.point(atMeters: 990)),
      [.arrived]
    )
    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 1_000)), [])
    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 990)), [])
  }

  func testProgressMarksArrivalAndTheFinalStep() {
    let guidance = RouteGuidance(route: GuidanceFixtures.standardRoute())
    let progress = guidance.progress(at: GuidanceFixtures.point(atMeters: 1_000))

    XCTAssertTrue(progress.isArrived)
    XCTAssertEqual(progress.currentStepIndex, 2)
    XCTAssertNil(progress.nextStepIndex)
    XCTAssertNil(progress.distanceToNextStepM)
  }

  func testRouteWithoutStepsProducesNoAnnouncements() {
    let route = Route(
      geometry: [
        GuidanceFixtures.point(atMeters: 0),
        GuidanceFixtures.point(atMeters: 500),
      ],
      distanceM: 500,
      durationS: 50
    )
    var guidance = RouteGuidance(route: route)

    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 100)), [])
    XCTAssertNil(guidance.progress(at: GuidanceFixtures.point(atMeters: 100)).currentStepIndex)
    XCTAssertEqual(
      guidance.travelledDistanceM(from: GuidanceFixtures.point(atMeters: 100)),
      100,
      accuracy: accuracy
    )
  }

  func testSinglePointRouteDoesNotCrash() {
    let route = Route(
      geometry: [GuidanceFixtures.point(atMeters: 0)],
      distanceM: 0,
      durationS: 0
    )
    var guidance = RouteGuidance(route: route)

    XCTAssertEqual(guidance.travelledDistanceM(from: GuidanceFixtures.point(atMeters: 10)), 0)
    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 10)), [])
  }

  func testDrivingTheWholeRouteNeverRepeatsAnAnnouncement() {
    var guidance = RouteGuidance(route: GuidanceFixtures.standardRoute())
    var instructionSteps: [Int] = []
    var approachSteps: [Int] = []
    var arrivals = 0

    let samples = Array(stride(from: 0.0, through: 1_000.0, by: 10))
      + Array(stride(from: 1_000.0, through: 0.0, by: -10))
    for metres in samples {
      for announcement in guidance.announcements(at: GuidanceFixtures.point(atMeters: metres)) {
        switch announcement {
        case .guidanceStarted(let index), .stepChanged(let index):
          instructionSteps.append(index)
        case .approachingTurn(let index, _):
          approachSteps.append(index)
        case .arrived:
          arrivals += 1
        }
      }
    }

    // The 300 m warning for step 1 consumes it, so crossing the maneuver does not repeat it.
    XCTAssertEqual(instructionSteps, [0])
    XCTAssertEqual(approachSteps, [1])
    XCTAssertEqual(arrivals, 1)
    XCTAssertEqual(Set(instructionSteps).count, instructionSteps.count)
    XCTAssertEqual(Set(approachSteps).count, approachSteps.count)
    XCTAssertTrue(Set(instructionSteps).isDisjoint(with: approachSteps))
  }

  func testAdvanceWarningReplacesTheStepChangeAnnouncement() {
    var guidance = RouteGuidance(route: GuidanceFixtures.standardRoute())

    XCTAssertEqual(
      guidance.announcements(at: GuidanceFixtures.point(atMeters: 0)),
      [.guidanceStarted(stepIndex: 0)]
    )
    let warned = guidance.announcements(at: GuidanceFixtures.point(atMeters: 210))
    XCTAssertEqual(warned.count, 1)
    guard case .approachingTurn(let stepIndex, _) = warned.first else {
      return XCTFail("expected an approach warning, got \(warned)")
    }
    XCTAssertEqual(stepIndex, 1)

    // Crossing into step 1 must not speak the same step again.
    XCTAssertEqual(guidance.announcements(at: GuidanceFixtures.point(atMeters: 510)), [])
  }
}
