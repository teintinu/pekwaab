//! Domain layer: entities, value objects, use cases, ports and policies.
//!
//! This crate has no I/O and no framework dependency. Business rules live here
//! and nowhere else (`plan/SPECs.md` §3.2).

pub mod auth;
pub mod envelope;
pub mod node;
pub mod seed;

use std::error::Error;
use std::fmt;

/// Identifier of a behaviour rule, for example `M1-THEME-001` or `P2P-ICE-002`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RuleId(String);

/// Why a [`RuleId`] could not be parsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleIdError {
    /// The value does not have exactly three `-` separated segments.
    Malformed,
    /// An area or topic segment is not uppercase alphanumeric starting with a letter.
    InvalidSegment,
    /// The last segment is not exactly three ASCII digits.
    InvalidNumber,
}

impl fmt::Display for RuleIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hint = "expected <AREA>-<TOPIC>-<NNN>, for example M1-THEME-001";
        match self {
            Self::Malformed => write!(f, "malformed rule id: {hint}"),
            Self::InvalidSegment => write!(f, "invalid rule id segment: {hint}"),
            Self::InvalidNumber => write!(f, "invalid rule id number: {hint}"),
        }
    }
}

impl Error for RuleIdError {}

fn is_segment(segment: &str, max_len: usize) -> bool {
    let mut chars = segment.chars();
    match chars.next() {
        Some(first) if first.is_ascii_uppercase() => {
            segment.len() <= max_len && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        }
        _ => false,
    }
}

impl RuleId {
    /// Parse a rule id, rejecting anything that is not `<AREA>-<TOPIC>-<NNN>`.
    pub fn parse(raw: &str) -> Result<Self, RuleIdError> {
        let mut segments = raw.split('-');
        let (Some(area), Some(topic), Some(number), None) = (
            segments.next(),
            segments.next(),
            segments.next(),
            segments.next(),
        ) else {
            return Err(RuleIdError::Malformed);
        };

        if !is_segment(area, 6) || !is_segment(topic, 12) {
            return Err(RuleIdError::InvalidSegment);
        }
        if number.len() != 3 || !number.chars().all(|c| c.is_ascii_digit()) {
            return Err(RuleIdError::InvalidNumber);
        }
        Ok(Self(raw.to_owned()))
    }

    /// The rule id as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::{RuleId, RuleIdError};

    #[test]
    fn accepts_milestone_and_topic_rule_ids() {
        assert_eq!(
            RuleId::parse("M1-THEME-001").unwrap().as_str(),
            "M1-THEME-001"
        );
        assert_eq!(
            RuleId::parse("P2P-ICE-002").unwrap().as_str(),
            "P2P-ICE-002"
        );
        assert_eq!(
            RuleId::parse("SRV-TURN-001").unwrap().to_string(),
            "SRV-TURN-001"
        );
    }

    #[test]
    fn rejects_lowercase_segments() {
        assert_eq!(
            RuleId::parse("m1-THEME-001"),
            Err(RuleIdError::InvalidSegment)
        );
        assert_eq!(
            RuleId::parse("M1-theme-001"),
            Err(RuleIdError::InvalidSegment)
        );
    }

    #[test]
    fn rejects_wrong_number_of_segments() {
        assert_eq!(RuleId::parse("M1-THEME"), Err(RuleIdError::Malformed));
        assert_eq!(RuleId::parse("M1-THEME-001-x"), Err(RuleIdError::Malformed));
        assert_eq!(RuleId::parse("M1--001"), Err(RuleIdError::InvalidSegment));
    }

    #[test]
    fn rejects_bad_numeric_suffix() {
        assert_eq!(RuleId::parse("M1-THEME-1"), Err(RuleIdError::InvalidNumber));
        assert_eq!(
            RuleId::parse("M1-THEME-01A"),
            Err(RuleIdError::InvalidNumber)
        );
    }
}
