//! Lists hazards visible in a bounding box.

use crate::entities::Hazard;
use crate::ports::{Clock, HazardRepository};
use crate::DomainError;

pub struct ListHazards<'a> {
    pub hazards: &'a dyn HazardRepository,
    pub clock: &'a dyn Clock,
}

impl ListHazards<'_> {
    pub fn execute(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<Hazard>, DomainError> {
        if min_lat > max_lat || min_lon > max_lon {
            return Err(DomainError::Validation("bbox min must be <= max".into()));
        }
        let now = self.clock.now_ms();
        Ok(self
            .hazards
            .list_bbox(min_lat, min_lon, max_lat, max_lon)
            .into_iter()
            .filter(|hazard| hazard.is_visible(now))
            .collect())
    }
}
