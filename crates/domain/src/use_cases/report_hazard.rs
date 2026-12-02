//! Reports a hazard, merging duplicates within the dedupe radius.

use crate::entities::{GeoPoint, Hazard, HazardKind};
use crate::ports::{Clock, HazardRepository};
use crate::DomainError;

pub struct ReportHazard<'a> {
    pub hazards: &'a dyn HazardRepository,
    pub clock: &'a dyn Clock,
}

impl ReportHazard<'_> {
    /// Validates the report, merges a nearby duplicate or creates a new hazard with its TTL.
    pub fn execute(
        &self,
        kind: HazardKind,
        point: GeoPoint,
        idempotency_key: Option<&str>,
    ) -> Result<Hazard, DomainError> {
        let now = self.clock.now_ms();
        // An offline replay with the same key must return the original hazard, not add a confirmation.
        if let Some(key) = idempotency_key {
            if let Some(existing) = self.hazards.find_idempotent(key) {
                return Ok(existing);
            }
        }
        if let Some(mut duplicate) = self.hazards.find_duplicate(kind, point, now) {
            duplicate.confirm();
            self.hazards.save(&duplicate)?;
            return Ok(duplicate);
        }
        let hazard = Hazard::new_with_key(kind, point, now, idempotency_key.map(str::to_string))?;
        self.hazards.save(&hazard)?;
        Ok(hazard)
    }
}
