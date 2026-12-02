//! Error type shared by the transport and the ELM327 client.

/// Errors produced while talking to an ELM327 adapter.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The underlying Bluetooth or serial link failed.
    #[error("transport error: {0}")]
    Transport(String),
    /// The adapter did not produce a complete response before the transport
    /// deadline expired. Transports own their read deadlines; the client never
    /// blocks forever on its own.
    #[error("timed out waiting for the ELM327 response")]
    Timeout,
    /// The ECU answered `NO DATA` for the request.
    #[error("the vehicle returned NO DATA")]
    NoData,
    /// The adapter answered with a protocol error, an unparsable frame, or too
    /// few data bytes for the requested PID.
    #[error("malformed ELM327 response: {0}")]
    Malformed(String),
    /// The adapter or the vehicle does not implement the requested PID or mode.
    #[error("unsupported PID or command: {0}")]
    UnsupportedPid(String),
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Transport(error.to_string())
    }
}
