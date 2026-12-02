//! Toll plazas and the price table for a vehicle class.

use serde::{Deserialize, Serialize};

use crate::DomainError;

/// Vehicle category used by toll operators. It is captured when the vehicle is registered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TollClass {
    Motorcycle,
    Car,
    Truck,
    Bus,
}

impl TollClass {
    /// Whether this category is priced by axle count.
    pub fn uses_axles(self) -> bool {
        matches!(self, TollClass::Truck | TollClass::Bus)
    }
}

/// The toll profile saved with a vehicle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TollProfile {
    pub class: TollClass,
    #[serde(default)]
    pub axles: Option<u8>,
}

impl Default for TollProfile {
    fn default() -> Self {
        Self {
            class: TollClass::Car,
            axles: None,
        }
    }
}

impl TollProfile {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.class.uses_axles() {
            let axles = self.axles.ok_or_else(|| {
                DomainError::Validation("axles are required for truck/bus toll classes".into())
            })?;
            if !(2..=9).contains(&axles) {
                return Err(DomainError::Validation("axles must be 2..=9".into()));
            }
        }
        Ok(())
    }
}

/// One price row for a plaza.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TollPrice {
    pub class: TollClass,
    #[serde(default)]
    pub axles: Option<u8>,
    /// `None` means the price is not verified yet.
    #[serde(default)]
    pub amount_cents: Option<u64>,
    pub currency: String,
}

/// A toll plaza with its known price rows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TollPlaza {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub operator: Option<String>,
    pub lat: f64,
    pub lon: f64,
    pub country_code: String,
    pub currency: String,
    #[serde(default)]
    pub prices: Vec<TollPrice>,
}

impl TollPlaza {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.id.trim().is_empty() || self.name.trim().is_empty() {
            return Err(DomainError::Validation(
                "toll plaza id and name must not be empty".into(),
            ));
        }
        if !(-90.0..=90.0).contains(&self.lat) || !(-180.0..=180.0).contains(&self.lon) {
            return Err(DomainError::Validation(
                "toll plaza coordinates out of range".into(),
            ));
        }
        if self.currency.len() != 3 {
            return Err(DomainError::Validation(
                "currency must be a 3-letter code".into(),
            ));
        }
        Ok(())
    }

    /// Price for a vehicle category, falling back to the axle row when applicable.
    pub fn price_for(&self, class: TollClass, axles: Option<u8>) -> Option<&TollPrice> {
        self.prices
            .iter()
            .find(|price| price.class == class && price.axles == axles)
            .or_else(|| {
                self.prices
                    .iter()
                    .find(|price| price.class == class && price.axles.is_none())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_axle_categories() {
        assert!(TollProfile {
            class: TollClass::Car,
            axles: None
        }
        .validate()
        .is_ok());
        assert!(TollProfile {
            class: TollClass::Truck,
            axles: None
        }
        .validate()
        .is_err());
        assert!(TollProfile {
            class: TollClass::Truck,
            axles: Some(2)
        }
        .validate()
        .is_ok());
        assert!(TollProfile {
            class: TollClass::Truck,
            axles: Some(12)
        }
        .validate()
        .is_err());
    }

    #[test]
    fn selects_the_price_for_the_category() {
        let plaza = TollPlaza {
            id: "1".into(),
            name: "Praça A".into(),
            operator: None,
            lat: 0.0,
            lon: 0.0,
            country_code: "BR".into(),
            currency: "BRL".into(),
            prices: vec![
                TollPrice {
                    class: TollClass::Car,
                    axles: None,
                    amount_cents: Some(1000),
                    currency: "BRL".into(),
                },
                TollPrice {
                    class: TollClass::Truck,
                    axles: Some(3),
                    amount_cents: Some(3000),
                    currency: "BRL".into(),
                },
            ],
        };
        assert_eq!(
            plaza.price_for(TollClass::Car, None).unwrap().amount_cents,
            Some(1000)
        );
        assert_eq!(
            plaza
                .price_for(TollClass::Truck, Some(3))
                .unwrap()
                .amount_cents,
            Some(3000)
        );
        assert!(plaza.price_for(TollClass::Truck, Some(2)).is_none());
    }
}
