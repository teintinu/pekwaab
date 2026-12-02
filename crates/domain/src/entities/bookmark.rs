//! Places the driver saved for later.

use serde::{Deserialize, Serialize};

use crate::DomainError;

pub const MAX_NAME_CHARS: usize = 80;

/// One saved place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub created_at_ms: u64,
}

impl Bookmark {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.id.trim().is_empty() {
            return Err(DomainError::Validation(
                "bookmark id must not be empty".into(),
            ));
        }
        let name = self.name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME_CHARS {
            return Err(DomainError::Validation(format!(
                "bookmark name must be 1..={MAX_NAME_CHARS} characters"
            )));
        }
        if !(-90.0..=90.0).contains(&self.lat) || !(-180.0..=180.0).contains(&self.lon) {
            return Err(DomainError::Validation(
                "bookmark coordinates out of range".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bookmark() -> Bookmark {
        Bookmark {
            id: "b1".into(),
            name: "Casa".into(),
            lat: -23.55,
            lon: -46.63,
            created_at_ms: 1,
        }
    }

    #[test]
    fn accepts_a_valid_bookmark() {
        assert!(bookmark().validate().is_ok());
    }

    #[test]
    fn rejects_empty_names_and_bad_coordinates() {
        let mut value = bookmark();
        value.name = " ".into();
        assert!(value.validate().is_err());
        value = bookmark();
        value.lat = 91.0;
        assert!(value.validate().is_err());
        value = bookmark();
        value.id = "".into();
        assert!(value.validate().is_err());
    }

    #[test]
    fn limits_the_name_length() {
        let mut value = bookmark();
        value.name = "a".repeat(MAX_NAME_CHARS + 1);
        assert!(value.validate().is_err());
    }
}
