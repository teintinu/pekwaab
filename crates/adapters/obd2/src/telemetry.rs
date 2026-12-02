//! Telemetry snapshot handed to the services layer.
//!
//! This struct is an adapter DTO: it reports what the vehicle said, and the
//! services layer decides how to map it into domain entities. It contains no
//! business rules.

/// One OBD-II telemetry snapshot.
///
/// Fields typed `f64` are populated from the standard PIDs listed in the
/// documentation of [`Elm327Client::sample`](crate::Elm327Client::sample).
/// Vehicles that do not implement one of those PIDs make `sample` return
/// [`Error::NoData`](crate::Error::NoData); callers that need partial telemetry
/// on such vehicles can query the individual accessors instead.
///
/// State of charge is deliberately optional: it is not a reliably standard PID
/// (see the crate documentation) and is only filled when a manufacturer PID has
/// been registered with
/// [`Elm327Client::set_soc_pid`](crate::Elm327Client::set_soc_pid).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TelemetrySample {
    /// Vehicle speed in km/h (PID `010D`).
    pub speed_kmh: f64,
    /// Engine speed in revolutions per minute (PID `010C`).
    pub rpm: f64,
    /// Engine coolant temperature in degrees Celsius (PID `0105`).
    pub coolant_c: f64,
    /// Fuel tank level in percent, 0-100 (PID `012F`).
    pub fuel_percent: f64,
    /// High-voltage battery state of charge in percent, 0-100, when a
    /// manufacturer-specific PID is configured and answers.
    pub soc_percent: Option<f64>,
    /// Control module voltage in volts (PID `0142`).
    pub voltage: f64,
    /// Vehicle identification number (mode `09`, PID `02`), when available.
    pub vin: Option<String>,
    /// Stored diagnostic trouble codes (mode `03`), e.g. `"P0133"`.
    pub dtcs: Vec<String>,
}
