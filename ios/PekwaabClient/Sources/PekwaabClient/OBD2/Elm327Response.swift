import Foundation

/// Cleanup and parsing of raw ELM327 response text.
///
/// Kept separate from ``Elm327Client`` so every framing detail is unit-testable without Bluetooth.
/// The adapter is configured with `ATE0` (echo off) and `ATH0` (headers off), but the parser also
/// tolerates echo, `SEARCHING...`, a stray prompt, lowercase/compact hex and numbered multi-frame
/// lines because clones differ.
enum Elm327Response {
  private static let linkErrors = [
    "UNABLE TO CONNECT",
    "CAN ERROR",
    "BUS ERROR",
    "DATA ERROR",
    "FB ERROR",
    "RX ERROR",
    "BUFFER FULL",
    "STOPPED",
  ]

  /// Splits a raw response into cleaned data lines.
  ///
  /// Drops blank lines, the `>` prompt, the command echo and `SEARCHING...` (even when the notice is
  /// glued to the data). Link failures become ``Elm327Error/transport(_:)``. `NO DATA` and `?` are
  /// preserved so ``checkErrors(_:command:)`` can apply the command-specific meaning.
  static func lines(raw: String, command: String) throws -> [String] {
    let compactCommand = compact(command).uppercased()
    var cleaned: [String] = []

    for rawLine in raw.split(whereSeparator: { $0 == "\r" || $0 == "\n" }) {
      var line = String(rawLine)
      if let prompt = line.firstIndex(of: ">") {
        line = String(line[..<prompt])
      }
      line = line.trimmingCharacters(in: .whitespacesAndNewlines)
      if line.isEmpty {
        continue
      }

      if let searching = line.range(of: "SEARCHING", options: .caseInsensitive) {
        line = String(line[searching.upperBound...])
          .trimmingCharacters(in: CharacterSet(charactersIn: ". \t"))
        if line.isEmpty {
          continue
        }
      }

      if compact(line).uppercased() == compactCommand {
        continue
      }

      let upper = line.uppercased()
      if upper.hasPrefix("BUS INIT") {
        if upper.contains("ERROR") {
          throw Elm327Error.transport(line)
        }
        continue
      }
      if let failure = linkErrors.first(where: { upper.contains($0) }) {
        throw Elm327Error.transport(failure)
      }

      cleaned.append(line)
    }

    return cleaned
  }

  /// Rejects the adapter's negative answers.
  static func checkErrors(_ lines: [String], command: String) throws {
    if lines.contains(where: { $0.trimmingCharacters(in: .whitespaces) == "?" }) {
      throw Elm327Error.unsupportedCommand(command)
    }
    if lines.contains(where: { compact($0).uppercased() == "NODATA" }) {
      throw Elm327Error.noData
    }
    if lines.isEmpty {
      throw Elm327Error.malformed("empty response to \(command)")
    }
  }

  /// Collects the payload of the first response block whose frame starts with `marker`.
  ///
  /// Handles several ECUs answering (the first block wins), numbered ISO-TP lines such as
  /// `0: 41 0C 1A F8`, and continuation lines. Non-hex chatter is ignored.
  static func payload(lines: [String], marker: [UInt8]) throws -> [UInt8] {
    var blocks: [[UInt8]] = []

    for line in lines {
      guard let bytes = hexBytes(line) else {
        continue
      }
      if bytes.starts(with: marker) {
        blocks.append(Array(bytes.dropFirst(marker.count)))
      } else if bytes.count > marker.count,
                bytes[0] <= 0x0F,
                Array(bytes.dropFirst()).starts(with: marker)
      {
        // Header-on output keeps the ISO-TP length byte, e.g. `7E8 04 41 0D 32`.
        blocks.append(Array(bytes.dropFirst(1 + marker.count)))
      } else if !blocks.isEmpty {
        blocks[blocks.count - 1].append(contentsOf: bytes)
      }
    }

    guard let first = blocks.first else {
      throw Elm327Error.malformed(
        "no frame matched \(marker.map { String(format: "%02X", $0) }.joined(separator: " "))"
      )
    }
    return first
  }

  /// Decodes a mode `03` payload into `P`/`C`/`B`/`U` codes.
  ///
  /// A CAN (ISO 15765-4) response starts with a DTC-count byte, while the older ISO 9141/KWP
  /// response starts directly with the first code. The payload length disambiguates them: the
  /// count-prefixed form always has an odd number of bytes after the `43` mode echo.
  static func decodeDTCs(_ payload: [UInt8]) -> [String] {
    var data = payload
    if data.count % 2 == 1 {
      data.removeFirst()
    }

    var codes: [String] = []
    var index = 0
    while index + 1 < data.count {
      let first = data[index]
      let second = data[index + 1]
      index += 2
      // Unused DTC slots are padded with 00 00.
      if first == 0 && second == 0 {
        continue
      }
      codes.append(formatDTC(first, second))
    }
    return codes
  }

  /// Parses the decimal voltage from an `ATRV` answer such as `12.6V`.
  static func voltage(from lines: [String], command: String) throws -> Double {
    for line in lines {
      let text = line
        .uppercased()
        .replacingOccurrences(of: "VOLTS", with: "")
        .replacingOccurrences(of: "V", with: "")
        .trimmingCharacters(in: .whitespacesAndNewlines)
      if let value = Double(text) {
        return value
      }
    }
    throw Elm327Error.malformed("could not read a voltage from \(lines.joined(separator: " / "))")
  }

  static func byte(_ data: [UInt8], at index: Int, command: String) throws -> UInt8 {
    guard index < data.count else {
      throw Elm327Error.malformed("\(command) returned fewer than \(index + 1) data bytes")
    }
    return data[index]
  }

  static func word(_ data: [UInt8], command: String) throws -> UInt16 {
    guard data.count >= 2 else {
      throw Elm327Error.malformed("\(command) returned fewer than two data bytes")
    }
    return UInt16(data[0]) << 8 | UInt16(data[1])
  }

  private static func formatDTC(_ first: UInt8, _ second: UInt8) -> String {
    let letters: [Character] = ["P", "C", "B", "U"]
    let letter = letters[Int((first >> 6) & 0x03)]
    let digit = String((first >> 4) & 0x03, radix: 16).uppercased()
    let digit2 = String(first & 0x0F, radix: 16).uppercased()
    return String(letter) + digit + digit2 + String(format: "%02X", second)
  }

  /// Parses one line of hexadecimal bytes.
  ///
  /// Accepts `41 0D 32`, `410D32`, lowercase hex, a `0:` frame index and an 11-bit CAN header
  /// (`7E8 04 41 ...`). Returns `nil` for non-hex chatter (including the `014` length line).
  private static func hexBytes(_ line: String) -> [UInt8]? {
    var text = line.trimmingCharacters(in: .whitespaces)
    if let colon = text.firstIndex(of: ":") {
      let head = text[..<colon].trimmingCharacters(in: .whitespaces)
      if !head.isEmpty, head.count <= 4, head.allSatisfy(\.isHexDigit) {
        text = String(text[text.index(after: colon)...]).trimmingCharacters(in: .whitespaces)
      }
    }
    if text.isEmpty {
      return nil
    }

    let tokens = text.split(whereSeparator: \.isWhitespace).map(String.init)
    if tokens.count == 1 {
      return bytePairs(tokens[0])
    }
    guard tokens.allSatisfy({ $0.count == 2 }) else {
      // Tolerate one leading 11-bit header such as `7E8`.
      if tokens.count > 1, tokens[0].count == 3, tokens.dropFirst().allSatisfy({ $0.count == 2 }) {
        return bytePairs(tokens.dropFirst().joined())
      }
      return nil
    }
    return bytePairs(tokens.joined())
  }

  private static func bytePairs(_ text: String) -> [UInt8]? {
    guard text.count % 2 == 0 else {
      return nil
    }
    var bytes: [UInt8] = []
    var high: UInt8?
    for character in text {
      guard let digit = character.hexDigitValue.map(UInt8.init) else {
        return nil
      }
      if let pending = high {
        bytes.append(pending << 4 | digit)
        high = nil
      } else {
        high = digit
      }
    }
    return high == nil ? bytes : nil
  }

  private static func compact(_ text: String) -> String {
    text.filter { !$0.isWhitespace }
  }
}
