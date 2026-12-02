//! OBD-II over Bluetooth for Pekwaab.
//!
//! `pekwaab-obd2` is the adapter crate for ELM327-based OBD-II dongles. It owns
//! the wire protocol (AT initialization, ELM327 response cleaning, frame
//! parsing and unit conversion) and exposes typed telemetry. It contains **no
//! business rules**: the services layer maps [`TelemetrySample`] and the typed
//! accessors into domain entities.
//!
//! # Design
//!
//! - [`Transport`] is the byte-level seam to a Bluetooth/serial pipe. This crate
//!   never links a platform BLE library; Android, iOS and desktop implementations
//!   live outside it (see the crate README for the BluetoothGatt/CoreBluetooth
//!   design note and the iOS MFi/SPP caveat).
//! - [`Elm327Client`] runs the standard initialization sequence (`ATZ`, `ATE0`,
//!   `ATL0`, `ATSP0`), sends mode/PID requests, strips `SEARCHING...`, the
//!   command echo and the `>` prompt, and decodes the answer.
//! - [`MockTransport`] replays canned adapter responses, so the parser and the
//!   client are tested without hardware.
//! - [`Error`] is a small `thiserror` enum: [`Error::Transport`],
//!   [`Error::Timeout`], [`Error::NoData`], [`Error::Malformed`] and
//!   [`Error::UnsupportedPid`].
//!
//! # Standard PIDs implemented
//!
//! `A` is the first data byte, `B` the second.
//!
//! | Request | Quantity | Method | Formula |
//! |---|---|---|---|
//! | `010C` | engine speed | [`Elm327Client::engine_rpm`] | `(A * 256 + B) / 4` RPM |
//! | `010D` | vehicle speed | [`Elm327Client::vehicle_speed_kmh`] | `A` km/h |
//! | `0105` | coolant temperature | [`Elm327Client::coolant_c`] | `A - 40` °C |
//! | `012F` | fuel level | [`Elm327Client::fuel_level_percent`] | `A * 100 / 255` % |
//! | `010F` | intake air temperature | [`Elm327Client::intake_air_c`] | `A - 40` °C |
//! | `0142` | control module voltage | [`Elm327Client::control_module_voltage`] | `(A * 256 + B) / 1000` V |
//! | `0101` | monitor status | [`Elm327Client::monitor_status`] | bit 7 of `A` = MIL, bits 6..0 = DTC count |
//! | `03` | stored DTCs | [`Elm327Client::stored_dtcs`] | two bytes per code, `P`/`C`/`B`/`U` |
//! | `0902` | VIN | [`Elm327Client::vin`] | 17 ASCII characters, multi-frame |
//!
//! # EV state of charge is not a standard PID
//!
//! There is no portably supported standard mode `01` PID that reports an EV's
//! high-voltage battery state of charge on every vehicle. Some plug-in hybrids
//! expose a battery-pack percentage, some manufacturers require mode `0x22`
//! identifiers, and Nissan Leaf battery data is commonly read from
//! manufacturer CAN frames. Any hard-coded SOC PID would be wrong for most cars.
//!
//! For that reason the client does not pretend SOC is standard. Vehicle-specific
//! PIDs are described with [`Pid`] (aliased as [`ManufacturerPid`]) and polled
//! with [`Elm327Client::query_manufacturer_pid`] or
//! [`Elm327Client::query_manufacturer_pids`]. A whole list is carried by
//! [`ManufacturerPids`]. `sample` fills [`TelemetrySample::soc_percent`] only
//! when a PID was registered with [`Elm327Client::set_soc_pid`]. Formulas are
//! linear (`A * scale + offset` or a big-endian 16-bit word); a
//! Leaf/Hyundai/Kia style SOC PID fits that shape, while non-linear or
//! multi-frame manufacturer data needs a dedicated method later.
//!
//! # Example
//!
//! ```
//! use pekwaab_obd2::{Elm327Client, MockTransport};
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), pekwaab_obd2::Error> {
//! let transport = MockTransport::new()
//!     .reply("ATZ", "ELM327 v1.5")
//!     .reply("ATE0", "OK")
//!     .reply("ATL0", "OK")
//!     .reply("ATSP0", "OK")
//!     .reply("010D", "41 0D 32");
//!
//! let mut client = Elm327Client::new(transport);
//! client.initialize().await?;
//! assert_eq!(client.adapter_banner(), Some("ELM327 v1.5"));
//! assert_eq!(client.vehicle_speed_kmh().await?, 50.0);
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod client;
mod error;
mod parse;
mod pid;
mod telemetry;
mod transport;

pub use client::{Elm327Client, MonitorStatus};
pub use error::Error;
pub use pid::{Formula, ManufacturerPid, ManufacturerPids, Pid};
pub use telemetry::TelemetrySample;
pub use transport::{MockTransport, Transport};
