/// Time source, injected so use cases are deterministic in tests.
pub trait Clock: Send + Sync {
    /// Unix timestamp in milliseconds.
    fn now_ms(&self) -> u64;
}
