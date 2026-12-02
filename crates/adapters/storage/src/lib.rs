//! In-memory adapters used by the v0.0.1 service and by tests.
//!
//! They implement the domain ports and contain no business rules: swapping them for SQLite or
//! Postgres must not change behaviour.

use std::sync::RwLock;

use pekwaab_domain::entities::{GeoPoint, Hazard, HazardKind, VehicleProfile};
use pekwaab_domain::ports::{Clock, HazardRepository, VehicleRepository};
use pekwaab_domain::DomainError;

#[derive(Default)]
pub struct InMemoryVehicleRepository {
    profile: RwLock<Option<VehicleProfile>>,
}

impl InMemoryVehicleRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl VehicleRepository for InMemoryVehicleRepository {
    fn get(&self) -> Option<VehicleProfile> {
        self.profile.read().expect("vehicle lock").clone()
    }

    fn save(&self, profile: &VehicleProfile) -> Result<(), DomainError> {
        profile.validate()?;
        *self.profile.write().expect("vehicle lock") = Some(profile.clone());
        Ok(())
    }
}

#[derive(Default)]
pub struct InMemoryHazardRepository {
    hazards: RwLock<Vec<Hazard>>,
}

impl InMemoryHazardRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.hazards.read().expect("hazard lock").len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl HazardRepository for InMemoryHazardRepository {
    fn list_bbox(&self, min_lat: f64, min_lon: f64, max_lat: f64, max_lon: f64) -> Vec<Hazard> {
        self.hazards
            .read()
            .expect("hazard lock")
            .iter()
            .filter(|hazard| {
                (min_lat..=max_lat).contains(&hazard.lat)
                    && (min_lon..=max_lon).contains(&hazard.lon)
            })
            .cloned()
            .collect()
    }

    fn get(&self, id: uuid::Uuid) -> Option<Hazard> {
        self.hazards
            .read()
            .expect("hazard lock")
            .iter()
            .find(|h| h.id == id)
            .cloned()
    }

    fn save(&self, hazard: &Hazard) -> Result<(), DomainError> {
        let mut hazards = self.hazards.write().expect("hazard lock");
        match hazards.iter_mut().find(|existing| existing.id == hazard.id) {
            Some(existing) => *existing = hazard.clone(),
            None => hazards.push(hazard.clone()),
        }
        Ok(())
    }

    fn find_duplicate(&self, kind: HazardKind, point: GeoPoint, now_ms: u64) -> Option<Hazard> {
        self.hazards
            .read()
            .expect("hazard lock")
            .iter()
            .find(|hazard| hazard.is_duplicate(kind, point, now_ms))
            .cloned()
    }
}

/// Wall clock in Unix milliseconds.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or_default()
    }
}

/// Fixed clock for deterministic tests.
#[derive(Debug, Clone, Copy)]
pub struct FixedClock(pub u64);

impl Clock for FixedClock {
    fn now_ms(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pekwaab_domain::entities::HazardKind;

    #[test]
    fn hazard_repository_dedupes_and_updates() {
        let repo = InMemoryHazardRepository::new();
        let point = GeoPoint {
            lat: -23.5,
            lon: -46.6,
            altitude_m: Some(760.0),
            timestamp_ms: 1_000,
        };
        let hazard = Hazard::new(HazardKind::Pothole, point, 1_000).unwrap();
        repo.save(&hazard).unwrap();
        let duplicate = repo
            .find_duplicate(HazardKind::Pothole, point, 2_000)
            .expect("duplicate");
        assert_eq!(duplicate.id, hazard.id);
        assert!(repo
            .find_duplicate(HazardKind::Flooding, point, 2_000)
            .is_none());
        assert_eq!(repo.len(), 1);
    }

    #[test]
    fn vehicle_repository_validates_on_save() {
        let repo = InMemoryVehicleRepository::new();
        let profile = VehicleProfile {
            mass_kg: 0.0,
            ..Default::default()
        };
        assert!(repo.save(&profile).is_err());
        assert!(repo.get().is_none());
    }
}
