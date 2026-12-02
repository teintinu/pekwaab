//! Reference vehicle models used to pre-fill the profile during registration.

use serde::{Deserialize, Serialize};

use crate::entities::VehicleKind;
use crate::DomainError;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VehicleModel {
    pub id: String,
    pub make: String,
    pub model: String,
    #[serde(default)]
    pub year: Option<u16>,
    pub kind: VehicleKind,
    #[serde(default)]
    pub battery_kwh_usable: Option<f64>,
    #[serde(default)]
    pub reference_consumption_wh_per_km: Option<f64>,
    #[serde(default)]
    pub fuel_l_per_100km: Option<f64>,
    #[serde(default)]
    pub tank_liters: Option<f64>,
    pub mass_kg: f64,
    pub drag_area: f64,
    #[serde(default)]
    pub source: Option<String>,
}

impl VehicleModel {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.id.trim().is_empty() || self.make.trim().is_empty() || self.model.trim().is_empty()
        {
            return Err(DomainError::Validation(
                "vehicle model id/make/model must not be empty".into(),
            ));
        }
        if !(0.0..=10_000.0).contains(&self.mass_kg) || self.mass_kg <= 0.0 {
            return Err(DomainError::Validation(
                "vehicle model mass out of range".into(),
            ));
        }
        if self.drag_area <= 0.0 || self.drag_area > 10.0 {
            return Err(DomainError::Validation(
                "vehicle model drag area out of range".into(),
            ));
        }
        Ok(())
    }

    pub fn label(&self) -> String {
        match self.year {
            Some(year) => format!("{} {} ({year})", self.make, self.model),
            None => format!("{} {}", self.make, self.model),
        }
    }
}

/// Case-insensitive prefix/substring search over make, model and label.
pub fn search_vehicle_models(
    models: &[VehicleModel],
    query: &str,
    limit: usize,
) -> Vec<VehicleModel> {
    let needle = query.trim().to_lowercase();
    let mut matches: Vec<VehicleModel> = models
        .iter()
        .filter(|model| {
            needle.is_empty()
                || model.make.to_lowercase().contains(&needle)
                || model.model.to_lowercase().contains(&needle)
                || model.label().to_lowercase().contains(&needle)
        })
        .cloned()
        .collect();
    matches.sort_by(|a, b| a.label().cmp(&b.label()));
    matches.truncate(limit.clamp(1, 50));
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(make: &str, name: &str, kind: VehicleKind) -> VehicleModel {
        VehicleModel {
            id: format!("{make}-{name}").to_lowercase(),
            make: make.into(),
            model: name.into(),
            year: Some(2024),
            kind,
            battery_kwh_usable: None,
            reference_consumption_wh_per_km: None,
            fuel_l_per_100km: None,
            tank_liters: None,
            mass_kg: 1500.0,
            drag_area: 0.65,
            source: Some("reference".into()),
        }
    }

    #[test]
    fn searches_by_make_and_model() {
        let models = vec![
            model("BYD", "Dolphin", VehicleKind::Electric),
            model("Volkswagen", "Polo", VehicleKind::Combustion),
        ];
        assert_eq!(search_vehicle_models(&models, "dolphin", 10).len(), 1);
        assert_eq!(search_vehicle_models(&models, "volks", 10).len(), 1);
        assert_eq!(search_vehicle_models(&models, " ", 10).len(), 2);
        assert!(search_vehicle_models(&models, "dolphin", 10)[0]
            .validate()
            .is_ok());
    }
}
