//! Cleanup and parsing of raw ELM327 response text.

use crate::Error;

/// Removes adapter chatter and splits a raw response into candidate data lines.
///
/// The following are dropped:
/// - blank lines and the `>` prompt,
/// - the command echo (with or without spaces),
/// - `SEARCHING...` notices, including when the notice is attached to data,
/// - `BUS INIT: ...OK` notices.
///
/// Link-level failures are converted into [`Error::Transport`]. `NO DATA` and
/// `?` are intentionally preserved so callers can apply command-specific
/// semantics.
pub(crate) fn normalize_response(raw: &str, command: &str) -> Result<Vec<String>, Error> {
    let compact_command = compact(command);
    let mut lines = Vec::new();

    for raw_line in raw.split(['\r', '\n']) {
        let mut line = raw_line.trim();
        if let Some(prompt) = line.find('>') {
            line = &line[..prompt];
        }
        line = line.trim();
        if line.is_empty() {
            continue;
        }

        if compact(line).eq_ignore_ascii_case(&compact_command) {
            continue;
        }

        if let Some(index) = find_ignore_ascii_case(line, "SEARCHING") {
            line = line[index + "SEARCHING".len()..]
                .trim_start_matches(['.', ' ', '\t'])
                .trim();
            if line.is_empty() {
                continue;
            }
        }

        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BUS INIT") {
            if upper.contains("ERROR") {
                return Err(Error::Transport(line.to_owned()));
            }
            continue;
        }
        if let Some(link_error) = link_error(&upper) {
            return Err(Error::Transport(link_error.to_owned()));
        }

        lines.push(line.to_owned());
    }

    Ok(lines)
}

/// Applies the command-independent error checks for a data request.
pub(crate) fn check_query_errors(lines: &[String], command: &str) -> Result<(), Error> {
    if lines.iter().any(|line| line.trim() == "?") {
        return Err(Error::UnsupportedPid(command.to_owned()));
    }
    if lines
        .iter()
        .any(|line| compact(line).eq_ignore_ascii_case("NODATA"))
    {
        return Err(Error::NoData);
    }
    if lines.is_empty() {
        return Err(Error::Malformed(format!("empty response to `{command}`")));
    }
    Ok(())
}

/// Collects the payload of the first response block whose frame starts with
/// `marker`.
///
/// ELM327 prints multi-frame responses as consecutive lines, either plain
/// (`49 02 01 ...`) or numbered (`0: 49 02 01 ...`). Lines that do not start a
/// new block are treated as a continuation of the previous one. If several
/// ECUs answer, the first block wins.
pub(crate) fn first_block(lines: &[String], marker: &[u8]) -> Result<Vec<u8>, Error> {
    let mut blocks: Vec<Vec<u8>> = Vec::new();

    for line in lines {
        let Some(bytes) = parse_hex_bytes(line) else {
            continue;
        };
        if bytes.starts_with(marker) {
            blocks.push(bytes[marker.len()..].to_vec());
        } else if let Some(block) = blocks.last_mut() {
            block.extend_from_slice(&bytes);
        }
    }

    blocks.into_iter().next().ok_or_else(|| {
        Error::Malformed(format!(
            "no response frame matched {}",
            marker
                .iter()
                .map(|byte| format!("{byte:02X}"))
                .collect::<Vec<_>>()
                .join(" ")
        ))
    })
}

/// Decodes the data bytes of a mode `03` response into `P`/`C`/`B`/`U` codes.
///
/// `start` is `0` for the legacy (ISO 9141/KWP) layout where the first DTC starts
/// immediately, or `1` for the CAN layout where the first byte is the DTC count.
/// Null pairs used as padding are ignored.
pub(crate) fn decode_dtcs(data: &[u8], start: usize) -> Vec<String> {
    let mut codes = Vec::new();
    if start >= data.len() {
        return codes;
    }
    for pair in data[start..].chunks(2) {
        if pair.len() < 2 {
            break;
        }
        if pair == [0, 0] {
            continue;
        }
        codes.push(format_dtc(pair[0], pair[1]));
    }
    codes
}

/// Parses the ASCII VIN out of a mode `09` PID `02` payload.
///
/// The payload starts with a message-count byte and may contain zero padding
/// before the actual VIN characters, depending on the ECU and protocol.
pub(crate) fn parse_vin(mut data: Vec<u8>) -> Result<String, Error> {
    while data
        .first()
        .is_some_and(|byte| !byte.is_ascii_alphanumeric())
    {
        data.remove(0);
    }

    let vin: String = data
        .iter()
        .filter(|byte| byte.is_ascii_alphanumeric())
        .map(|byte| char::from(*byte))
        .take(17)
        .collect();

    if vin.len() == 17 {
        Ok(vin)
    } else {
        Err(Error::Malformed(format!(
            "expected a 17-character VIN, received {:?}",
            String::from_utf8_lossy(&data)
        )))
    }
}

fn format_dtc(a: u8, b: u8) -> String {
    const LETTERS: [char; 4] = ['P', 'C', 'B', 'U'];
    let letter = LETTERS[usize::from((a >> 6) & 0x03)];
    let first_digit = (a >> 4) & 0x03;
    let second_digit = a & 0x0F;
    format!("{letter}{first_digit}{second_digit}{b:02X}")
}

/// Parses a line of hexadecimal bytes, tolerating spaces and a leading
/// `0:`-style frame index. Returns `None` when the line is not a clean byte
/// sequence (e.g. the `014` length line that precedes multi-frame output).
fn parse_hex_bytes(line: &str) -> Option<Vec<u8>> {
    let line = strip_frame_index(line);
    let mut bytes = Vec::new();
    let mut high_nibble: Option<u8> = None;

    for character in line.chars() {
        if character.is_ascii_whitespace() {
            continue;
        }
        let nibble = character.to_digit(16)? as u8;
        match high_nibble {
            None => high_nibble = Some(nibble),
            Some(high) => {
                bytes.push((high << 4) | nibble);
                high_nibble = None;
            }
        }
    }

    if high_nibble.is_some() {
        None
    } else {
        Some(bytes)
    }
}

fn strip_frame_index(line: &str) -> &str {
    let line = line.trim();
    if let Some(colon) = line.find(':') {
        let head = line[..colon].trim();
        if !head.is_empty() && head.len() <= 4 && head.chars().all(|c| c.is_ascii_hexdigit()) {
            return line[colon + 1..].trim_start();
        }
    }
    line
}

fn link_error(upper: &str) -> Option<&'static str> {
    const LINK_ERRORS: [&str; 8] = [
        "UNABLE TO CONNECT",
        "CAN ERROR",
        "BUS ERROR",
        "DATA ERROR",
        "FB ERROR",
        "RX ERROR",
        "BUFFER FULL",
        "STOPPED",
    ];
    LINK_ERRORS
        .iter()
        .copied()
        .find(|candidate| upper.contains(candidate))
}

fn find_ignore_ascii_case(haystack: &str, needle: &str) -> Option<usize> {
    haystack
        .to_ascii_lowercase()
        .find(&needle.to_ascii_lowercase())
}

fn compact(text: &str) -> String {
    text.chars()
        .filter(|character| !character.is_whitespace())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalized(raw: &str, command: &str) -> Vec<String> {
        normalize_response(raw, command).expect("response should normalize")
    }

    #[test]
    fn strips_echo_searching_lowercase_and_prompt() {
        let raw = "010D\r\rSEARCHING...\r41 0d 32\r\r>";
        assert_eq!(normalized(raw, "010D"), vec!["41 0d 32"]);

        let block = first_block(&normalized(raw, "010D"), &[0x41, 0x0D]).unwrap();
        assert_eq!(block, vec![0x32]);
    }

    #[test]
    fn strips_searching_attached_to_data() {
        let lines = normalized("SEARCHING...41 0C 1A F8\r\r>", "010C");
        assert_eq!(lines, vec!["41 0C 1A F8"]);
        assert_eq!(
            first_block(&lines, &[0x41, 0x0C]).unwrap(),
            vec![0x1A, 0xF8]
        );
    }

    #[test]
    fn strips_bus_init_notice() {
        let raw = "BUS INIT: ...OK\r41 0D 32\r\r>";
        assert_eq!(normalized(raw, "010D"), vec!["41 0D 32"]);
    }

    #[test]
    fn maps_link_errors_to_transport_errors() {
        let error = normalize_response("UNABLE TO CONNECT\r\r>", "010D").unwrap_err();
        assert!(matches!(error, Error::Transport(message) if message == "UNABLE TO CONNECT"));

        let error = normalize_response("BUS INIT: ...ERROR\r\r>", "010D").unwrap_err();
        assert!(matches!(error, Error::Transport(_)));
    }

    #[test]
    fn preserves_no_data_and_reports_it() {
        let lines = normalized("NO DATA\r\r>", "010D");
        assert_eq!(lines, vec!["NO DATA"]);
        assert!(matches!(
            check_query_errors(&lines, "010D"),
            Err(Error::NoData)
        ));
    }

    #[test]
    fn reports_question_mark_as_unsupported() {
        let lines = normalized("?\r\r>", "010D");
        assert!(matches!(
            check_query_errors(&lines, "010D"),
            Err(Error::UnsupportedPid(command)) if command == "010D"
        ));
    }

    #[test]
    fn reports_empty_response_as_malformed() {
        let lines = normalized("010D\r\r>", "010D");
        assert!(lines.is_empty());
        assert!(matches!(
            check_query_errors(&lines, "010D"),
            Err(Error::Malformed(_))
        ));
    }

    #[test]
    fn decodes_multiframe_vin() {
        let raw = "014\r\
                   0: 49 02 01 57 50 30 5A\r\
                   1: 5A 5A 39 39 5A 54 53\r\
                   2: 33 39 35 30 30 31\r\r>";
        let lines = normalized(raw, "0902");
        let block = first_block(&lines, &[0x49, 0x02]).unwrap();
        assert_eq!(parse_vin(block).unwrap(), "WP0ZZZ99ZTS395001");
    }

    #[test]
    fn decodes_vin_behind_zero_padding() {
        let raw = "49 02 01 00 00 00 31 44 34 47 50 30 30 52 35 35 42 31 32 33 34 35 36\r\r>";
        let lines = normalized(raw, "0902");
        let block = first_block(&lines, &[0x49, 0x02]).unwrap();
        assert_eq!(parse_vin(block).unwrap(), "1D4GP00R55B123456");
    }

    #[test]
    fn decodes_legacy_dtcs() {
        assert_eq!(
            decode_dtcs(&[0x01, 0x33, 0x00, 0x00, 0x00, 0x00], 0),
            vec!["P0133"]
        );
    }

    #[test]
    fn decodes_can_dtcs() {
        assert_eq!(
            decode_dtcs(&[0x02, 0x01, 0x02, 0x01, 0x13], 1),
            vec!["P0102", "P0113"]
        );
    }

    #[test]
    fn decodes_multiframe_dtc_block() {
        let raw = "0: 43 03 01 02 01 13 01\r1: 35 00 00 00 00 00 00\r\r>";
        let lines = normalized(raw, "03");
        let block = first_block(&lines, &[0x43]).unwrap();
        assert_eq!(decode_dtcs(&block, 1), vec!["P0102", "P0113", "P0135"]);
    }

    #[test]
    fn keeps_dtc_continuation_lines_that_contain_the_marker_byte() {
        // A DTC pair may contain 0x43 ("C") after a frame break; it must be
        // appended to the block instead of starting a new one.
        let raw = "0: 43 04 01 02 01 13\r1: 01 43 01 35 00 00 00\r\r>";
        let lines = normalized(raw, "03");
        let block = first_block(&lines, &[0x43]).unwrap();
        assert_eq!(
            decode_dtcs(&block, 1),
            vec!["P0102", "P0113", "P0143", "P0135"]
        );
    }

    #[test]
    fn formats_all_dtc_letters() {
        assert_eq!(format_dtc(0x01, 0x33), "P0133");
        assert_eq!(format_dtc(0x41, 0x00), "C0100");
        assert_eq!(format_dtc(0x81, 0x23), "B0123");
        assert_eq!(format_dtc(0xC1, 0x00), "U0100");
    }

    #[test]
    fn first_ecu_wins_when_several_answer() {
        let lines = normalized("41 0C 1A F8\r41 0C 0C 80\r\r>", "010C");
        assert_eq!(
            first_block(&lines, &[0x41, 0x0C]).unwrap(),
            vec![0x1A, 0xF8]
        );
    }

    #[test]
    fn ignores_unparsable_lines() {
        let lines = normalized("41 0C ZZ\r41 0C 1A F8\r\r>", "010C");
        assert_eq!(
            first_block(&lines, &[0x41, 0x0C]).unwrap(),
            vec![0x1A, 0xF8]
        );
    }

    #[test]
    fn reports_missing_marker_as_malformed() {
        let lines = normalized("41 0D 32\r\r>", "010C");
        assert!(matches!(
            first_block(&lines, &[0x41, 0x0C]),
            Err(Error::Malformed(_))
        ));
    }
}
