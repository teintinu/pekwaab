//! Traffic incidents, independent of the provider that supplied them.

use serde::{Deserialize, Serialize};

use crate::DomainError;

/// Kind of traffic disruption.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrafficKind {
    Jam,
    Accident,
    Construction,
    RoadClosure,
    Hazard,
    Weather,
}

impl TrafficKind {
    /// How long an incident of this kind stays useful without an update.
    pub fn ttl_ms(self) -> u64 {
        match self {
            TrafficKind::Jam => 15 * 60 * 1000,
            TrafficKind::Accident => 60 * 60 * 1000,
            TrafficKind::Construction => 7 * 24 * 60 * 60 * 1000,
            TrafficKind::RoadClosure => 7 * 24 * 60 * 60 * 1000,
            TrafficKind::Hazard => 6 * 60 * 60 * 1000,
            TrafficKind::Weather => 3 * 60 * 60 * 1000,
        }
    }
}

/// A provider-agnostic traffic incident.
///
/// `source` identifies the data provider (for attribution and licence separation); incidents from
/// different providers are never merged.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrafficIncident {
    pub id: String,
    pub kind: TrafficKind,
    pub lat: f64,
    pub lon: f64,
    /// 1 (light) to 3 (blocked).
    pub severity: u8,
    /// Expected delay in seconds, when the provider reports it.
    #[serde(default)]
    pub delay_s: Option<u32>,
    pub reported_at_ms: u64,
    pub expires_at_ms: u64,
    pub source: String,
}

impl TrafficIncident {
    /// Validates coordinates, severity and source.
    pub fn validate(&self) -> Result<(), DomainError> {
        if !(-90.0..=90.0).contains(&self.lat) || !(-180.0..=180.0).contains(&self.lon) {
            return Err(DomainError::Validation(
                "traffic incident coordinates out of range".into(),
            ));
        }
        if !(1..=3).contains(&self.severity) {
            return Err(DomainError::Validation("severity must be in [1, 3]".into()));
        }
        if self.source.trim().is_empty() {
            return Err(DomainError::Validation("source must not be empty".into()));
        }
        Ok(())
    }

    pub fn is_visible(&self, now_ms: u64) -> bool {
        self.expires_at_ms > now_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn incident(kind: TrafficKind) -> TrafficIncident {
        TrafficIncident {
            id: "i1".into(),
            kind,
            lat: -23.5,
            lon: -46.6,
            severity: 2,
            delay_s: Some(120),
            reported_at_ms: 1_000,
            expires_at_ms: 1_000 + kind.ttl_ms(),
            source: "static".into(),
        }
    }

    #[test]
    fn validates_severity_and_source() {
        let mut value = incident(TrafficKind::Jam);
        assert!(value.validate().is_ok());
        value.severity = 0;
        assert!(value.validate().is_err());
        value.severity = 2;
        value.source = "  ".into();
        assert!(value.validate().is_err());
    }

    #[test]
    fn expiry_uses_the_ttl() {
        let value = incident(TrafficKind::Jam);
        assert!(value.is_visible(1_000));
        assert!(!value.is_visible(1_000 + TrafficKind::Jam.ttl_ms()));
    }

    #[test]
    fn jam_is_shorter_lived_than_construction() {
        assert!(TrafficKind::Jam.ttl_ms() < TrafficKind::Construction.ttl_ms());
    }
}
