use crate::entities::PendingHazardReport;
use crate::DomainError;

/// Device-side queue of hazard reports waiting for connectivity.
///
/// Implementations live in the clients (IndexedDB, Room, Core Data); the retry rules live in the
/// domain [`crate::use_cases::SyncOfflineHazards`] use case.
pub trait PendingHazardQueue: Send + Sync {
    fn enqueue(&self, report: PendingHazardReport) -> Result<(), DomainError>;
    fn pending(&self) -> Vec<PendingHazardReport>;
    fn remove(&self, idempotency_key: &str) -> Result<(), DomainError>;
    fn record_attempt(&self, idempotency_key: &str) -> Result<(), DomainError>;
}
