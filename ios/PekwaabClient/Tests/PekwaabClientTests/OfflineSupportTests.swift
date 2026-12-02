import Foundation
import XCTest
@testable import PekwaabClient

final class OfflineStoreTests: XCTestCase {
  private func makeDirectory() -> URL {
    FileManager.default.temporaryDirectory
      .appendingPathComponent("pekwaab-offline-tests-\(UUID().uuidString)", isDirectory: true)
  }

  func testCachedPayloadRoundTripsWithTimestamp() async throws {
    let directory = makeDirectory()
    defer { try? FileManager.default.removeItem(at: directory) }

    let store = OfflineStore(directory: directory)
    let profile = VehicleProfile(
      kind: .electric,
      batteryKwhUsable: 60,
      referenceConsumptionWhPerKm: 160,
      massKg: 1900,
      dragArea: 0.62,
      socPercent: 72
    )
    let savedAt = Date(timeIntervalSince1970: 1_730_000_000)
    try await store.save(Cached(value: profile, savedAt: savedAt), as: "vehicle.json")

    let loaded = await store.load(Cached<VehicleProfile>.self, from: "vehicle.json")
    XCTAssertEqual(loaded?.value, profile)
    XCTAssertEqual(loaded?.savedAtMs, 1_730_000_000_000)
    XCTAssertEqual(loaded?.savedAt.timeIntervalSince1970, 1_730_000_000)
  }

  func testMissingFileReturnsNil() async {
    let directory = makeDirectory()
    defer { try? FileManager.default.removeItem(at: directory) }

    let store = OfflineStore(directory: directory)
    let loaded = await store.load(Cached<[Hazard]>.self, from: "hazards.json")
    XCTAssertNil(loaded)
  }

  func testCorruptFileReturnsNilRatherThanThrowing() async throws {
    let directory = makeDirectory()
    defer { try? FileManager.default.removeItem(at: directory) }
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    try Data("not json".utf8).write(to: directory.appendingPathComponent("hazards.json"))

    let store = OfflineStore(directory: directory)
    let loaded = await store.load(Cached<[Hazard]>.self, from: "hazards.json")
    XCTAssertNil(loaded)
  }

  func testRemovingFile() async throws {
    let directory = makeDirectory()
    defer { try? FileManager.default.removeItem(at: directory) }

    let store = OfflineStore(directory: directory)
    try await store.save(Cached(value: [Hazard]()), as: "hazards.json")
    await store.remove("hazards.json")

    let loaded = await store.load(Cached<[Hazard]>.self, from: "hazards.json")
    XCTAssertNil(loaded)
  }
}

final class HazardReportQueueTests: XCTestCase {
  private func makeQueue() -> (HazardReportQueue, OfflineStore, URL) {
    let directory = FileManager.default.temporaryDirectory
      .appendingPathComponent("pekwaab-queue-tests-\(UUID().uuidString)", isDirectory: true)
    let store = OfflineStore(directory: directory)
    let queue = HazardReportQueue(store: store)
    return (queue, store, directory)
  }

  private var sampleReport: HazardReportRequest {
    HazardReportRequest(kind: .pothole, lat: -23.55, lon: -46.63, altitudeM: 760, timestampMs: 1_730_000_000_000)
  }

  func testEnqueuePersistsAcrossQueueInstances() async throws {
    let (queue, store, directory) = makeQueue()
    defer { try? FileManager.default.removeItem(at: directory) }

    try await queue.enqueue(sampleReport, idempotencyKey: "key-1", createdAtMs: 1_000)
    let count = await queue.pendingCount()
    XCTAssertEqual(count, 1)

    let reloaded = HazardReportQueue(store: store)
    let pending = await reloaded.pending()
    XCTAssertEqual(pending.count, 1)
    XCTAssertEqual(pending.first?.idempotencyKey, "key-1")
    XCTAssertEqual(pending.first?.kind, .pothole)
    XCTAssertEqual(pending.first?.lat, -23.55)
    XCTAssertEqual(pending.first?.attempts, 0)
  }

  func testBackoffSchedule() {
    XCTAssertEqual(PendingHazardReport.retryDelayMs(attempts: 0), 5_000)
    XCTAssertEqual(PendingHazardReport.retryDelayMs(attempts: 1), 5_000)
    XCTAssertEqual(PendingHazardReport.retryDelayMs(attempts: 2), 10_000)
    XCTAssertEqual(PendingHazardReport.retryDelayMs(attempts: 3), 20_000)
    XCTAssertEqual(PendingHazardReport.retryDelayMs(attempts: 7), 300_000)
  }

  func testFailedReportWaitsForBackoff() async throws {
    let (queue, _, directory) = makeQueue()
    defer { try? FileManager.default.removeItem(at: directory) }

    try await queue.enqueue(sampleReport, idempotencyKey: "key-1", createdAtMs: 1_000)
    var due = await queue.due(at: 1_000)
    XCTAssertEqual(due.count, 1)

    try await queue.markFailed("key-1", error: "offline", at: 1_000)
    due = await queue.due(at: 5_000)
    XCTAssertEqual(due.count, 0)
    due = await queue.due(at: 6_000)
    XCTAssertEqual(due.count, 1)
    XCTAssertEqual(due.first?.attempts, 1)
    XCTAssertEqual(due.first?.lastError, "offline")

    try await queue.markFailed("key-1", error: "offline", at: 6_000)
    due = await queue.due(at: 15_000)
    XCTAssertEqual(due.count, 0)
    due = await queue.due(at: 16_000)
    XCTAssertEqual(due.count, 1)
  }

  func testRemoveAfterSuccess() async throws {
    let (queue, _, directory) = makeQueue()
    defer { try? FileManager.default.removeItem(at: directory) }

    try await queue.enqueue(sampleReport, idempotencyKey: "key-1", createdAtMs: 1_000)
    try await queue.enqueue(sampleReport, idempotencyKey: "key-2", createdAtMs: 2_000)
    try await queue.remove("key-1")

    let pending = await queue.pending()
    XCTAssertEqual(pending.map(\.idempotencyKey), ["key-2"])
    let count = await queue.pendingCount()
    XCTAssertEqual(count, 1)
  }

  func testPendingReportBuildsOriginalRequest() async throws {
    let (queue, _, directory) = makeQueue()
    defer { try? FileManager.default.removeItem(at: directory) }

    try await queue.enqueue(sampleReport, idempotencyKey: "key-1", createdAtMs: 1_000)
    let pending = await queue.pending()
    let entry = try XCTUnwrap(pending.first)
    let request = entry.reportRequest()
    XCTAssertEqual(request.kind, sampleReport.kind)
    XCTAssertEqual(request.lat, sampleReport.lat)
    XCTAssertEqual(request.lon, sampleReport.lon)
    XCTAssertEqual(request.altitudeM, sampleReport.altitudeM)
    // The capture time is the report timestamp, matching the domain's PendingHazardReport::point.
    XCTAssertEqual(request.timestampMs, 1_000)
  }

  func testReportsStopRetryingAfterMaxAttemptsAndCanBeRetriedManually() async throws {
    let (queue, _, directory) = makeQueue()
    defer { try? FileManager.default.removeItem(at: directory) }

    try await queue.enqueue(sampleReport, idempotencyKey: "key-1", createdAtMs: 1_000)
    for attempt in 0..<PendingHazardReport.maxUploadAttempts {
      try await queue.markFailed("key-1", error: "offline", at: Int64(attempt) * 1_000)
    }

    var due = await queue.due(at: 10_000_000)
    XCTAssertEqual(due.count, 0)
    var exhausted = await queue.exhausted()
    XCTAssertEqual(exhausted.count, 1)
    XCTAssertEqual(exhausted.first?.attempts, PendingHazardReport.maxUploadAttempts)

    try await queue.resetAttempts("key-1")
    due = await queue.due(at: 10_000_000)
    XCTAssertEqual(due.count, 1)
    exhausted = await queue.exhausted()
    XCTAssertEqual(exhausted.count, 0)
  }

  func testDueReportsAreOldestFirst() async throws {
    let (queue, _, directory) = makeQueue()
    defer { try? FileManager.default.removeItem(at: directory) }

    try await queue.enqueue(sampleReport, idempotencyKey: "newer", createdAtMs: 2_000)
    try await queue.enqueue(sampleReport, idempotencyKey: "older", createdAtMs: 1_000)

    let due = await queue.due(at: 3_000)
    XCTAssertEqual(due.map(\.idempotencyKey), ["older", "newer"])
  }
}
