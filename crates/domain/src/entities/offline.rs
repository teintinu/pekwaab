//! Offline-first primitives: reports and areas prepared while disconnected.

use serde::{Deserialize, Serialize};

use crate::entities::{GeoPoint, HazardKind};
use crate::DomainError;

/// A hazard report captured without a connection.
///
/// The `idempotency_key` is generated once on the device; replaying the same report after a crash or a
/// failed upload must never create a second hazard nor inflate its confidence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingHazardReport {
    pub idempotency_key: String,
    pub kind: HazardKind,
    pub lat: f64,
    pub lon: f64,
    #[serde(default)]
    pub altitude_m: Option<f64>,
    pub created_at_ms: u64,
    #[serde(default)]
    pub attempts: u32,
}

impl PendingHazardReport {
    pub fn new(
        idempotency_key: String,
        kind: HazardKind,
        point: GeoPoint,
        created_at_ms: u64,
    ) -> Result<Self, DomainError> {
        point.validate()?;
        if idempotency_key.trim().is_empty() {
            return Err(DomainError::Validation(
                "idempotency_key must not be empty".into(),
            ));
        }
        Ok(Self {
            idempotency_key,
            kind,
            lat: point.lat,
            lon: point.lon,
            altitude_m: point.altitude_m,
            created_at_ms,
            attempts: 0,
        })
    }

    pub fn point(&self) -> GeoPoint {
        GeoPoint {
            lat: self.lat,
            lon: self.lon,
            altitude_m: self.altitude_m,
            timestamp_ms: self.created_at_ms,
        }
    }
}

/// Outcome of one sync attempt.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncSummary {
    pub synced: u32,
    pub failed: u32,
    pub remaining: u32,
    pub errors: Vec<String>,
}

/// A rectangle that must be available offline (map tiles, hazards, traffic).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OfflineCoverage {
    pub min_lat: f64,
    pub min_lon: f64,
    pub max_lat: f64,
    pub max_lon: f64,
    /// Extra margin around the route, in kilometres.
    pub corridor_km: f64,
}

impl OfflineCoverage {
    pub fn contains(&self, point: GeoPoint) -> bool {
        (self.min_lat..=self.max_lat).contains(&point.lat)
            && (self.min_lon..=self.max_lon).contains(&point.lon)
    }
}
