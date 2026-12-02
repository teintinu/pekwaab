import Foundation
import XCTest
@testable import PekwaabClient

/// In-memory ``OBD2Transport`` with canned replies and concurrency/latency instrumentation.
private actor FakeOBD2Transport: OBD2Transport {
  private var replies: [String: [String]] = [:]
  private var writtenCommands: [String] = []
  private var activeCommands = 0
  private var peakConcurrency = 0
  private var connectCount = 0
  private var latency: Duration = .zero

  func enqueue(_ command: String, _ reply: String) {
    replies[command, default: []].append(reply)
  }

  func setLatency(_ latency: Duration) {
    self.latency = latency
  }

  func connect() async throws {
    connectCount += 1
  }

  nonisolated func disconnect() {}

  func command(_ text: String) async throws -> String {
    activeCommands += 1
    peakConcurrency = max(peakConcurrency, activeCommands)
    defer { activeCommands -= 1 }

    writtenCommands.append(text)
    if latency > .zero {
      try await Task.sleep(for: latency)
    }

    guard var queue = replies[text], !queue.isEmpty else {
      throw Elm327Error.transport("no reply queued for \(text)")
    }
    let reply = queue.removeFirst()
    replies[text] = queue
    return reply
  }

  func commands() -> [String] { writtenCommands }
  func peak() -> Int { peakConcurrency }
  func connections() -> Int { connectCount }
}

final class Elm327ClientTests: XCTestCase {
  private func makeClient(
    _ replies: [(String, String)],
    timeout: Duration = .seconds(1)
  ) async -> (Elm327Client, FakeOBD2Transport) {
    let transport = FakeOBD2Transport()
    for (command, reply) in replies {
      await transport.enqueue(command, reply)
    }
    return (Elm327Client(transport: transport, timeout: timeout), transport)
  }

  // MARK: - Echo, SEARCHING, frames

  func testSpeedStripsEchoAndSearching() async throws {
    let (client, _) = await makeClient([
      ("010D", "010D\r\rSEARCHING...\r41 0D 32\r\r>"),
    ])
    let speed = try await client.speedKmh()
    XCTAssertEqual(speed, 50, accuracy: 0.0001)
  }

  func testRPMStripsSearchingGluedToData() async throws {
    let (client, _) = await makeClient([
      ("010C", "010C\rSEARCHING...41 0C 1A F8\r\r>"),
    ])
    let rpm = try await client.rpm()
    XCTAssertEqual(rpm, 1726, accuracy: 0.0001)
  }

  func testMultiLineResponseUsesFirstAnsweringECU() async throws {
    let (client, _) = await makeClient([
      ("010D", "41 0D 32\r41 0D 28\r\r>"),
    ])
    let speed = try await client.speedKmh()
    XCTAssertEqual(speed, 50, accuracy: 0.0001)
  }

  func testCompactLowercaseHexIsAccepted() async throws {
    let (client, _) = await makeClient([
      ("010D", "410d32\r\r>"),
    ])
    let speed = try await client.speedKmh()
    XCTAssertEqual(speed, 50, accuracy: 0.0001)
  }

  func testNumberedFrameLinesAreAccepted() async throws {
    let (client, _) = await makeClient([
      ("010C", "0: 41 0C 1A\r1: F8\r\r>"),
    ])
    let rpm = try await client.rpm()
    XCTAssertEqual(rpm, 1726, accuracy: 0.0001)
  }

  func testCANHeaderIsIgnored() async throws {
    let (client, _) = await makeClient([
      ("010D", "7E8 04 41 0D 32\r\r>"),
    ])
    let speed = try await client.speedKmh()
    XCTAssertEqual(speed, 50, accuracy: 0.0001)
  }

  // MARK: - Formulas

  func testCoolantAndFuelFormulas() async throws {
    let (client, _) = await makeClient([
      ("0105", "41 05 5A\r\r>"),
      ("012F", "41 2F 80\r\r>"),
    ])
    let coolant = try await client.coolantC()
    let fuel = try await client.fuelPercent()
    XCTAssertEqual(coolant, 50, accuracy: 0.0001)
    XCTAssertEqual(fuel, 128.0 * 100.0 / 255.0, accuracy: 0.0001)
  }

  func testBatteryStateOfChargeUsesStandardPID() async throws {
    let (client, _) = await makeClient([
      ("015B", "41 5B 80\r\r>"),
    ])
    let soc = try await client.batterySocPercent()
    XCTAssertEqual(soc, 128.0 * 100.0 / 255.0, accuracy: 0.0001)
  }

  func testVoltageUsesControlModulePID() async throws {
    let (client, _) = await makeClient([
      ("0142", "41 42 2F A8\r\r>"),
    ])
    let voltage = try await client.voltage()
    XCTAssertEqual(voltage, 12.2, accuracy: 0.0001)
  }

  func testVoltageFallsBackToATRVWhenPIDIsUnsupported() async throws {
    let (client, transport) = await makeClient([
      ("0142", "NO DATA\r\r>"),
      ("ATRV", "12.6V\r\r>"),
    ])
    let voltage = try await client.voltage()
    XCTAssertEqual(voltage, 12.6, accuracy: 0.0001)
    let commands = await transport.commands()
    XCTAssertEqual(commands, ["0142", "ATRV"])
  }

  // MARK: - Diagnostic trouble codes

  func testDTCsUseLegacyLayout() async throws {
    let (client, _) = await makeClient([
      ("03", "43 01 33 01 44 00 00\r\r>"),
    ])
    let codes = try await client.storedDTCs()
    XCTAssertEqual(codes, ["P0133", "P0144"])
  }

  func testDTCsUseCANCountLayout() async throws {
    let (client, _) = await makeClient([
      ("03", "43 02 01 33 01 44\r\r>"),
    ])
    let codes = try await client.storedDTCs()
    XCTAssertEqual(codes, ["P0133", "P0144"])
  }

  func testDTCsInNumberedMultiLineFrames() async throws {
    let (client, _) = await makeClient([
      ("03", "0: 43 02 01 33\r1: 01 44\r\r>"),
    ])
    let codes = try await client.storedDTCs()
    XCTAssertEqual(codes, ["P0133", "P0144"])
  }

  func testNoStoredDTCsIsEmpty() async throws {
    let (client, _) = await makeClient([
      ("03", "43 00 00 00 00 00 00\r\r>"),
    ])
    let codes = try await client.storedDTCs()
    XCTAssertEqual(codes, [])
  }

  // MARK: - Adapter errors

  func testNoDataThrows() async throws {
    let (client, _) = await makeClient([
      ("012F", "012F\r\rNO DATA\r\r>"),
    ])
    do {
      _ = try await client.fuelPercent()
      XCTFail("expected NO DATA to throw")
    } catch {
      XCTAssertEqual(error as? Elm327Error, .noData)
    }
  }

  func testQuestionMarkThrowsUnsupportedCommand() async throws {
    let (client, _) = await makeClient([
      ("0105", "0105\r?\r\r>"),
    ])
    do {
      _ = try await client.coolantC()
      XCTFail("expected ? to throw")
    } catch {
      XCTAssertEqual(error as? Elm327Error, .unsupportedCommand("0105"))
    }
  }

  func testLinkErrorThrowsTransportError() async throws {
    let (client, _) = await makeClient([
      ("010D", "UNABLE TO CONNECT\r\r>"),
    ])
    do {
      _ = try await client.speedKmh()
      XCTFail("expected a link error")
    } catch {
      XCTAssertEqual(error as? Elm327Error, .transport("UNABLE TO CONNECT"))
    }
  }

  func testEmptyResponseThrowsMalformed() async throws {
    let (client, _) = await makeClient([
      ("010D", ""),
    ])
    do {
      _ = try await client.speedKmh()
      XCTFail("expected an empty response to throw")
    } catch {
      XCTAssertEqual(error as? Elm327Error, .malformed("empty response to 010D"))
    }
  }

  // MARK: - Initialization and serialization

  func testConnectInitializesAdapterInOrder() async throws {
    let (client, transport) = await makeClient([
      ("ATZ", "ATZ\r\rELM327 v1.5\r\r>"),
      ("ATE0", "ATE0\r\rOK\r\r>"),
      ("ATL0", "ATL0\r\rOK\r\r>"),
      ("ATSP0", "ATSP0\r\rOK\r\r>"),
    ])
    try await client.connect()
    let commands = await transport.commands()
    let connections = await transport.connections()
    XCTAssertEqual(commands, ["ATZ", "ATE0", "ATL0", "ATSP0"])
    XCTAssertEqual(connections, 1)
  }

  func testInitializeRejectsNonOKSetupCommand() async throws {
    let (client, _) = await makeClient([
      ("ATZ", "ELM327 v1.5\r\r>"),
      ("ATE0", "?\r\r>"),
    ])
    do {
      try await client.initialize()
      XCTFail("expected initialize to fail")
    } catch {
      XCTAssertEqual(error as? Elm327Error, .unsupportedCommand("ATE0"))
    }
  }

  func testCommandsAreSerializedAcrossConcurrentCallers() async throws {
    let (client, transport) = await makeClient(
      Array(repeating: ("010D", "41 0D 32\r\r>"), count: 8),
      timeout: .seconds(2)
    )
    await transport.setLatency(.milliseconds(20))

    let values = try await withThrowingTaskGroup(of: Double.self) { group in
      for _ in 0..<8 {
        group.addTask {
          try await client.speedKmh()
        }
      }
      var results: [Double] = []
      for try await value in group {
        results.append(value)
      }
      return results
    }

    XCTAssertEqual(values.count, 8)
    XCTAssertEqual(values.filter { abs($0 - 50) < 0.0001 }.count, 8)
    let peak = await transport.peak()
    XCTAssertEqual(peak, 1, "only one command may be in flight at a time")
  }

  func testCommandTimeoutIsEnforced() async throws {
    let (client, transport) = await makeClient(
      [("010D", "41 0D 32\r\r>")],
      timeout: .milliseconds(100)
    )
    await transport.setLatency(.seconds(1))

    let start = Date()
    do {
      _ = try await client.speedKmh()
      XCTFail("expected a timeout")
    } catch {
      XCTAssertEqual(error as? Elm327Error, .timeout)
    }
    XCTAssertLessThan(Date().timeIntervalSince(start), 1)
  }
}
