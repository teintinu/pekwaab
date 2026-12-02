//! Places returned by a search provider.

use serde::{Deserialize, Serialize};

use crate::DomainError;

/// Coarse category of a place, enough for map icons without importing a provider taxonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaceKind {
    Fuel,
    Charging,
    Food,
    Parking,
    Lodging,
    Shop,
    Attraction,
    Other,
}

/// A search result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub id: String,
    pub name: String,
    pub kind: PlaceKind,
    pub lat: f64,
    pub lon: f64,
    #[serde(default)]
    pub address: Option<String>,
}

impl Place {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.name.trim().is_empty() {
            return Err(DomainError::Validation(
                "place name must not be empty".into(),
            ));
        }
        if !(-90.0..=90.0).contains(&self.lat) || !(-180.0..=180.0).contains(&self.lon) {
            return Err(DomainError::Validation(
                "place coordinates out of range".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_name_and_coordinates() {
        let mut place = Place {
            id: "1".into(),
            name: "Posto".into(),
            kind: PlaceKind::Fuel,
            lat: -23.5,
            lon: -46.6,
            address: None,
        };
        assert!(place.validate().is_ok());
        place.name = "  ".into();
        assert!(place.validate().is_err());
        place.name = "Posto".into();
        place.lat = 100.0;
        assert!(place.validate().is_err());
    }
}
