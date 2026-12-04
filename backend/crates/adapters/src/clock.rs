//! Wall clock used by session and transaction expirations.

use std::time::{SystemTime, UNIX_EPOCH};

use pekwaab_domain::auth::Clock;

/// Real clock backed by the system time.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis() as i64)
            .unwrap_or_default()
    }
}
