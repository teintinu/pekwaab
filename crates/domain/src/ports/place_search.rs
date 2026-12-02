use crate::entities::{GeoBox, Place};
use crate::DomainError;

/// A place search / geocoding source (Nominatim, a self-hosted Photon, static demo data).
pub trait PlaceSearchProvider: Send + Sync {
    /// Searches `query` inside `bbox` (or worldwide when `None`), returning at most `limit` places.
    fn search(
        &self,
        query: &str,
        bbox: Option<GeoBox>,
        limit: usize,
    ) -> Result<Vec<Place>, DomainError>;
}
