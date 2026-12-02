//! Confirms or denies a hazard, hiding it when the community rejects it.

use crate::entities::Hazard;
use crate::ports::{Clock, HazardRepository};
use crate::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HazardVote {
    Confirm,
    Deny,
}

pub struct VoteHazard<'a> {
    pub hazards: &'a dyn HazardRepository,
    pub clock: &'a dyn Clock,
}

impl VoteHazard<'_> {
    /// Applies a vote. Three denials with confidence below 0.25 expire the hazard immediately.
    pub fn execute(&self, id: uuid::Uuid, vote: HazardVote) -> Result<Hazard, DomainError> {
        let mut hazard = self
            .hazards
            .get(id)
            .ok_or_else(|| DomainError::NotFound(format!("hazard {id}")))?;
        let now = self.clock.now_ms();
        if !hazard.is_visible(now) {
            return Err(DomainError::Conflict(format!(
                "hazard {id} is already expired"
            )));
        }
        match vote {
            HazardVote::Confirm => hazard.confirm(),
            HazardVote::Deny => hazard.deny(),
        }
        if hazard.denials >= 3 && hazard.confidence < 0.25 {
            hazard.expires_at_ms = now;
        }
        self.hazards.save(&hazard)?;
        Ok(hazard)
    }
}
