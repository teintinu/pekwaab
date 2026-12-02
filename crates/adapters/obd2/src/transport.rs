//! Byte transport seam between the OBD-II client and a Bluetooth link.

use std::collections::{HashMap, VecDeque};

use async_trait::async_trait;

use crate::Error;

/// Upper bound for the bytes read before the ELM327 prompt.
const MAX_RESPONSE_BYTES: usize = 4 * 1024;

/// Byte-oriented link to an ELM327 adapter.
///
/// The trait deliberately contains no platform code: Android, iOS and desktop
/// implementations live outside this crate and are injected as
/// `Elm327Client<MyTransport>`. See the crate README for the Android
/// BluetoothGatt / iOS CoreBluetooth design.
///
/// Implementations must serialize calls (one command at a time), own their read
/// deadlines, and return [`Error::Timeout`] when the vehicle does not answer.
#[async_trait]
pub trait Transport: Send {
    /// Writes the complete byte slice to the adapter.
    ///
    /// BLE implementations must split it into MTU-sized chunks internally.
    async fn write(&mut self, bytes: &[u8]) -> Result<(), Error>;

    /// Reads at least one byte into `buffer`, waiting until data is available.
    ///
    /// Returns the number of bytes written. Returning `0` means the pipe
    /// closed. Implementations must return [`Error::Timeout`] when their read
    /// deadline expires; the client does not add a deadline of its own.
    async fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Error>;

    /// Sends `command` plus `\r` and collects the response up to the `>` prompt.
    ///
    /// The default implementation builds on [`Transport::write`] and
    /// [`Transport::read`]; override it only when the platform pipe has its own
    /// framing. Everything from the first `>` onwards is discarded.
    async fn send(&mut self, command: &str) -> Result<String, Error> {
        let mut request = Vec::with_capacity(command.len() + 1);
        request.extend_from_slice(command.as_bytes());
        request.push(b'\r');
        self.write(&request).await?;

        let mut response = Vec::new();
        let mut chunk = [0u8; 256];
        loop {
            let read = self.read(&mut chunk).await?;
            if read == 0 {
                return Err(Error::Transport(
                    "transport closed before the ELM327 prompt".to_owned(),
                ));
            }
            response.extend_from_slice(&chunk[..read]);
            if let Some(prompt) = response.iter().position(|byte| *byte == b'>') {
                response.truncate(prompt);
                break;
            }
            if response.len() > MAX_RESPONSE_BYTES {
                return Err(Error::Malformed(format!(
                    "response to `{command}` exceeded {MAX_RESPONSE_BYTES} bytes"
                )));
            }
        }

        Ok(String::from_utf8_lossy(&response).into_owned())
    }
}

#[async_trait]
impl<T: Transport + ?Sized> Transport for Box<T> {
    async fn write(&mut self, bytes: &[u8]) -> Result<(), Error> {
        self.as_mut().write(bytes).await
    }

    async fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Error> {
        self.as_mut().read(buffer).await
    }

    async fn send(&mut self, command: &str) -> Result<String, Error> {
        self.as_mut().send(command).await
    }
}

/// In-memory [`Transport`] for tests.
///
/// Replies are keyed by command and consumed in FIFO order, so a command can be
/// queued more than once. A `write` without a queued reply fails with
/// [`Error::Transport`], which usually points at an unexpected request in the
/// client under test. Reading from an exhausted reply fails with
/// [`Error::Timeout`], which is how tests simulate a missing ELM327 prompt.
///
/// ```
/// use pekwaab_obd2::{MockTransport, Transport};
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// let mut transport = MockTransport::new().reply("010D", "41 0D 32");
/// let response = transport.send("010D").await.unwrap();
/// assert_eq!(response.trim(), "41 0D 32");
/// assert_eq!(transport.written_commands(), ["010D"]);
/// # }
/// ```
#[derive(Debug, Default)]
pub struct MockTransport {
    replies: HashMap<String, VecDeque<Vec<u8>>>,
    written: Vec<String>,
    pending: VecDeque<u8>,
}

impl MockTransport {
    /// Creates a transport with no queued replies.
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues a response for `command`.
    ///
    /// `body` is the adapter text without the prompt; the realistic `\r\r>`
    /// terminator is appended. Use [`MockTransport::raw_reply`] to control every
    /// byte, for example to omit the prompt in a timeout test.
    pub fn reply(mut self, command: &str, body: &str) -> Self {
        let response = if body.contains('>') {
            body.to_owned()
        } else {
            format!("{body}\r\r>")
        };
        self.queue(command, response.into_bytes());
        self
    }

    /// Queues an exact byte sequence for `command`, prompt included or not.
    pub fn raw_reply(mut self, command: &str, response: &str) -> Self {
        self.queue(command, response.as_bytes().to_vec());
        self
    }

    /// Returns the commands written so far, in order and without the trailing
    /// carriage return.
    pub fn written_commands(&self) -> &[String] {
        &self.written
    }

    fn queue(&mut self, command: &str, response: Vec<u8>) {
        self.replies
            .entry(command.to_owned())
            .or_default()
            .push_back(response);
    }
}

#[async_trait]
impl Transport for MockTransport {
    async fn write(&mut self, bytes: &[u8]) -> Result<(), Error> {
        let command = String::from_utf8_lossy(bytes).trim().to_owned();
        self.written.push(command.clone());

        let Some(queue) = self.replies.get_mut(&command) else {
            return Err(Error::Transport(format!(
                "mock transport has no reply queued for `{command}`"
            )));
        };
        let Some(response) = queue.pop_front() else {
            return Err(Error::Transport(format!(
                "mock transport ran out of replies for `{command}`"
            )));
        };
        self.pending = VecDeque::from(response);
        Ok(())
    }

    async fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Error> {
        if self.pending.is_empty() {
            return Err(Error::Timeout);
        }
        let count = buffer.len().min(self.pending.len());
        for slot in buffer.iter_mut().take(count) {
            if let Some(byte) = self.pending.pop_front() {
                *slot = byte;
            }
        }
        Ok(count)
    }
}
