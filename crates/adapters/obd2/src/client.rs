//! ELM327 command assembly, initialization and PID decoding.

use std::fmt::Write as _;

use crate::parse::{check_query_errors, first_block, normalize_response, parse_vin};
use crate::pid::{ManufacturerPids, Pid};
use crate::telemetry::TelemetrySample;
use crate::{Error, Transport};

/// State reported by mode `01`, PID `01`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonitorStatus {
    /// `true` when the malfunction indicator lamp ("check engine" light) is on.
    pub mil_on: bool,
    /// Number of stored diagnostic trouble codes (bits 6..0 of data byte `A`).
    pub dtc_count: u8,
}

/// Transport-agnostic ELM327 client.
///
/// The client sends ASCII commands terminated by `\r`, waits for the adapter's
/// `>` prompt through [`Transport::send`], strips the usual ELM327 chatter
/// (`SEARCHING...`, echo, `BUS INIT: ...OK`) and decodes the data frames.
///
/// Call [`Elm327Client::initialize`] once after the Bluetooth link is
/// established. Other methods also work without initialization (the parser
/// tolerates the command echo), but initialization disables echo and line feeds
/// and selects automatic protocol detection, which makes polling cheaper and
/// the output predictable.
///
/// # Example
///
/// ```
/// use pekwaab_obd2::{Elm327Client, Formula, Pid, MockTransport};
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), pekwaab_obd2::Error> {
/// let transport = MockTransport::new()
///     .reply("ATZ", "ELM327 v1.5")
///     .reply("ATE0", "OK")
///     .reply("ATL0", "OK")
///     .reply("ATSP0", "OK")
///     .reply("010D", "41 0D 32");
///
/// let mut client = Elm327Client::new(transport);
/// client.initialize().await?;
/// assert_eq!(client.vehicle_speed_kmh().await?, 50.0);
///
/// // Manufacturer PIDs use the same pipe: state of charge is not standard.
/// let soc = Pid::new(
///     0x22,
///     0xE002,
///     "HV battery state of charge",
///     Formula::U16 { scale: 0.1, offset: 0.0 },
/// );
/// client.set_soc_pid(soc);
/// # Ok(())
/// # }
/// ```
pub struct Elm327Client<T: Transport> {
    transport: T,
    initialized: bool,
    adapter_banner: Option<String>,
    protocol: Option<u8>,
    protocol_queried: bool,
    vin_cache: Option<String>,
    soc_pid: Option<Pid>,
}

impl<T: Transport> Elm327Client<T> {
    /// Wraps a transport. No bytes are exchanged until a method is awaited.
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            initialized: false,
            adapter_banner: None,
            protocol: None,
            protocol_queried: false,
            vin_cache: None,
            soc_pid: None,
        }
    }

    /// Returns the underlying transport, e.g. to inspect a mock in tests.
    pub fn transport(&self) -> &T {
        &self.transport
    }

    /// Runs the standard ELM327 initialization sequence: `ATZ`, `ATE0`, `ATL0`,
    /// `ATSP0`.
    ///
    /// `ATZ` resets the adapter; because [`Transport::send`] waits for the
    /// prompt, the reset completes before the next command is written and no
    /// explicit delay is needed here. Calling this more than once is a no-op
    /// after the first success.
    pub async fn initialize(&mut self) -> Result<(), Error> {
        if self.initialized {
            return Ok(());
        }

        let banner_lines = self.at_command("ATZ").await?;
        self.adapter_banner = banner_lines
            .iter()
            .find(|line| line.to_ascii_uppercase().contains("ELM"))
            .cloned()
            .or_else(|| banner_lines.first().cloned());

        for command in ["ATE0", "ATL0", "ATSP0"] {
            let lines = self.at_command(command).await?;
            if !lines.iter().any(|line| line.eq_ignore_ascii_case("OK")) {
                return Err(Error::Malformed(format!(
                    "expected `OK` from `{command}`, received {lines:?}"
                )));
            }
        }

        self.initialized = true;
        Ok(())
    }

    /// Returns `true` after [`Elm327Client::initialize`] has succeeded.
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// Returns the adapter banner captured during initialization, e.g.
    /// `"ELM327 v1.5"`.
    pub fn adapter_banner(&self) -> Option<&str> {
        self.adapter_banner.as_deref()
    }

    /// Sends a mode command that has no PID, such as `03` (stored DTCs) or `04`
    /// (clear DTCs).
    ///
    /// Returns the data bytes after the positive-response echo.
    pub async fn query(&mut self, mode: u8) -> Result<Vec<u8>, Error> {
        let command = format!("{mode:02X}");
        let lines = self.request(&command).await?;
        check_query_errors(&lines, &command)?;
        first_block(&lines, &[mode.wrapping_add(0x40)])
    }

    /// Sends one PID request, e.g. mode `0x01`, PID `0x0C`, and returns the data
    /// bytes after the positive-response echo.
    ///
    /// Modes `0x21` and `0x22` use a 16-bit PID; every other mode uses the low
    /// byte of `pid`.
    pub async fn query_pid(&mut self, mode: u8, pid: u16) -> Result<Vec<u8>, Error> {
        let pid_bytes = pid_bytes(mode, pid)?;
        let mut command = format!("{mode:02X}");
        for byte in &pid_bytes {
            let _ = write!(command, "{byte:02X}");
        }
        let mut expected = vec![mode.wrapping_add(0x40)];
        expected.extend_from_slice(&pid_bytes);

        let lines = self.request(&command).await?;
        check_query_errors(&lines, &command)?;
        first_block(&lines, &expected)
    }

    /// Engine speed in RPM (PID `010C`, formula `(A * 256 + B) / 4`).
    pub async fn engine_rpm(&mut self) -> Result<f64, Error> {
        let data = self.query_pid(0x01, 0x0C).await?;
        Ok(f64::from(u16_value(&data, "010C")?) / 4.0)
    }

    /// Vehicle speed in km/h (PID `010D`, formula `A`).
    pub async fn vehicle_speed_kmh(&mut self) -> Result<f64, Error> {
        let data = self.query_pid(0x01, 0x0D).await?;
        Ok(f64::from(data_value(&data, "010D")?[0]))
    }

    /// Engine coolant temperature in degrees Celsius (PID `0105`, formula
    /// `A - 40`).
    pub async fn coolant_c(&mut self) -> Result<f64, Error> {
        let data = self.query_pid(0x01, 0x05).await?;
        Ok(f64::from(data_value(&data, "0105")?[0]) - 40.0)
    }

    /// Fuel tank level in percent (PID `012F`, formula `A * 100 / 255`).
    pub async fn fuel_level_percent(&mut self) -> Result<f64, Error> {
        let data = self.query_pid(0x01, 0x2F).await?;
        Ok(f64::from(data_value(&data, "012F")?[0]) * 100.0 / 255.0)
    }

    /// Intake air temperature in degrees Celsius (PID `010F`, formula `A - 40`).
    pub async fn intake_air_c(&mut self) -> Result<f64, Error> {
        let data = self.query_pid(0x01, 0x0F).await?;
        Ok(f64::from(data_value(&data, "010F")?[0]) - 40.0)
    }

    /// Control module voltage in volts (PID `0142`, formula
    /// `(A * 256 + B) / 1000`).
    pub async fn control_module_voltage(&mut self) -> Result<f64, Error> {
        let data = self.query_pid(0x01, 0x42).await?;
        Ok(f64::from(u16_value(&data, "0142")?) / 1000.0)
    }

    /// Monitor status: malfunction indicator lamp and stored DTC count
    /// (PID `0101`).
    pub async fn monitor_status(&mut self) -> Result<MonitorStatus, Error> {
        let data = self.query_pid(0x01, 0x01).await?;
        let first = data_value(&data, "0101")?[0];
        Ok(MonitorStatus {
            mil_on: first & 0x80 != 0,
            dtc_count: first & 0x7F,
        })
    }

    /// Stored diagnostic trouble codes (mode `03`), e.g. `["P0133"]`.
    ///
    /// The DTC count from mode `01`, PID `01` disambiguates the CAN layout
    /// (first byte is the count) from the older ISO 9141/KWP layout (no count
    /// byte). The current adapter protocol is read once with `ATDPN` to pick the
    /// preferred interpretation; the count still corrects a mismatch. A vehicle
    /// with zero stored DTCs returns an empty list without sending mode `03`.
    pub async fn stored_dtcs(&mut self) -> Result<Vec<String>, Error> {
        let count = match self.monitor_status().await {
            Ok(status) => Some(status.dtc_count),
            Err(Error::NoData) | Err(Error::UnsupportedPid(_)) => None,
            Err(error) => return Err(error),
        };

        if count == Some(0) {
            return Ok(Vec::new());
        }

        let block = match self.query(0x03).await {
            Ok(block) => block,
            Err(Error::NoData) if count.is_none() => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };

        let can_protocol = self.is_can_protocol().await;
        let preferred_start = match can_protocol {
            Some(true) => 1,
            Some(false) => 0,
            None if block.len() % 2 == 1 => 1,
            None => 0,
        };

        let mut codes = crate::parse::decode_dtcs(&block, preferred_start);
        if let Some(count) = count {
            let count = usize::from(count);
            if codes.len() != count {
                let alternative = crate::parse::decode_dtcs(&block, 1 - preferred_start);
                if alternative.len() == count {
                    codes = alternative;
                }
            }
            codes.truncate(count);
        }
        Ok(codes)
    }

    /// Reads the VIN (mode `09`, PID `02`), reassembling the ISO-TP frames the
    /// adapter prints for multi-frame responses.
    pub async fn vin(&mut self) -> Result<String, Error> {
        let lines = self.request("0902").await?;
        check_query_errors(&lines, "0902")?;
        let block = first_block(&lines, &[0x49, 0x02])?;
        parse_vin(block)
    }

    /// Reads one manufacturer-specific PID and applies its formula.
    pub async fn query_manufacturer_pid(&mut self, pid: &Pid) -> Result<f64, Error> {
        let data = self.query_pid(pid.mode, pid.code).await?;
        pid.formula.apply(&data)
    }

    /// Polls every PID in `pids`, skipping the ones the vehicle does not answer
    /// (`NO DATA` or `?`).
    ///
    /// Other errors abort the poll, because they usually mean the link dropped.
    /// Results are `(pid.name, value)` pairs in insertion order.
    pub async fn query_manufacturer_pids(
        &mut self,
        pids: &ManufacturerPids,
    ) -> Result<Vec<(String, f64)>, Error> {
        let mut values = Vec::with_capacity(pids.len());
        for pid in pids.iter() {
            match self.query_manufacturer_pid(pid).await {
                Ok(value) => values.push((pid.name.clone(), value)),
                Err(Error::NoData) | Err(Error::UnsupportedPid(_)) => continue,
                Err(error) => return Err(error),
            }
        }
        Ok(values)
    }

    /// Registers the manufacturer PID used to fill
    /// [`TelemetrySample::soc_percent`] in [`Elm327Client::sample`].
    ///
    /// State of charge is not a reliably standard OBD-II PID; the caller (a
    /// vehicle profile in the services layer) supplies the Leaf/Hyundai/Kia
    /// specific PID here.
    pub fn set_soc_pid(&mut self, pid: Pid) {
        self.soc_pid = Some(pid);
    }

    /// Removes the state-of-charge PID configured with
    /// [`Elm327Client::set_soc_pid`].
    pub fn clear_soc_pid(&mut self) {
        self.soc_pid = None;
    }

    /// Polls the standard gauges into one [`TelemetrySample`].
    ///
    /// Populates speed (`010D`), RPM (`010C`), coolant (`0105`), fuel level
    /// (`012F`) and control module voltage (`0142`). Those five PIDs are
    /// required: a vehicle that answers `NO DATA` for one of them makes this
    /// method return [`Error::NoData`]. VIN and DTCs are best effort (the VIN is
    /// cached after the first successful read), and state of charge is filled
    /// only when a manufacturer PID was registered with
    /// [`Elm327Client::set_soc_pid`].
    pub async fn sample(&mut self) -> Result<TelemetrySample, Error> {
        let speed_kmh = self.vehicle_speed_kmh().await?;
        let rpm = self.engine_rpm().await?;
        let coolant_c = self.coolant_c().await?;
        let fuel_percent = self.fuel_level_percent().await?;
        let voltage = self.control_module_voltage().await?;

        let vin = match self.cached_vin().await {
            Ok(vin) => Some(vin),
            Err(Error::NoData) | Err(Error::UnsupportedPid(_)) | Err(Error::Malformed(_)) => None,
            Err(error) => return Err(error),
        };

        let dtcs = match self.stored_dtcs().await {
            Ok(dtcs) => dtcs,
            Err(Error::NoData) | Err(Error::UnsupportedPid(_)) => Vec::new(),
            Err(error) => return Err(error),
        };

        let soc_percent = match self.soc_pid.clone() {
            Some(pid) => match self.query_manufacturer_pid(&pid).await {
                Ok(value) => Some(value),
                Err(Error::NoData) | Err(Error::UnsupportedPid(_)) => None,
                Err(error) => return Err(error),
            },
            None => None,
        };

        Ok(TelemetrySample {
            speed_kmh,
            rpm,
            coolant_c,
            fuel_percent,
            soc_percent,
            voltage,
            vin,
            dtcs,
        })
    }

    async fn request(&mut self, command: &str) -> Result<Vec<String>, Error> {
        let raw = self.transport.send(command).await?;
        normalize_response(&raw, command)
    }

    async fn at_command(&mut self, command: &str) -> Result<Vec<String>, Error> {
        let lines = self.request(command).await?;
        if lines.iter().any(|line| line.trim() == "?") {
            return Err(Error::Malformed(format!(
                "the adapter rejected `{command}`"
            )));
        }
        if lines.is_empty() {
            return Err(Error::Malformed(format!("empty response to `{command}`")));
        }
        Ok(lines)
    }

    async fn cached_vin(&mut self) -> Result<String, Error> {
        if let Some(vin) = &self.vin_cache {
            return Ok(vin.clone());
        }
        let vin = self.vin().await?;
        self.vin_cache = Some(vin.clone());
        Ok(vin)
    }

    async fn protocol_number(&mut self) -> Option<u8> {
        if let Some(number) = self.protocol {
            return Some(number);
        }
        if self.protocol_queried {
            return None;
        }
        self.protocol_queried = true;

        let lines = self.request("ATDPN").await.ok()?;
        let number = parse_protocol_number(&lines);
        self.protocol = number;
        number
    }

    async fn is_can_protocol(&mut self) -> Option<bool> {
        let number = self.protocol_number().await?;
        Some(matches!(number, 6..=12))
    }
}

fn pid_bytes(mode: u8, pid: u16) -> Result<Vec<u8>, Error> {
    match mode {
        0x21 | 0x22 => Ok(vec![(pid >> 8) as u8, pid as u8]),
        _ if pid <= 0xFF => Ok(vec![pid as u8]),
        _ => Err(Error::UnsupportedPid(format!("{mode:02X}{pid:04X}"))),
    }
}

fn data_value<'a>(data: &'a [u8], pid: &str) -> Result<&'a [u8], Error> {
    if data.is_empty() {
        Err(Error::Malformed(format!(
            "PID {pid} returned no data bytes"
        )))
    } else {
        Ok(data)
    }
}

fn u16_value(data: &[u8], pid: &str) -> Result<u16, Error> {
    if data.len() < 2 {
        return Err(Error::Malformed(format!(
            "PID {pid} returned {} byte(s), expected 2",
            data.len()
        )));
    }
    Ok(u16::from(data[0]) << 8 | u16::from(data[1]))
}

/// Parses the `ATDPN` answer, e.g. `A6`, `6` or a textual protocol description.
///
/// Protocol numbers 1-5 are the older J1850/ISO 9141/KWP families; 6-9, A, B and
/// C are CAN families.
fn parse_protocol_number(lines: &[String]) -> Option<u8> {
    let line = lines.last()?.trim();
    let upper = line.to_ascii_uppercase();

    if upper.contains("15765") || upper.contains("CAN") {
        return Some(6);
    }
    if upper.contains("9141") || upper.contains("14230") || upper.contains("KWP") {
        return Some(3);
    }

    let digits = upper.trim_start_matches('A');
    let number = u8::from_str_radix(digits, 16).ok()?;
    (number != 0).then_some(number)
}
