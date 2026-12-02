//! Flushes offline hazard reports, in order, with idempotency and bounded retries.

use crate::entities::{Hazard, PendingHazardReport, SyncSummary};
use crate::ports::{Clock, PendingHazardQueue};
use crate::DomainError;

/// After this many failed uploads the report is kept but no longer retried automatically; the UI must
/// offer a manual retry or discard.
pub const MAX_UPLOAD_ATTEMPTS: u32 = 5;

pub struct SyncOfflineHazards<'a> {
    pub queue: &'a dyn PendingHazardQueue,
    pub clock: &'a dyn Clock,
}

impl SyncOfflineHazards<'_> {
    /// Uploads pending reports oldest-first. The uploader receives the report (with its idempotency key)
    /// and must forward it to the API unchanged.
    ///
    /// Rules: successful uploads leave the queue; failures increment `attempts` and stay; reports at
    /// `MAX_UPLOAD_ATTEMPTS` are skipped and counted as failed so the caller can surface them.
    pub fn execute<F>(&self, mut upload: F) -> Result<SyncSummary, DomainError>
    where
        F: FnMut(&PendingHazardReport) -> Result<Hazard, DomainError>,
    {
        let _now = self.clock.now_ms();
        let mut reports = self.queue.pending();
        reports.sort_by_key(|report| (report.created_at_ms, report.idempotency_key.clone()));
        let mut summary = SyncSummary::default();

        for report in reports {
            if report.attempts >= MAX_UPLOAD_ATTEMPTS {
                summary.failed += 1;
                summary
                    .errors
                    .push(format!("{}: retry limit reached", report.idempotency_key));
                continue;
            }
            match upload(&report) {
                Ok(_) => {
                    self.queue.remove(&report.idempotency_key)?;
                    summary.synced += 1;
                }
                Err(error) => {
                    self.queue.record_attempt(&report.idempotency_key)?;
                    summary.failed += 1;
                    summary
                        .errors
                        .push(format!("{}: {error}", report.idempotency_key));
                }
            }
        }
        summary.remaining = self.queue.pending().len() as u32;
        Ok(summary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::HazardKind;
    use crate::ports::Clock;
    use std::sync::Mutex;

    struct FixedClock(u64);
    impl Clock for FixedClock {
        fn now_ms(&self) -> u64 {
            self.0
        }
    }

    #[derive(Default)]
    struct MemoryQueue {
        reports: Mutex<Vec<PendingHazardReport>>,
    }

    impl PendingHazardQueue for MemoryQueue {
        fn enqueue(&self, report: PendingHazardReport) -> Result<(), DomainError> {
            self.reports.lock().unwrap().push(report);
            Ok(())
        }

        fn pending(&self) -> Vec<PendingHazardReport> {
            self.reports.lock().unwrap().clone()
        }

        fn remove(&self, idempotency_key: &str) -> Result<(), DomainError> {
            self.reports
                .lock()
                .unwrap()
                .retain(|report| report.idempotency_key != idempotency_key);
            Ok(())
        }

        fn record_attempt(&self, idempotency_key: &str) -> Result<(), DomainError> {
            for report in self.reports.lock().unwrap().iter_mut() {
                if report.idempotency_key == idempotency_key {
                    report.attempts += 1;
                }
            }
            Ok(())
        }
    }

    fn report(key: &str, created_at_ms: u64) -> PendingHazardReport {
        PendingHazardReport::new(
            key.into(),
            HazardKind::Pothole,
            crate::entities::GeoPoint {
                lat: -23.5,
                lon: -46.6,
                altitude_m: None,
                timestamp_ms: created_at_ms,
            },
            created_at_ms,
        )
        .unwrap()
    }

    #[test]
    fn uploads_in_order_and_clears_successes() {
        let queue = MemoryQueue::default();
        queue.enqueue(report("b", 2)).unwrap();
        queue.enqueue(report("a", 1)).unwrap();
        let clock = FixedClock(10);
        let mut seen = Vec::new();
        let summary = SyncOfflineHazards {
            queue: &queue,
            clock: &clock,
        }
        .execute(|pending| {
            seen.push(pending.idempotency_key.clone());
            Ok(
                crate::entities::Hazard::new(pending.kind, pending.point(), pending.created_at_ms)
                    .unwrap(),
            )
        })
        .unwrap();
        assert_eq!(seen, vec!["a", "b"]);
        assert_eq!(summary.synced, 2);
        assert_eq!(summary.remaining, 0);
    }

    #[test]
    fn failures_stay_with_incremented_attempts() {
        let queue = MemoryQueue::default();
        queue.enqueue(report("a", 1)).unwrap();
        let clock = FixedClock(10);
        let summary = SyncOfflineHazards {
            queue: &queue,
            clock: &clock,
        }
        .execute(|_| Err(DomainError::Upstream("offline".into())))
        .unwrap();
        assert_eq!(summary.failed, 1);
        assert_eq!(summary.remaining, 1);
        assert_eq!(queue.pending()[0].attempts, 1);
    }

    #[test]
    fn stops_retrying_at_the_limit() {
        let queue = MemoryQueue::default();
        let mut pending = report("a", 1);
        pending.attempts = MAX_UPLOAD_ATTEMPTS;
        queue.enqueue(pending).unwrap();
        let clock = FixedClock(10);
        let summary = SyncOfflineHazards {
            queue: &queue,
            clock: &clock,
        }
        .execute(|_| unreachable!("must not upload"))
        .unwrap();
        assert_eq!(summary.failed, 1);
        assert_eq!(summary.remaining, 1);
    }
}
