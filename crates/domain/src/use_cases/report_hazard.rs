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
    pub fn execute(&self, kind: HazardKind, point: GeoPoint) -> Result<Hazard, DomainError> {
        let now = self.clock.now_ms();
        if let Some(mut duplicate) = self.hazards.find_duplicate(kind, point, now) {
            duplicate.confirm();
            self.hazards.save(&duplicate)?;
            return Ok(duplicate);
        }
        let hazard = Hazard::new(kind, point, now)?;
        self.hazards.save(&hazard)?;
        Ok(hazard)
    }
}
