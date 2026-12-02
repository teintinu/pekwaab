import Foundation

/// Errors surfaced by ``PekwaabClient``.
///
/// Associated messages are strings, not underlying `Error` values, so the error is `Sendable`
/// across the async boundary and easy to present in SwiftUI and CarPlay.
public enum PekwaabClientError: Error, Equatable, Sendable, LocalizedError {
  case invalidURL
  case invalidResponse
  case transport(String)
  case server(status: Int, message: String)
  case decoding(String)
  case encoding(String)

  public var errorDescription: String? {
    switch self {
    case .invalidURL:
      return "The backend URL is not valid."
    case .invalidResponse:
      return "The backend returned an unexpected response."
    case .transport(let message):
      return "Could not reach the backend: \(message)"
    case .server(_, let message):
      return message
    case .decoding(let message):
      return "The backend response could not be read: \(message)"
    case .encoding(let message):
      return "The request could not be encoded: \(message)"
    }
  }
}

/// Async client for the Pekwaab API v0.0.1.
///
/// It is a plain `Sendable` value: create one per base URL and share it. Every call uses
/// `URLSession` async/await and `Codable` models from ``PekwaabModels.swift``.
public struct PekwaabClient: Sendable {
  public let baseURL: URL
  private let session: URLSession

  /// Creates a client from a URL. The URL must use `http` or `https` and have a host.
  public init(baseURL: URL, session: URLSession = .shared) {
    self.baseURL = baseURL
    self.session = session
  }

  /// Creates a client from user input, accepting a missing `http://` scheme and trailing slashes.
  public init?(baseURLString: String, session: URLSession = .shared) {
    guard let url = Self.normalizedBaseURL(from: baseURLString) else { return nil }
    self.init(baseURL: url, session: session)
  }

  /// Normalises a backend URL typed by a person.
  ///
  /// - Adds `http://` when no scheme was typed.
  /// - Rejects anything that is not `http`/`https` with a host.
  /// - Removes trailing slashes and any query/fragment so relative API paths stay predictable.
  public static func normalizedBaseURL(from input: String) -> URL? {
    let trimmed = input.trimmingCharacters(in: .whitespacesAndNewlines)
    guard !trimmed.isEmpty else { return nil }

    var candidate = trimmed
    if !candidate.contains("://") {
      candidate = "http://" + candidate
    }

    guard var components = URLComponents(string: candidate),
          let scheme = components.scheme?.lowercased(),
          scheme == "http" || scheme == "https",
          let host = components.host,
          !host.isEmpty
    else {
      return nil
    }

    components.query = nil
    components.fragment = nil
    var path = components.path
    while path.count > 1 && path.hasSuffix("/") {
      path.removeLast()
    }
    if path == "/" {
      path = ""
    }
    components.path = path
    return components.url
  }

  // MARK: - Endpoints

  public func health() async throws -> HealthStatus {
    let request = try makeRequest(path: "/health")
    guard let data = try await data(for: request) else {
      throw PekwaabClientError.invalidResponse
    }
    return try decode(HealthStatus.self, from: data)
  }

  /// Current vehicle profile, or `nil` when the backend answers `404` (profile not configured).
  public func vehicle() async throws -> VehicleProfile? {
    let request = try makeRequest(path: "/v1/vehicle")
    guard let data = try await data(for: request, allowNotFound: true) else {
      return nil
    }
    return try decode(VehicleProfile.self, from: data)
  }

  @discardableResult
  public func saveVehicle(_ profile: VehicleProfile) async throws -> VehicleProfile {
    let body = try encode(profile)
    let request = try makeRequest(path: "/v1/vehicle", method: "PUT", body: body)
    guard let data = try await data(for: request) else {
      throw PekwaabClientError.invalidResponse
    }
    return try decode(VehicleProfile.self, from: data)
  }

  /// Applies an OBD-II sample to the stored vehicle profile with `POST /v1/obd2/telemetry`.
  ///
  /// The service applies the state of charge and returns the updated profile. It answers `404`
  /// when no profile is configured yet, which is reported as `nil`: callers must stop trying until
  /// a profile is saved (an app restart clears their in-memory stop).
  public func applyTelemetry(_ telemetry: OBD2Telemetry) async throws -> VehicleProfile? {
    let body = try encode(telemetry)
    let request = try makeRequest(path: "/v1/obd2/telemetry", method: "POST", body: body)
    guard let data = try await data(for: request, allowNotFound: true) else {
      return nil
    }
    return try decode(VehicleProfile.self, from: data)
  }

  public func estimate(points: [TripPoint]) async throws -> TripEstimate {
    let body = try encode(TripEstimateRequest(points: points))
    let request = try makeRequest(path: "/v1/trips/estimate", method: "POST", body: body)
    guard let data = try await data(for: request) else {
      throw PekwaabClientError.invalidResponse
    }
    return try decode(TripEstimate.self, from: data)
  }

  public func hazards(in boundingBox: BoundingBox) async throws -> [Hazard] {
    let request = try makeRequest(
      path: "/v1/hazards",
      queryItems: [URLQueryItem(name: "bbox", value: boundingBox.queryValue)]
    )
    guard let data = try await data(for: request) else {
      throw PekwaabClientError.invalidResponse
    }
    return try decode([Hazard].self, from: data)
  }

  /// Hazards ahead of the driver with `GET /v1/alerts`.
  ///
  /// The service owns the look-ahead and heading-cone rule; this client only supplies the current
  /// driving context and decodes the already-filtered list (at most five, nearest first).
  /// `heading` and `speedMPS` are omitted when unknown, which makes the service skip that filter.
  public func hazardAlerts(
    lat: Double,
    lon: Double,
    heading: Double? = nil,
    speedMPS: Double? = nil,
    lookaheadM: Double = 800
  ) async throws -> [HazardAlert] {
    var queryItems = [
      URLQueryItem(name: "lat", value: Self.fixedPoint(lat)),
      URLQueryItem(name: "lon", value: Self.fixedPoint(lon)),
      URLQueryItem(name: "lookahead_m", value: Self.fixedPoint(lookaheadM)),
    ]
    if let heading {
      queryItems.append(URLQueryItem(name: "heading", value: Self.fixedPoint(heading)))
    }
    if let speedMPS {
      queryItems.append(URLQueryItem(name: "speed_mps", value: Self.fixedPoint(speedMPS)))
    }

    let request = try makeRequest(path: "/v1/alerts", queryItems: queryItems)
    guard let data = try await data(for: request) else {
      throw PekwaabClientError.invalidResponse
    }
    return try decode([HazardAlert].self, from: data)
  }

  /// Reports a hazard. `idempotencyKey` is sent as `Idempotency-Key` so a queued offline report can
  /// be retried without creating duplicates on a server that honours the header.
  @discardableResult
  public func reportHazard(
    _ report: HazardReportRequest,
    idempotencyKey: String? = nil
  ) async throws -> Hazard {
    let body = try encode(report)
    let headers = idempotencyKey.map { ["Idempotency-Key": $0] } ?? [:]
    let request = try makeRequest(
      path: "/v1/hazards",
      method: "POST",
      body: body,
      headers: headers
    )
    guard let data = try await data(for: request) else {
      throw PekwaabClientError.invalidResponse
    }
    return try decode(Hazard.self, from: data)
  }

  @discardableResult
  public func vote(hazardID: String, vote: HazardVote) async throws -> Hazard {
    let pathComponent = hazardID.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? hazardID
    let body = try encode(HazardVoteRequest(vote: vote))
    let request = try makeRequest(
      path: "/v1/hazards/\(pathComponent)/votes",
      method: "POST",
      body: body
    )
    guard let data = try await data(for: request) else {
      throw PekwaabClientError.invalidResponse
    }
    return try decode(Hazard.self, from: data)
  }

  // MARK: - Route, search and traffic

  /// Plans a route through two or more waypoints with `POST /v1/route`.
  public func planRoute(waypoints: [GeoPoint]) async throws -> Route {
    let body = try encode(RouteRequest(waypoints: waypoints))
    let request = try makeRequest(path: "/v1/route", method: "POST", body: body)
    guard let data = try await data(for: request) else {
      throw PekwaabClientError.invalidResponse
    }
    return try decode(Route.self, from: data)
  }

  /// Searches places with `GET /v1/search`.
  ///
  /// `query` must be 2–120 characters and `limit` 1–20; `bbox` is optional and uses the API's
  /// lon-first ordering via ``BoundingBox/queryValue``.
  public func searchPlaces(
    query: String,
    bbox: BoundingBox? = nil,
    limit: Int = 10
  ) async throws -> [Place] {
    var queryItems = [URLQueryItem(name: "q", value: query)]
    if let bbox {
      queryItems.append(URLQueryItem(name: "bbox", value: bbox.queryValue))
    }
    queryItems.append(URLQueryItem(name: "limit", value: String(limit)))
    let request = try makeRequest(path: "/v1/search", queryItems: queryItems)
    guard let data = try await data(for: request) else {
      throw PekwaabClientError.invalidResponse
    }
    return try decode([Place].self, from: data)
  }

  /// Traffic incidents inside `bbox` with `GET /v1/traffic`.
  public func traffic(bbox: BoundingBox) async throws -> [TrafficIncident] {
    let request = try makeRequest(
      path: "/v1/traffic",
      queryItems: [URLQueryItem(name: "bbox", value: bbox.queryValue)]
    )
    guard let data = try await data(for: request) else {
      throw PekwaabClientError.invalidResponse
    }
    return try decode([TrafficIncident].self, from: data)
  }

  /// Plans charging stops with `POST /v1/charging/plan`.
  ///
  /// The service reads the vehicle profile itself; `startSocPercent` overrides the profile's state
  /// of charge when supplied. A combustion profile is rejected by the API with a 400 message.
  public func planCharging(
    points: [GeoPoint],
    reservePercent: Double? = nil,
    startSocPercent: Double? = nil
  ) async throws -> ChargingPlan {
    let body = try encode(
      ChargingPlanRequest(
        points: points,
        reservePercent: reservePercent,
        startSocPercent: startSocPercent
      )
    )
    let request = try makeRequest(path: "/v1/charging/plan", method: "POST", body: body)
    guard let data = try await data(for: request) else {
      throw PekwaabClientError.invalidResponse
    }
    return try decode(ChargingPlan.self, from: data)
  }

  // MARK: - Transport

  /// Locale-independent fixed-point value for query parameters (`String(format:)` uses the POSIX
  /// locale, matching ``BoundingBox/queryValue``).
  private static func fixedPoint(_ value: Double) -> String {
    String(format: "%.6f", value)
  }

  private func makeRequest(
    path: String,
    method: String = "GET",
    queryItems: [URLQueryItem] = [],
    body: Data? = nil,
    headers: [String: String] = [:]
  ) throws -> URLRequest {
    var components = URLComponents(url: baseURL, resolvingAgainstBaseURL: false)
    guard components != nil else { throw PekwaabClientError.invalidURL }
    components?.path = baseURL.path + path
    if !queryItems.isEmpty {
      components?.queryItems = queryItems
    }
    guard let url = components?.url else { throw PekwaabClientError.invalidURL }

    var request = URLRequest(url: url)
    request.httpMethod = method
    request.timeoutInterval = 15
    request.setValue("application/json", forHTTPHeaderField: "Accept")
    if let body {
      request.httpBody = body
      request.setValue("application/json", forHTTPHeaderField: "Content-Type")
    }
    for (field, value) in headers {
      request.setValue(value, forHTTPHeaderField: field)
    }
    return request
  }

  private func data(for request: URLRequest, allowNotFound: Bool = false) async throws -> Data? {
    let data: Data
    let response: URLResponse
    do {
      (data, response) = try await session.data(for: request)
    } catch {
      throw PekwaabClientError.transport(error.localizedDescription)
    }

    guard let http = response as? HTTPURLResponse else {
      throw PekwaabClientError.invalidResponse
    }
    if (200..<300).contains(http.statusCode) {
      return data
    }
    if allowNotFound && http.statusCode == 404 {
      return nil
    }
    throw PekwaabClientError.server(
      status: http.statusCode,
      message: Self.errorMessage(from: data, status: http.statusCode)
    )
  }

  private func decode<T: Decodable>(_ type: T.Type, from data: Data) throws -> T {
    do {
      return try JSONDecoder().decode(type, from: data)
    } catch {
      throw PekwaabClientError.decoding(String(describing: error))
    }
  }

  private func encode<T: Encodable>(_ value: T) throws -> Data {
    do {
      return try JSONEncoder().encode(value)
    } catch {
      throw PekwaabClientError.encoding(String(describing: error))
    }
  }

  /// Extracts `{"error":"..."}` from an API error body, falling back to raw text or the status code.
  private static func errorMessage(from data: Data, status: Int) -> String {
    if let decoded = try? JSONDecoder().decode(APIErrorBody.self, from: data),
       !decoded.error.isEmpty
    {
      return decoded.error
    }
    if let text = String(data: data, encoding: .utf8),
       !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    {
      return text.trimmingCharacters(in: .whitespacesAndNewlines)
    }
    return "The backend returned HTTP \(status)."
  }

  private struct APIErrorBody: Decodable {
    let error: String
  }

  /// Body of `POST /v1/route`; kept private because callers pass plain waypoints.
  private struct RouteRequest: Encodable {
    let waypoints: [GeoPoint]
  }
}
