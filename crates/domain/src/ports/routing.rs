use crate::entities::{GeoPoint, Route};
use crate::DomainError;

/// A routing engine (OSRM, Valhalla, a self-hosted graph or the straight-line demo provider).
pub trait RoutingProvider: Send + Sync {
    /// Plans a route through the waypoints, in order.
    fn route(&self, waypoints: &[GeoPoint]) -> Result<Route, DomainError>;
}
