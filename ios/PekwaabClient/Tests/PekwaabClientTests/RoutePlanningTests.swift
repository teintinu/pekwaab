import Foundation
import XCTest

@testable import PekwaabClient

// MARK: - Fixtures

private enum RouteFixtures {
  static let routeJSON = """
    {
      "geometry": [
        {"lat": -23.55, "lon": -46.63, "altitude_m": null, "timestamp_ms": 0},
        {"lat": -23.50, "lon": -46.60, "altitude_m": 760.0, "timestamp_ms": 1000},
        {"lat": -23.40, "lon": -46.50, "altitude_m": null, "timestamp_ms": 2000}
      ],
      "distance_m": 23500.0,
      "duration_s": 1500.0
    }
    """

  static let placeListJSON = """
    [
      {"id": "p1", "name": "Posto Ipiranga", "kind": "fuel",
       "lat": -23.5614, "lon": -46.6559, "address": null},
      {"id": "p2", "name": "Shopping Eldorado", "kind": "shop",
       "lat": -23.5720, "lon": -46.6950}
    ]
    """

  static let trafficJSON = """
    {
      "id": "t-sp-1",
      "kind": "jam",
      "lat": -23.5614,
      "lon": -46.6559,
      "severity": 2,
      "delay_s": 360,
      "reported_at_ms": 1730000000000,
      "expires_at_ms": 1730000900000,
      "source": "static-demo"
    }
    """

  static let chargingPlanJSON = """
    {
      "stops": [
        {
          "station": {
            "id": "s1",
            "name": "Eletroposto Centro",
            "lat": -23.50,
            "lon": -46.60,
            "power_kw": 150.0,
            "connectors": ["ccs2", "type2"],
            "price_per_kwh": 0.62,
            "available": 2,
            "total": 4
          },
          "at_distance_m": 12000.0,
          "arrival_soc_percent": 22.0,
          "departure_soc_percent": 80.0,
          "charge_minutes": 18.5
        }
      ],
      "total_charge_minutes": 18.5,
      "total_distance_m": 23500.0,
      "feasible": true
    }
    """

  static func straightRoute(
    points: Int,
    durationS: Double,
    distanceM: Double
  ) -> Route {
    // A straight north-south line whose length matches `distanceM`, so the haversine distances used
    // by thinning reflect the fixture's stated totals.
    let spanDegrees = distanceM / 111_320.0
    let geometry = (0..<points).map { index -> GeoPoint in
      let ratio = points > 1 ? Double(index) / Double(points - 1) : 0
      return GeoPoint(lat: ratio * spanDegrees, lon: 0)
    }
    return Route(geometry: geometry, distanceM: distanceM, durationS: durationS)
  }
}

// MARK: - Decoding

final class RouteModelDecodingTests: XCTestCase {
  func testDecodesRouteGeometryAndTotals() throws {
    let route = try JSONDecoder().decode(
      Route.self,
      from: Data(RouteFixtures.routeJSON.utf8)
    )

    XCTAssertEqual(route.geometry.count, 3)
    XCTAssertEqual(route.geometry[0].lat, -23.55)
    XCTAssertEqual(route.geometry[0].lon, -46.63)
    XCTAssertNil(route.geometry[0].altitudeM)
    XCTAssertEqual(route.geometry[1].altitudeM, 760)
    XCTAssertEqual(route.distanceM, 23_500)
    XCTAssertEqual(route.durationS, 1_500)
    XCTAssertEqual(route.averageSpeedKmh, 23_500 / 1_500 * 3.6, accuracy: 0.001)
    XCTAssertNotNil(route.boundingBox)
  }

  func testDecodesPlacesWithOptionalAddress() throws {
    let places = try JSONDecoder().decode(
      [Place].self,
      from: Data(RouteFixtures.placeListJSON.utf8)
    )

    XCTAssertEqual(places.count, 2)
    XCTAssertEqual(places[0].id, "p1")
    XCTAssertEqual(places[0].name, "Posto Ipiranga")
    XCTAssertEqual(places[0].kind, .fuel)
    XCTAssertNil(places[0].address)
    XCTAssertEqual(places[1].kind, .shop)
    XCTAssertNil(places[1].address)
  }

  func testDecodesTrafficIncidentWithDelayAndSource() throws {
    let incident = try JSONDecoder().decode(
      TrafficIncident.self,
      from: Data(RouteFixtures.trafficJSON.utf8)
    )

    XCTAssertEqual(incident.id, "t-sp-1")
    XCTAssertEqual(incident.kind, .jam)
    XCTAssertEqual(incident.severity, 2)
    XCTAssertEqual(incident.delayS, 360)
    XCTAssertEqual(incident.reportedAtMs, 1_730_000_000_000)
    XCTAssertEqual(incident.expiresAtMs, 1_730_000_900_000)
    XCTAssertEqual(incident.source, "static-demo")
  }

  func testDecodesChargingPlanWithStops() throws {
    let plan = try JSONDecoder().decode(
      ChargingPlan.self,
      from: Data(RouteFixtures.chargingPlanJSON.utf8)
    )

    XCTAssertTrue(plan.feasible)
    XCTAssertEqual(plan.stops.count, 1)
    XCTAssertEqual(plan.totalChargeMinutes, 18.5)
    XCTAssertEqual(plan.totalDistanceM, 23_500)
    let stop = try XCTUnwrap(plan.stops.first)
    XCTAssertEqual(stop.station.name, "Eletroposto Centro")
    XCTAssertEqual(stop.station.connectors, [.ccs2, .type2])
    XCTAssertEqual(stop.atDistanceM, 12_000)
    XCTAssertEqual(stop.arrivalSocPercent, 22)
    XCTAssertEqual(stop.departureSocPercent, 80)
    XCTAssertEqual(stop.chargeMinutes, 18.5)
  }

  func testDecodesSocAfterPercentFromEstimate() throws {
    let json = """
      {
        "distance_m": 12345.6,
        "duration_s": 900,
        "average_speed_kmh": 49.4,
        "energy_wh": 2100.0,
        "fuel_liters": null,
        "breakdown": { "rolling_wh": 800, "aero_wh": 700, "grade_wh": 300, "aux_wh": 300 },
        "altitude_gain_m": 120.0,
        "soc_after_percent": 58.0
      }
      """
    let estimate = try JSONDecoder().decode(TripEstimate.self, from: Data(json.utf8))
    XCTAssertEqual(estimate.socAfterPercent, 58)
  }

  func testMissingSocAfterPercentDecodesAsNil() throws {
    let estimate = try JSONDecoder().decode(
      TripEstimate.self,
      from: Data("""
        {
          "distance_m": 1000, "duration_s": 60, "average_speed_kmh": 60,
          "energy_wh": null, "fuel_liters": 1.4,
          "breakdown": {"rolling_wh": 1, "aero_wh": 2, "grade_wh": 3, "aux_wh": 4},
          "altitude_gain_m": 0
        }
        """.utf8)
    )
    XCTAssertNil(estimate.socAfterPercent)
  }
}

// MARK: - Thinning

final class RouteThinningTests: XCTestCase {
  func testThinsLongRouteToAtMost120PointsAndKeepsEnds() {
    let route = RouteFixtures.straightRoute(points: 600, durationS: 3_600, distanceM: 66_600)
    let points = route.thinnedPoints(startTimestampMs: 1_730_000_000_000)

    XCTAssertEqual(points.count, Route.maxEstimatePoints)
    XCTAssertEqual(points.first?.lat, route.geometry.first?.lat)
    XCTAssertEqual(points.last?.lat, route.geometry.last?.lat)
    for pair in zip(points, points.dropFirst()) {
      XCTAssertGreaterThanOrEqual(pair.1.timestampMs - pair.0.timestampMs, 1_000)
    }
  }

  func testShortRouteUsesExactOneSecondSpacing() {
    // 111 m in 5 s: a one-second cadence is coarser than the route duration, so it is used as-is.
    let route = RouteFixtures.straightRoute(points: 10, durationS: 5, distanceM: 111)
    let points = route.thinnedPoints(startTimestampMs: 1_730_000_000_000)

    XCTAssertEqual(points.count, 10)
    XCTAssertEqual(points[0].timestampMs, 1_730_000_000_000)
    for pair in zip(points, points.dropFirst()) {
      XCTAssertEqual(pair.1.timestampMs - pair.0.timestampMs, 1_000)
    }
  }

  func testLongRouteTimestampsStayBelowTheDomainSpeedLimit() {
    // A fixed one-second cadence over 23.5 km would imply 197 m/s and the estimate service would
    // reject the trip; the duration-aware spacing keeps every segment drivable.
    let route = RouteFixtures.straightRoute(points: 500, durationS: 1_500, distanceM: 23_500)
    let points = route.thinnedPoints(startTimestampMs: 1_730_000_000_000)

    XCTAssertEqual(points.count, Route.maxEstimatePoints)
    for pair in zip(points, points.dropFirst()) {
      let distance = pair.0.distanceMeters(to: pair.1)
      let seconds = Double(pair.1.timestampMs - pair.0.timestampMs) / 1000
      XCTAssertGreaterThan(seconds, 0)
      XCTAssertLessThanOrEqual(distance / seconds, 90)
    }
    XCTAssertEqual(
      Double(points.last!.timestampMs - points.first!.timestampMs) / 1_000,
      route.durationS,
      accuracy: 2
    )
  }

  func testThinnedTripPointsMirrorTheGeometry() {
    let route = RouteFixtures.straightRoute(points: 300, durationS: 900, distanceM: 20_000)
    let points = route.thinnedPoints(startTimestampMs: 0)
    let tripPoints = route.thinnedTripPoints(startTimestampMs: 0)

    XCTAssertEqual(tripPoints.count, points.count)
    XCTAssertEqual(tripPoints.first?.lat, points.first?.lat)
    XCTAssertEqual(tripPoints.first?.timestampMs, 0)
  }

  func testBoundingBoxExpansionCoversTheRoute() throws {
    let route = try JSONDecoder().decode(
      Route.self,
      from: Data(RouteFixtures.routeJSON.utf8)
    )
    let box = try XCTUnwrap(route.boundingBox)
    XCTAssertEqual(box.minLat, -23.55)
    XCTAssertEqual(box.maxLat, -23.40)
    let expanded = box.expanded(byMeters: 2_000)
    XCTAssertLessThan(expanded.minLat, box.minLat)
    XCTAssertGreaterThan(expanded.maxLat, box.maxLat)
    XCTAssertLessThan(expanded.minLon, box.minLon)
    XCTAssertGreaterThan(expanded.maxLon, box.maxLon)
  }
}

// MARK: - HTTP calls

final class RouteClientHTTPTests: XCTestCase {
  private func makeSession() -> URLSession {
    let configuration = URLSessionConfiguration.ephemeral
    configuration.protocolClasses = [MockURLProtocol.self]
    return URLSession(configuration: configuration)
  }

  private func makeClient() -> PekwaabClient {
    PekwaabClient(baseURLString: "http://127.0.0.1:8080", session: makeSession())!
  }

  func testPlanRoutePostsWaypointsAndDecodesTheRoute() async throws {
    MockURLProtocol.handler = { request in
      XCTAssertEqual(request.httpMethod, "POST")
      XCTAssertEqual(request.url?.path, "/v1/route")
      guard let body = MockURLProtocol.bodyData(from: request),
            let object = try? JSONSerialization.jsonObject(with: body) as? [String: Any],
            let waypoints = object["waypoints"] as? [[String: Any]],
            waypoints.count == 2
      else {
        XCTFail("missing route body")
        return .json("{}", status: 400)
      }
      XCTAssertEqual(waypoints[0]["lat"] as? Double, -23.55)
      XCTAssertEqual((waypoints[0]["timestamp_ms"] as? NSNumber)?.int64Value, 1_730_000_000_000)
      XCTAssertEqual(waypoints[1]["lon"] as? Double, -46.50)
      return .json(RouteFixtures.routeJSON)
    }

    let route = try await makeClient().planRoute(waypoints: [
      GeoPoint(lat: -23.55, lon: -46.63, timestampMs: 1_730_000_000_000),
      GeoPoint(lat: -23.40, lon: -46.50),
    ])
    XCTAssertEqual(route.geometry.count, 3)
    XCTAssertEqual(route.distanceM, 23_500)
  }

  func testSearchPlacesSendsQueryBoundingBoxAndLimit() async throws {
    MockURLProtocol.handler = { request in
      XCTAssertEqual(request.httpMethod, "GET")
      XCTAssertEqual(request.url?.path, "/v1/search")
      let components = URLComponents(url: request.url!, resolvingAgainstBaseURL: false)
      let items = components?.queryItems ?? []
      XCTAssertEqual(items.first(where: { $0.name == "q" })?.value, "posto")
      XCTAssertEqual(
        items.first(where: { $0.name == "bbox" })?.value,
        "-47.000000,-24.000000,-46.000000,-23.000000"
      )
      XCTAssertEqual(items.first(where: { $0.name == "limit" })?.value, "10")
      return .json(RouteFixtures.placeListJSON)
    }

    let places = try await makeClient().searchPlaces(
      query: "posto",
      bbox: BoundingBox(minLat: -24, minLon: -47, maxLat: -23, maxLon: -46),
      limit: 10
    )
    XCTAssertEqual(places.count, 2)
    XCTAssertEqual(places.first?.name, "Posto Ipiranga")
  }

  func testSearchPlacesOmitsBoundingBoxWhenNil() async throws {
    MockURLProtocol.handler = { request in
      let components = URLComponents(url: request.url!, resolvingAgainstBaseURL: false)
      let items = components?.queryItems ?? []
      XCTAssertNil(items.first(where: { $0.name == "bbox" }))
      XCTAssertEqual(items.first(where: { $0.name == "limit" })?.value, "5")
      return .json("[]")
    }

    let places = try await makeClient().searchPlaces(query: "pa", limit: 5)
    XCTAssertEqual(places, [])
  }

  func testTrafficSendsBoundingBoxAndDecodesIncidents() async throws {
    MockURLProtocol.handler = { request in
      XCTAssertEqual(request.httpMethod, "GET")
      XCTAssertEqual(request.url?.path, "/v1/traffic")
      let components = URLComponents(url: request.url!, resolvingAgainstBaseURL: false)
      XCTAssertEqual(
        components?.queryItems?.first?.value,
        "-46.700000,-23.600000,-46.500000,-23.500000"
      )
      return .json("[\(RouteFixtures.trafficJSON)]")
    }

    let incidents = try await makeClient().traffic(
      bbox: BoundingBox(minLat: -23.6, minLon: -46.7, maxLat: -23.5, maxLon: -46.5)
    )
    XCTAssertEqual(incidents.count, 1)
    XCTAssertEqual(incidents.first?.kind, .jam)
  }

  func testPlanChargingPostsPointsAndSoc() async throws {
    MockURLProtocol.handler = { request in
      XCTAssertEqual(request.httpMethod, "POST")
      XCTAssertEqual(request.url?.path, "/v1/charging/plan")
      guard let body = MockURLProtocol.bodyData(from: request),
            let object = try? JSONSerialization.jsonObject(with: body) as? [String: Any],
            let points = object["points"] as? [[String: Any]]
      else {
        XCTFail("missing charging body")
        return .json("{}", status: 400)
      }
      XCTAssertEqual(points.count, 2)
      XCTAssertEqual(object["reserve_percent"] as? Double, 12)
      XCTAssertEqual(object["start_soc_percent"] as? Double, 67)
      return .json(RouteFixtures.chargingPlanJSON)
    }

    let plan = try await makeClient().planCharging(
      points: [
        GeoPoint(lat: -23.55, lon: -46.63, timestampMs: 0),
        GeoPoint(lat: -23.40, lon: -46.50, timestampMs: 1_000),
      ],
      reservePercent: 12,
      startSocPercent: 67
    )
    XCTAssertTrue(plan.feasible)
    XCTAssertEqual(plan.stops.first?.station.powerKw, 150)
  }
}

// MARK: - Persistence

final class RouteCacheTests: XCTestCase {
  private func makeCache() -> (RouteCache, OfflineStore, URL) {
    let directory = FileManager.default.temporaryDirectory
      .appendingPathComponent("pekwaab-route-cache-tests-\(UUID().uuidString)", isDirectory: true)
    let store = OfflineStore(directory: directory)
    return (RouteCache(store: store), store, directory)
  }

  private func snapshot(savedAt: Date = Date(timeIntervalSince1970: 1_730_000_000)) -> RouteSnapshot {
    RouteSnapshot(
      origin: GeoPoint(lat: -23.55, lon: -46.63, timestampMs: 1),
      destination: Place(id: "p1", name: "Posto Ipiranga", kind: .fuel, lat: -23.40, lon: -46.50),
      route: RouteFixtures.straightRoute(points: 20, durationS: 900, distanceM: 12_000),
      estimate: TripEstimate(
        distanceM: 12_000,
        durationS: 900,
        averageSpeedKmh: 48,
        energyWh: 2_100,
        fuelLiters: nil,
        breakdown: EnergyBreakdown(rollingWh: 800, aeroWh: 700, gradeWh: 0, auxWh: 300),
        altitudeGainM: 120,
        socAfterPercent: 58
      ),
      chargingPlan: try? JSONDecoder().decode(
        ChargingPlan.self,
        from: Data(RouteFixtures.chargingPlanJSON.utf8)
      ),
      traffic: [
        TrafficIncident(
          id: "t-sp-1",
          kind: .jam,
          lat: -23.5614,
          lon: -46.6559,
          severity: 2,
          delayS: 360,
          reportedAtMs: 1_730_000_000_000,
          expiresAtMs: 1_730_000_900_000,
          source: "static-demo"
        ),
      ],
      savedAt: savedAt
    )
  }

  func testSnapshotPersistsAcrossCacheInstances() async throws {
    let (cache, store, directory) = makeCache()
    defer { try? FileManager.default.removeItem(at: directory) }

    let value = snapshot()
    try await cache.save(value)

    let reloaded = RouteCache(store: store)
    let loaded = await reloaded.load()
    let unwrapped = try XCTUnwrap(loaded)
    XCTAssertEqual(unwrapped, value)
    XCTAssertEqual(unwrapped.route.distanceM, 12_000)
    XCTAssertEqual(unwrapped.estimate?.socAfterPercent, 58)
    XCTAssertEqual(unwrapped.chargingPlan?.stops.count, 1)
    XCTAssertEqual(unwrapped.traffic.count, 1)
    XCTAssertEqual(unwrapped.savedAtMs, 1_730_000_000_000)
  }

  func testClearRemovesTheSnapshot() async throws {
    let (cache, _, directory) = makeCache()
    defer { try? FileManager.default.removeItem(at: directory) }

    try await cache.save(snapshot())
    await cache.clear()
    let loaded = await cache.load()
    XCTAssertNil(loaded)
  }

  func testCorruptSnapshotDecodesAsNil() async throws {
    let (cache, _, directory) = makeCache()
    defer { try? FileManager.default.removeItem(at: directory) }

    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    try Data("not json".utf8).write(to: directory.appendingPathComponent("route.json"))

    let loaded = await cache.load()
    XCTAssertNil(loaded)
  }

  func testEmptyDirectoryLoadsNil() async {
    let (cache, _, directory) = makeCache()
    defer { try? FileManager.default.removeItem(at: directory) }
    let loaded = await cache.load()
    XCTAssertNil(loaded)
  }
}
