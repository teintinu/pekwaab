import Foundation
import XCTest
@testable import PekwaabClient

// MARK: - URLProtocol mock

private struct MockHTTPResponse: Sendable {
  let status: Int
  let body: Data

  static func json(_ json: String, status: Int = 200) -> MockHTTPResponse {
    MockHTTPResponse(status: status, body: Data(json.utf8))
  }
}

private final class MockURLProtocol: URLProtocol, @unchecked Sendable {
  nonisolated(unsafe) static var handler: (@Sendable (URLRequest) throws -> MockHTTPResponse)?

  override class func canInit(with request: URLRequest) -> Bool { true }

  override class func canonicalRequest(for request: URLRequest) -> URLRequest { request }

  override func startLoading() {
    guard let handler = Self.handler else {
      client?.urlProtocol(self, didFailWithError: URLError(.unknown))
      return
    }

    do {
      let result = try handler(request)
      let response = HTTPURLResponse(
        url: request.url ?? URL(string: "http://invalid.local")!,
        statusCode: result.status,
        httpVersion: "HTTP/1.1",
        headerFields: ["Content-Type": "application/json"]
      )!
      client?.urlProtocol(self, didReceive: response, cacheStoragePolicy: .notAllowed)
      client?.urlProtocol(self, didLoad: result.body)
      client?.urlProtocolDidFinishLoading(self)
    } catch {
      client?.urlProtocol(self, didFailWithError: error)
    }
  }

  override func stopLoading() {}

  /// URLSession may hand the body over as a stream instead of `httpBody`.
  static func bodyData(from request: URLRequest) -> Data? {
    if let body = request.httpBody {
      return body
    }
    guard let stream = request.httpBodyStream else {
      return nil
    }
    stream.open()
    defer { stream.close() }

    var data = Data()
    let bufferSize = 4096
    var buffer = [UInt8](repeating: 0, count: bufferSize)
    while stream.hasBytesAvailable {
      let read = stream.read(&buffer, maxLength: bufferSize)
      if read <= 0 {
        break
      }
      data.append(buffer, count: read)
    }
    return data
  }
}

// MARK: - Tests

final class PekwaabClientHTTPTests: XCTestCase {
  private func makeSession() -> URLSession {
    let configuration = URLSessionConfiguration.ephemeral
    configuration.protocolClasses = [MockURLProtocol.self]
    return URLSession(configuration: configuration)
  }

  private func makeClient(baseURLString: String = "http://127.0.0.1:8080") -> PekwaabClient {
    PekwaabClient(baseURLString: baseURLString, session: makeSession())!
  }

  func testHealthDecodesResponseAndKeepsBasePath() async throws {
    MockURLProtocol.handler = { request in
      XCTAssertEqual(request.httpMethod, "GET")
      XCTAssertEqual(request.url?.path, "/api/health")
      return .json(#"{"status":"ok","version":"0.0.1"}"#)
    }

    let health = try await makeClient(baseURLString: "http://127.0.0.1:8080/api/").health()
    XCTAssertEqual(health, HealthStatus(status: "ok", version: "0.0.1"))
  }

  func testVehicleTreats404AsNotConfigured() async throws {
    MockURLProtocol.handler = { request in
      XCTAssertEqual(request.url?.path, "/v1/vehicle")
      return .json(#"{"error":"vehicle not configured"}"#, status: 404)
    }

    let profile = try await makeClient().vehicle()
    XCTAssertNil(profile)
  }

  func testHazardsSendsBoundingBoxQuery() async throws {
    MockURLProtocol.handler = { request in
      XCTAssertEqual(request.url?.path, "/v1/hazards")
      let components = URLComponents(url: request.url!, resolvingAgainstBaseURL: false)
      XCTAssertEqual(components?.queryItems?.first?.name, "bbox")
      XCTAssertEqual(
        components?.queryItems?.first?.value,
        "20.000000,10.000000,40.000000,30.000000"
      )
      return .json("[]")
    }

    let hazards = try await makeClient().hazards(
      in: BoundingBox(minLat: 10, minLon: 20, maxLat: 30, maxLon: 40)
    )
    XCTAssertEqual(hazards, [])
  }

  func testReportHazardPostsDocumentedBodyWithIdempotencyKey() async throws {
    MockURLProtocol.handler = { request in
      XCTAssertEqual(request.httpMethod, "POST")
      XCTAssertEqual(request.url?.path, "/v1/hazards")
      XCTAssertEqual(request.value(forHTTPHeaderField: "Idempotency-Key"), "offline-report-1")
      guard let body = MockURLProtocol.bodyData(from: request) else {
        XCTFail("missing request body")
        return .json("{}", status: 400)
      }
      let report = try? JSONDecoder().decode(HazardReportRequest.self, from: body)
      XCTAssertEqual(report?.kind, .pothole)
      XCTAssertEqual(report?.lat, -23.55)
      XCTAssertEqual(report?.lon, -46.63)
      XCTAssertEqual(report?.altitudeM, 760)
      return .json(
        """
        {
          "id": "new-id",
          "kind": "pothole",
          "lat": -23.55,
          "lon": -46.63,
          "reported_at_ms": 1730000000000,
          "expires_at_ms": 1732592000000,
          "confidence": 0.6,
          "confirmations": 0,
          "denials": 0
        }
        """,
        status: 201
      )
    }

    let hazard = try await makeClient().reportHazard(
      HazardReportRequest(kind: .pothole, lat: -23.55, lon: -46.63, altitudeM: 760),
      idempotencyKey: "offline-report-1"
    )
    XCTAssertEqual(hazard.id, "new-id")
    XCTAssertEqual(hazard.kind, .pothole)
  }

  func testVotePostsToHazardPath() async throws {
    MockURLProtocol.handler = { request in
      XCTAssertEqual(request.httpMethod, "POST")
      XCTAssertEqual(request.url?.path, "/v1/hazards/abc-123/votes")
      guard let body = MockURLProtocol.bodyData(from: request) else {
        XCTFail("missing request body")
        return .json("{}", status: 400)
      }
      XCTAssertEqual(String(decoding: body, as: UTF8.self), #"{"vote":"deny"}"#)
      return .json(
        """
        {
          "id": "abc-123",
          "kind": "hazard",
          "lat": 1,
          "lon": 2,
          "reported_at_ms": 1,
          "expires_at_ms": 2,
          "confidence": 0.2,
          "confirmations": 0,
          "denials": 1
        }
        """
      )
    }

    let hazard = try await makeClient().vote(hazardID: "abc-123", vote: .deny)
    XCTAssertEqual(hazard.id, "abc-123")
    XCTAssertEqual(hazard.denials, 1)
  }

  func testServerErrorCarriesMessage() async throws {
    MockURLProtocol.handler = { _ in
      .json(#"{"error":"bbox must have four values"}"#, status: 400)
    }

    do {
      _ = try await makeClient().hazards(
        in: BoundingBox(minLat: 0, minLon: 0, maxLat: 1, maxLon: 1)
      )
      XCTFail("expected a server error")
    } catch let error as PekwaabClientError {
      XCTAssertEqual(
        error,
        .server(status: 400, message: "bbox must have four values")
      )
    } catch {
      XCTFail("unexpected error: \(error)")
    }
  }

  func testDecodingFailureIsReported() async throws {
    MockURLProtocol.handler = { _ in .json(#"{"status":"ok"}"#) }

    do {
      _ = try await makeClient().health()
      XCTFail("expected a decoding error")
    } catch let error as PekwaabClientError {
      guard case .decoding = error else {
        return XCTFail("expected .decoding, got \(error)")
      }
    } catch {
      XCTFail("unexpected error: \(error)")
    }
  }
}

final class BackendURLNormalizationTests: XCTestCase {
  func testAddsHTTPWhenSchemeMissing() {
    XCTAssertEqual(
      PekwaabClient.normalizedBaseURL(from: "127.0.0.1:8080")?.absoluteString,
      "http://127.0.0.1:8080"
    )
  }

  func testStripsTrailingSlashAndKeepsPath() {
    XCTAssertEqual(
      PekwaabClient.normalizedBaseURL(from: "https://example.com/api/")?.absoluteString,
      "https://example.com/api"
    )
    XCTAssertEqual(
      PekwaabClient.normalizedBaseURL(from: "http://example.com/")?.absoluteString,
      "http://example.com"
    )
  }

  func testRejectsUnsupportedOrEmptyURLs() {
    XCTAssertNil(PekwaabClient.normalizedBaseURL(from: ""))
    XCTAssertNil(PekwaabClient.normalizedBaseURL(from: "   "))
    XCTAssertNil(PekwaabClient.normalizedBaseURL(from: "ftp://example.com"))
    XCTAssertNil(PekwaabClient.normalizedBaseURL(from: "http://"))
  }

  func testDefaultBackendURLIsValid() {
    let client = PekwaabClient(baseURLString: "http://127.0.0.1:8080")
    XCTAssertNotNil(client)
    XCTAssertEqual(client?.baseURL.absoluteString, "http://127.0.0.1:8080")
  }
}
