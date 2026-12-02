//! Personal key-value data with quotas.

use serde::{Deserialize, Serialize};

use crate::DomainError;

/// Largest single value accepted (64 KiB of UTF-8 text).
pub const MAX_VALUE_BYTES: usize = 64 * 1024;
/// Largest number of keys one owner may store.
pub const MAX_KEYS_PER_OWNER: usize = 1_000;
/// Largest total stored bytes per owner (1 MiB).
pub const MAX_TOTAL_BYTES: usize = 1024 * 1024;

/// One stored value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KvEntry {
    pub owner: String,
    pub namespace: String,
    pub key: String,
    pub value: String,
    pub updated_at_ms: u64,
}

impl KvEntry {
    pub fn validate(&self) -> Result<(), DomainError> {
        validate_owner(&self.owner)?;
        validate_name("namespace", &self.namespace)?;
        validate_name("key", &self.key)?;
        if self.value.len() > MAX_VALUE_BYTES {
            return Err(DomainError::Validation(format!(
                "value exceeds {MAX_VALUE_BYTES} bytes"
            )));
        }
        Ok(())
    }
}

/// Key metadata without the value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KvMeta {
    pub key: String,
    pub size_bytes: usize,
    pub updated_at_ms: u64,
}

/// Current quota usage for one owner.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct KvUsage {
    pub keys: usize,
    pub total_bytes: usize,
    pub max_keys: usize,
    pub max_total_bytes: usize,
    pub max_value_bytes: usize,
}

pub fn validate_owner(owner: &str) -> Result<(), DomainError> {
    let length = owner.trim().chars().count();
    if !(8..=128).contains(&length) {
        return Err(DomainError::Validation(
            "owner id must be 8..=128 characters".into(),
        ));
    }
    Ok(())
}

pub fn validate_name(field: &str, value: &str) -> Result<(), DomainError> {
    let valid = !value.is_empty()
        && value.len() <= 64
        && value.chars().all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-' || c == '.'
        });
    if !valid {
        return Err(DomainError::Validation(format!(
            "{field} must be 1..=64 chars of [a-z0-9_.-]"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry() -> KvEntry {
        KvEntry {
            owner: "device-0001".into(),
            namespace: "settings".into(),
            key: "theme".into(),
            value: "dark".into(),
            updated_at_ms: 1,
        }
    }

    #[test]
    fn validates_owner_namespace_key_and_size() {
        assert!(entry().validate().is_ok());
        let mut bad = entry();
        bad.owner = "short".into();
        assert!(bad.validate().is_err());
        bad = entry();
        bad.key = "Bad Key".into();
        assert!(bad.validate().is_err());
        bad = entry();
        bad.value = "x".repeat(MAX_VALUE_BYTES + 1);
        assert!(bad.validate().is_err());
    }
}
