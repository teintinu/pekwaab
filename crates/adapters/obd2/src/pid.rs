//! Descriptions for manufacturer-specific PIDs.

use crate::Error;

/// How a PID's data bytes map to a numeric value.
///
/// Only linear decoders are built in. That covers the common Leaf/Hyundai/Kia
/// style state-of-charge and battery-temperature PIDs, where a byte or a
/// big-endian 16-bit word is scaled and offset. Non-linear manufacturer PIDs
/// (bit fields, frame reassembly) need a dedicated adapter method for now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Formula {
    /// `A * scale + offset`, where `A` is the first data byte.
    U8 {
        /// Multiplier applied to the raw byte.
        scale: f64,
        /// Value added after scaling (e.g. `-40.0` for temperatures).
        offset: f64,
    },
    /// `(A * 256 + B) * scale + offset`, a big-endian two-byte value.
    U16 {
        /// Multiplier applied to the raw 16-bit value.
        scale: f64,
        /// Value added after scaling.
        offset: f64,
    },
}

impl Formula {
    /// Applies the formula to the data bytes of a PID response, i.e. the bytes
    /// after the mode/PID echo.
    pub fn apply(self, data: &[u8]) -> Result<f64, Error> {
        match self {
            Self::U8 { scale, offset } => data
                .first()
                .map(|a| f64::from(*a) * scale + offset)
                .ok_or_else(|| {
                    Error::Malformed("manufacturer PID returned no data bytes".to_owned())
                }),
            Self::U16 { scale, offset } => data
                .get(..2)
                .map(|bytes| (f64::from(bytes[0]) * 256.0 + f64::from(bytes[1])) * scale + offset)
                .ok_or_else(|| {
                    Error::Malformed(
                        "manufacturer PID returned fewer than two data bytes".to_owned(),
                    )
                }),
        }
    }
}

/// A PID description for a manufacturer-specific (non-standard) quantity.
///
/// Standard mode `01` PIDs have typed accessors on
/// [`Elm327Client`](crate::Elm327Client). This type is the extension point for
/// quantities that differ between vehicles, most notably EV state of charge.
#[derive(Clone, Debug, PartialEq)]
pub struct Pid {
    /// OBD-II mode byte, e.g. `0x22` for manufacturer-specific
    /// "read data by identifier".
    pub mode: u8,
    /// PID code. Modes `0x21` and `0x22` use both bytes; every other mode uses
    /// the low byte.
    pub code: u16,
    /// Human-readable name, e.g. `"HV battery state of charge"`.
    pub name: String,
    /// Conversion from raw data bytes to the reported value.
    pub formula: Formula,
}

impl Pid {
    /// Creates a manufacturer-specific PID description.
    pub fn new(mode: u8, code: u16, name: impl Into<String>, formula: Formula) -> Self {
        Self {
            mode,
            code,
            name: name.into(),
            formula,
        }
    }
}

/// Alias that makes the extension point explicit at call sites.
pub type ManufacturerPid = Pid;

/// An ordered list of manufacturer-specific PIDs.
///
/// A list is useful when a vehicle profile knows several custom PIDs (state of
/// charge, battery temperature, cell voltage, ...). The client polls them with
/// [`Elm327Client::query_manufacturer_pids`](crate::Elm327Client::query_manufacturer_pids)
/// and skips the ones the vehicle does not answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ManufacturerPids {
    pids: Vec<Pid>,
}

impl ManufacturerPids {
    /// Creates an empty list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a PID.
    pub fn push(&mut self, pid: Pid) {
        self.pids.push(pid);
    }

    /// Returns the number of registered PIDs.
    pub fn len(&self) -> usize {
        self.pids.len()
    }

    /// Returns `true` when no PID is registered.
    pub fn is_empty(&self) -> bool {
        self.pids.is_empty()
    }

    /// Iterates over the registered PIDs in insertion order.
    pub fn iter(&self) -> std::slice::Iter<'_, Pid> {
        self.pids.iter()
    }
}
