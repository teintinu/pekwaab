//! End-to-end tests of the public client API through [`MockTransport`].

use pekwaab_obd2::{Elm327Client, Error, Formula, ManufacturerPids, MockTransport, Pid, Transport};

fn initialized(transport: MockTransport) -> MockTransport {
    transport
        .reply("ATZ", "ELM327 v1.5")
        .reply("ATE0", "OK")
        .reply("ATL0", "OK")
        .reply("ATSP0", "OK")
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[tokio::test]
async fn initialization_sends_the_standard_sequence() {
    let transport = initialized(MockTransport::new());
    let mut client = Elm327Client::new(transport);

    client.initialize().await.unwrap();

    assert!(client.is_initialized());
    assert_eq!(client.adapter_banner(), Some("ELM327 v1.5"));
    assert_eq!(
        client.transport().written_commands(),
        ["ATZ", "ATE0", "ATL0", "ATSP0"]
    );
}

#[tokio::test]
async fn initialization_is_idempotent() {
    let transport = initialized(MockTransport::new());
    let mut client = Elm327Client::new(transport);

    client.initialize().await.unwrap();
    client.initialize().await.unwrap();

    assert_eq!(client.transport().written_commands().len(), 4);
}

#[tokio::test]
async fn initialization_fails_when_the_adapter_rejects_a_command() {
    let transport = MockTransport::new()
        .reply("ATZ", "ELM327 v1.5")
        .reply("ATE0", "?");
    let mut client = Elm327Client::new(transport);

    let error = client.initialize().await.unwrap_err();

    assert!(matches!(error, Error::Malformed(_)));
    assert!(!client.is_initialized());
}

#[tokio::test]
async fn parses_speed_with_searching_notice_and_lowercase_hex() {
    let transport = MockTransport::new().reply("010D", "SEARCHING...\r41 0d 32");
    let mut client = Elm327Client::new(transport);

    assert_eq!(client.vehicle_speed_kmh().await.unwrap(), 50.0);
}

#[tokio::test]
async fn parses_engine_rpm() {
    let transport = MockTransport::new().reply("010C", "41 0C 1A F8");
    let mut client = Elm327Client::new(transport);

    assert_eq!(client.engine_rpm().await.unwrap(), 1726.0);
}

#[tokio::test]
async fn parses_temperatures() {
    let transport = MockTransport::new()
        .reply("0105", "41 05 7B")
        .reply("010F", "41 0F 2B");
    let mut client = Elm327Client::new(transport);

    assert_eq!(client.coolant_c().await.unwrap(), 83.0);
    assert_eq!(client.intake_air_c().await.unwrap(), 3.0);
}

#[tokio::test]
async fn parses_fuel_level_and_control_module_voltage() {
    let transport = MockTransport::new()
        .reply("012F", "41 2F 80")
        .reply("0142", "41 42 30 39");
    let mut client = Elm327Client::new(transport);

    assert_close(
        client.fuel_level_percent().await.unwrap(),
        50.196_078_431_372_55,
    );
    assert_close(client.control_module_voltage().await.unwrap(), 12.345);
}

#[tokio::test]
async fn parses_monitor_status() {
    let transport = MockTransport::new()
        .reply("0101", "41 01 81 07 65 04")
        .reply("0101", "41 01 03 07 65 04");
    let mut client = Elm327Client::new(transport);

    let status = client.monitor_status().await.unwrap();
    assert!(status.mil_on);
    assert_eq!(status.dtc_count, 1);

    let status = client.monitor_status().await.unwrap();
    assert!(!status.mil_on);
    assert_eq!(status.dtc_count, 3);
}

#[tokio::test]
async fn reports_no_data() {
    let transport = MockTransport::new().reply("010D", "NO DATA");
    let mut client = Elm327Client::new(transport);

    assert!(matches!(
        client.vehicle_speed_kmh().await,
        Err(Error::NoData)
    ));
}

#[tokio::test]
async fn reports_unsupported_pid() {
    let transport = MockTransport::new().reply("010D", "?");
    let mut client = Elm327Client::new(transport);

    assert!(matches!(
        client.vehicle_speed_kmh().await,
        Err(Error::UnsupportedPid(command)) if command == "010D"
    ));
}

#[tokio::test]
async fn maps_missing_prompt_to_timeout() {
    let transport = MockTransport::new().raw_reply("010D", "41 0D 32");
    let mut client = Elm327Client::new(transport);

    assert!(matches!(
        client.vehicle_speed_kmh().await,
        Err(Error::Timeout)
    ));
}

#[tokio::test]
async fn reports_short_pid_response_as_malformed() {
    let transport = MockTransport::new().reply("010C", "41 0C");
    let mut client = Elm327Client::new(transport);

    assert!(matches!(
        client.engine_rpm().await,
        Err(Error::Malformed(_))
    ));
}

#[tokio::test]
async fn reads_multiframe_vin() {
    let vin_frames = "014\r\
                      0: 49 02 01 57 50 30 5A\r\
                      1: 5A 5A 39 39 5A 54 53\r\
                      2: 33 39 35 30 30 31";
    let transport = MockTransport::new().reply("0902", vin_frames);
    let mut client = Elm327Client::new(transport);

    assert_eq!(client.vin().await.unwrap(), "WP0ZZZ99ZTS395001");
}

#[tokio::test]
async fn stored_dtcs_uses_the_can_count_prefix() {
    let transport = MockTransport::new()
        .reply("0101", "41 01 82 07 65 04")
        .reply("03", "43 02 01 02 01 13")
        .reply("ATDPN", "A6");
    let mut client = Elm327Client::new(transport);

    assert_eq!(
        client.stored_dtcs().await.unwrap(),
        vec!["P0102".to_owned(), "P0113".to_owned()]
    );
}

#[tokio::test]
async fn stored_dtcs_uses_the_legacy_layout() {
    let transport = MockTransport::new()
        .reply("0101", "41 01 81 07 65 04")
        .reply("03", "43 01 33 00 00 00 00")
        .reply("ATDPN", "A3");
    let mut client = Elm327Client::new(transport);

    assert_eq!(client.stored_dtcs().await.unwrap(), vec!["P0133"]);
}

#[tokio::test]
async fn stored_dtcs_falls_back_when_protocol_is_unknown() {
    let transport = MockTransport::new()
        .reply("0101", "41 01 82 07 65 04")
        .reply("03", "43 02 01 02 01 13");
    let mut client = Elm327Client::new(transport);

    assert_eq!(
        client.stored_dtcs().await.unwrap(),
        vec!["P0102".to_owned(), "P0113".to_owned()]
    );
}

#[tokio::test]
async fn zero_dtc_count_skips_the_mode_03_request() {
    let transport = MockTransport::new().reply("0101", "41 01 00 07 65 04");
    let mut client = Elm327Client::new(transport);

    assert!(client.stored_dtcs().await.unwrap().is_empty());
    assert_eq!(client.transport().written_commands(), ["0101"]);
}

#[tokio::test]
async fn reads_a_manufacturer_pid_with_a_16_bit_formula() {
    let transport = MockTransport::new().reply("22E002", "62 E0 02 00 1E");
    let mut client = Elm327Client::new(transport);
    let soc = Pid::new(
        0x22,
        0xE002,
        "HV battery state of charge",
        Formula::U16 {
            scale: 1.0,
            offset: 0.0,
        },
    );

    assert_eq!(client.query_manufacturer_pid(&soc).await.unwrap(), 30.0);
}

#[tokio::test]
async fn reads_a_manufacturer_pid_with_a_scaled_byte_formula() {
    let transport = MockTransport::new().reply("015B", "41 5B 80");
    let mut client = Elm327Client::new(transport);
    let pid = Pid::new(
        0x01,
        0x5B,
        "pack level",
        Formula::U8 {
            scale: 100.0 / 255.0,
            offset: 0.0,
        },
    );

    assert_close(
        client.query_manufacturer_pid(&pid).await.unwrap(),
        50.196_078_431_372_55,
    );
}

#[tokio::test]
async fn manufacturer_pid_list_skips_unanswered_pids() {
    let transport = MockTransport::new()
        .reply("22E001", "NO DATA")
        .reply("22E002", "62 E0 02 00 1E");
    let mut client = Elm327Client::new(transport);

    let mut pids = ManufacturerPids::new();
    pids.push(Pid::new(
        0x22,
        0xE001,
        "battery temperature",
        Formula::U8 {
            scale: 1.0,
            offset: -40.0,
        },
    ));
    pids.push(Pid::new(
        0x22,
        0xE002,
        "state of charge",
        Formula::U16 {
            scale: 1.0,
            offset: 0.0,
        },
    ));

    assert_eq!(
        client.query_manufacturer_pids(&pids).await.unwrap(),
        vec![("state of charge".to_owned(), 30.0)]
    );
}

#[tokio::test]
async fn sample_populates_all_standard_telemetry() {
    let vin_frames = "014\r\
                      0: 49 02 01 57 50 30 5A\r\
                      1: 5A 5A 39 39 5A 54 53\r\
                      2: 33 39 35 30 30 31";
    let transport = MockTransport::new()
        .reply("010D", "41 0D 32")
        .reply("010C", "41 0C 1A F8")
        .reply("0105", "41 05 7B")
        .reply("012F", "41 2F 80")
        .reply("0142", "41 42 30 39")
        .reply("0902", vin_frames)
        .reply("0101", "41 01 81 07 65 04")
        .reply("03", "43 01 01 33 00 00 00")
        .reply("ATDPN", "A6")
        .reply("22E002", "62 E0 02 00 1E");
    let mut client = Elm327Client::new(transport);
    client.set_soc_pid(Pid::new(
        0x22,
        0xE002,
        "HV battery state of charge",
        Formula::U16 {
            scale: 1.0,
            offset: 0.0,
        },
    ));

    let sample = client.sample().await.unwrap();

    assert_eq!(sample.speed_kmh, 50.0);
    assert_eq!(sample.rpm, 1726.0);
    assert_eq!(sample.coolant_c, 83.0);
    assert_close(sample.fuel_percent, 50.196_078_431_372_55);
    assert_eq!(sample.soc_percent, Some(30.0));
    assert_close(sample.voltage, 12.345);
    assert_eq!(sample.vin.as_deref(), Some("WP0ZZZ99ZTS395001"));
    assert_eq!(sample.dtcs, vec!["P0133"]);
}

#[tokio::test]
async fn boxed_transports_are_supported() {
    let transport: Box<dyn Transport> = Box::new(MockTransport::new().reply("010D", "41 0D 32"));
    let mut client = Elm327Client::new(transport);

    assert_eq!(client.vehicle_speed_kmh().await.unwrap(), 50.0);
}
