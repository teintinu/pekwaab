use crate::entities::VehicleProfile;
use crate::DomainError;

/// Persistence for the single vehicle profile of v0.0.1 (multi-vehicle comes later).
pub trait VehicleRepository: Send + Sync {
    fn get(&self) -> Option<VehicleProfile>;
    fn save(&self, profile: &VehicleProfile) -> Result<(), DomainError>;
}
