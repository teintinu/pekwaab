//! Traffic signals and their (optional) live status.

use serde::{Deserialize, Serialize};

use crate::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignalState {
    Red,
    Yellow,
    Green,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrafficSignal {
    pub id: String,
    pub name: Option<String>,
    pub lat: f64,
    pub lon: f64,
}

impl TrafficSignal {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.id.trim().is_empty() {
            return Err(DomainError::Validation(
                "traffic signal id must not be empty".into(),
            ));
        }
        if !(-90.0..=90.0).contains(&self.lat) || !(-180.0..=180.0).contains(&self.lon) {
            return Err(DomainError::Validation(
                "traffic signal coordinates out of range".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrafficSignalStatus {
    pub signal_id: String,
    pub state: SignalState,
    pub updated_at_ms: u64,
    pub source: String,
}

impl TrafficSignalStatus {
    pub fn unknown(signal_id: &str) -> Self {
        Self {
            signal_id: signal_id.into(),
            state: SignalState::Unknown,
            updated_at_ms: 0,
            source: "none".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_defaults_to_unknown() {
        let signal = TrafficSignal {
            id: "1".into(),
            name: None,
            lat: -23.5,
            lon: -46.6,
        };
        assert!(signal.validate().is_ok());
        assert_eq!(
            TrafficSignalStatus::unknown("1").state,
            SignalState::Unknown
        );
        assert!(TrafficSignal {
            id: "".into(),
            name: None,
            lat: 0.0,
            lon: 0.0
        }
        .validate()
        .is_err());
    }
}
