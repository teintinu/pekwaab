//! Community road hazards.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::{haversine_m, GeoPoint};
use crate::DomainError;

/// Reports closer than this are merged into one hazard.
pub const DEDUPE_RADIUS_M: f64 = 100.0;

/// Kinds of hazard a driver may report.
///
/// `police` is intentionally absent: it has the highest abuse rate, carries legal exposure in several
/// countries and adds no navigation value (decision D8 of the EV plan).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HazardKind {
    Accident,
    Hazard,
    Pothole,
    RoadClosure,
    Construction,
    StoppedVehicle,
    Flooding,
    Debris,
    Animal,
}

impl HazardKind {
    /// How long a report of this kind stays valid.
    pub fn ttl_ms(self) -> u64 {
        match self {
            HazardKind::Accident => 60 * 60 * 1000,
            HazardKind::Hazard => 6 * 60 * 60 * 1000,
            HazardKind::Pothole => 90 * 24 * 60 * 60 * 1000,
            HazardKind::RoadClosure | HazardKind::Construction => 7 * 24 * 60 * 60 * 1000,
            HazardKind::StoppedVehicle => 30 * 60 * 1000,
            HazardKind::Flooding => 12 * 60 * 60 * 1000,
            HazardKind::Debris | HazardKind::Animal => 3 * 60 * 60 * 1000,
        }
    }
}

/// A confirmed or reported road hazard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hazard {
    pub id: Uuid,
    pub kind: HazardKind,
    pub lat: f64,
    pub lon: f64,
    pub reported_at_ms: u64,
    pub expires_at_ms: u64,
    pub confidence: f64,
    pub confirmations: u32,
    pub denials: u32,
    /// Client-provided key that makes offline replays idempotent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
}

impl Hazard {
    /// Creates a hazard from a validated position, applying the kind's TTL.
    pub fn new(kind: HazardKind, point: GeoPoint, now_ms: u64) -> Result<Self, DomainError> {
        Self::new_with_key(kind, point, now_ms, None)
    }

    /// Creates a hazard carrying the client idempotency key used by offline sync.
    pub fn new_with_key(
        kind: HazardKind,
        point: GeoPoint,
        now_ms: u64,
        idempotency_key: Option<String>,
    ) -> Result<Self, DomainError> {
        point.validate()?;
        Ok(Self {
            id: Uuid::new_v4(),
            kind,
            lat: point.lat,
            lon: point.lon,
            reported_at_ms: now_ms,
            expires_at_ms: now_ms + kind.ttl_ms(),
            confidence: 0.6,
            confirmations: 0,
            denials: 0,
            idempotency_key,
        })
    }

    pub fn is_visible(&self, now_ms: u64) -> bool {
        self.expires_at_ms > now_ms
    }

    /// Whether a new report of the same kind at `point` duplicates this hazard.
    pub fn is_duplicate(&self, kind: HazardKind, point: GeoPoint, now_ms: u64) -> bool {
        if self.kind != kind || !self.is_visible(now_ms) {
            return false;
        }
        haversine_m(
            GeoPoint {
                lat: self.lat,
                lon: self.lon,
                altitude_m: None,
                timestamp_ms: 0,
            },
            point,
        ) <= DEDUPE_RADIUS_M
    }

    /// Counts a confirmation and raises confidence.
    pub fn confirm(&mut self) {
        self.confirmations += 1;
        self.confidence = (self.confidence + 0.1).min(1.0);
    }

    /// Counts a denial; three denials below the confidence floor hide the hazard.
    pub fn deny(&mut self) {
        self.denials += 1;
        self.confidence = (self.confidence - 0.4).max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(lat: f64, lon: f64) -> GeoPoint {
        GeoPoint {
            lat,
            lon,
            altitude_m: Some(760.0),
            timestamp_ms: 1_000,
        }
    }

    #[test]
    fn ttl_differs_per_kind() {
        assert!(HazardKind::Pothole.ttl_ms() > HazardKind::Accident.ttl_ms());
        assert_eq!(HazardKind::Accident.ttl_ms(), 3_600_000);
    }

    #[test]
    fn duplicate_requires_same_kind_and_radius() {
        let hazard = Hazard::new(HazardKind::Pothole, point(-23.5, -46.6), 100).unwrap();
        assert!(hazard.is_duplicate(HazardKind::Pothole, point(-23.5001, -46.6001), 200));
        assert!(!hazard.is_duplicate(HazardKind::Flooding, point(-23.5, -46.6), 200));
        assert!(!hazard.is_duplicate(HazardKind::Pothole, point(-23.6, -46.6), 200));
    }

    #[test]
    fn expired_hazards_are_hidden() {
        let hazard = Hazard::new(HazardKind::Accident, point(0.0, 0.0), 0).unwrap();
        assert!(hazard.is_visible(1_000));
        assert!(!hazard.is_visible(hazard.expires_at_ms));
    }

    #[test]
    fn votes_move_confidence() {
        let mut hazard = Hazard::new(HazardKind::Debris, point(0.0, 0.0), 0).unwrap();
        hazard.confirm();
        assert_eq!(hazard.confirmations, 1);
        assert!((hazard.confidence - 0.7).abs() < 1e-9);
        for _ in 0..3 {
            hazard.deny();
        }
        assert_eq!(hazard.denials, 3);
        assert!(hazard.confidence < 0.25);
    }
}
