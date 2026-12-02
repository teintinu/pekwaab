use crate::entities::{GeoPoint, Hazard};
use crate::DomainError;

/// Storage and query of community hazards.
pub trait HazardRepository: Send + Sync {
    fn list_bbox(&self, min_lat: f64, min_lon: f64, max_lat: f64, max_lon: f64) -> Vec<Hazard>;
    fn get(&self, id: uuid::Uuid) -> Option<Hazard>;
    fn save(&self, hazard: &Hazard) -> Result<(), DomainError>;
    /// Finds the hazard created for this idempotency key, if any.
    fn find_idempotent(&self, idempotency_key: &str) -> Option<Hazard>;
    /// Finds a visible hazard of the same kind within the dedupe radius.
    fn find_duplicate(
        &self,
        kind: crate::entities::HazardKind,
        point: GeoPoint,
        now_ms: u64,
    ) -> Option<Hazard>;
}
