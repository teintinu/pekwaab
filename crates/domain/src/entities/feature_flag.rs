//! Feature flags and experiment assignments.

use serde::{Deserialize, Serialize};

use crate::DomainError;

/// A feature that can be rolled out gradually or restricted to selected users.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeatureFlag {
    pub key: String,
    #[serde(default)]
    pub description: String,
    pub enabled: bool,
    /// Percentage of users (0–100) that receive the feature when not allowlisted.
    pub rollout_percent: u8,
    /// User ids that always receive the feature while it is enabled.
    #[serde(default)]
    pub allowlist: Vec<String>,
}

impl FeatureFlag {
    pub fn validate(&self) -> Result<(), DomainError> {
        let valid_key = !self.key.is_empty()
            && self.key.len() <= 64
            && self
                .key
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
        if !valid_key {
            return Err(DomainError::Validation(
                "flag key must be 1..=64 chars of [a-z0-9_-]".into(),
            ));
        }
        if self.rollout_percent > 100 {
            return Err(DomainError::Validation(
                "rollout_percent must be 0..=100".into(),
            ));
        }
        Ok(())
    }
}

/// Why a user received (or did not receive) a feature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlagAssignment {
    Disabled,
    Allowlisted,
    Rollout,
    NotInRollout,
}

/// Evaluation of one flag for one user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlagState {
    pub key: String,
    pub enabled: bool,
    pub assignment: FlagAssignment,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flag() -> FeatureFlag {
        FeatureFlag {
            key: "route_planner".into(),
            description: String::new(),
            enabled: true,
            rollout_percent: 100,
            allowlist: vec![],
        }
    }

    #[test]
    fn validates_keys_and_percentages() {
        assert!(flag().validate().is_ok());
        let mut bad = flag();
        bad.key = "Route Planner".into();
        assert!(bad.validate().is_err());
        bad.key = "ok".into();
        bad.rollout_percent = 101;
        assert!(bad.validate().is_err());
    }
}
