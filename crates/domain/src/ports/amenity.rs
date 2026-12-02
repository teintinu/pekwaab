use crate::entities::PlaceCandidate;
use crate::DomainError;

/// Supplies places that may become the driver's next stops.
pub trait AmenityProvider: Send + Sync {
    /// Candidates inside the bounding box, with at most one entry per place.
    fn candidates(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<PlaceCandidate>, DomainError>;
}
