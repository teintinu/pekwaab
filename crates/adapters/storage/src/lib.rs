//! In-memory adapters used by the v0.0.1 service and by tests.
//!
//! They implement the domain ports and contain no business rules: swapping them for SQLite or
//! Postgres must not change behaviour.

use std::sync::RwLock;

use pekwaab_domain::entities::{
    FeatureFlag, GeoPoint, Hazard, HazardKind, KvEntry, KvMeta, KvUsage, PendingHazardReport,
    VehicleProfile,
};
use pekwaab_domain::ports::{
    Clock, FeatureFlagRepository, HazardRepository, KvStore, PendingHazardQueue, VehicleRepository,
};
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

    fn find_idempotent(&self, idempotency_key: &str) -> Option<Hazard> {
        self.hazards
            .read()
            .expect("hazard lock")
            .iter()
            .find(|hazard| hazard.idempotency_key.as_deref() == Some(idempotency_key))
            .cloned()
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

/// In-memory feature flags with the v0.0.1 defaults.
#[derive(Debug)]
pub struct InMemoryFeatureFlagRepository {
    flags: RwLock<Vec<FeatureFlag>>,
}

/// Flags every fresh installation starts with.
pub fn default_feature_flags() -> Vec<FeatureFlag> {
    let flag = |key: &str, description: &str, percent: u8| FeatureFlag {
        key: key.into(),
        description: description.into(),
        enabled: true,
        rollout_percent: percent,
        allowlist: Vec::new(),
    };
    vec![
        flag(
            "route_planner",
            "Route planning with energy and charging stops",
            100,
        ),
        flag(
            "offline_map_download",
            "Download map areas and route corridors",
            100,
        ),
        flag("beta_ui", "Experimental interface elements", 0),
    ]
}

impl Default for InMemoryFeatureFlagRepository {
    fn default() -> Self {
        Self {
            flags: RwLock::new(default_feature_flags()),
        }
    }
}

impl InMemoryFeatureFlagRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl FeatureFlagRepository for InMemoryFeatureFlagRepository {
    fn all(&self) -> Vec<FeatureFlag> {
        self.flags.read().expect("flags lock").clone()
    }

    fn get(&self, key: &str) -> Option<FeatureFlag> {
        self.all().into_iter().find(|flag| flag.key == key)
    }

    fn save(&self, flag: &FeatureFlag) -> Result<(), DomainError> {
        flag.validate()?;
        let mut flags = self.flags.write().expect("flags lock");
        match flags.iter_mut().find(|existing| existing.key == flag.key) {
            Some(existing) => *existing = flag.clone(),
            None => flags.push(flag.clone()),
        }
        Ok(())
    }
}

/// In-memory offline queue; the device adapters replace it with IndexedDB/Room/Core Data.
#[derive(Default)]
pub struct InMemoryPendingQueue {
    reports: RwLock<Vec<PendingHazardReport>>,
}

impl InMemoryPendingQueue {
    pub fn new() -> Self {
        Self::default()
    }
}

impl PendingHazardQueue for InMemoryPendingQueue {
    fn enqueue(&self, report: PendingHazardReport) -> Result<(), DomainError> {
        self.reports.write().expect("queue lock").push(report);
        Ok(())
    }

    fn pending(&self) -> Vec<PendingHazardReport> {
        self.reports.read().expect("queue lock").clone()
    }

    fn remove(&self, idempotency_key: &str) -> Result<(), DomainError> {
        self.reports
            .write()
            .expect("queue lock")
            .retain(|report| report.idempotency_key != idempotency_key);
        Ok(())
    }

    fn record_attempt(&self, idempotency_key: &str) -> Result<(), DomainError> {
        for report in self.reports.write().expect("queue lock").iter_mut() {
            if report.idempotency_key == idempotency_key {
                report.attempts += 1;
            }
        }
        Ok(())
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

/// In-memory key-value store for tests and local development.
#[derive(Default)]
pub struct InMemoryKvStore {
    entries: RwLock<std::collections::BTreeMap<(String, String, String), KvEntry>>,
}

impl InMemoryKvStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl KvStore for InMemoryKvStore {
    fn get(&self, owner: &str, namespace: &str, key: &str) -> Result<Option<KvEntry>, DomainError> {
        Ok(self
            .entries
            .read()
            .expect("kv lock")
            .get(&(owner.to_string(), namespace.to_string(), key.to_string()))
            .cloned())
    }

    fn put(&self, entry: &KvEntry) -> Result<(), DomainError> {
        self.entries.write().expect("kv lock").insert(
            (
                entry.owner.clone(),
                entry.namespace.clone(),
                entry.key.clone(),
            ),
            entry.clone(),
        );
        Ok(())
    }

    fn delete(&self, owner: &str, namespace: &str, key: &str) -> Result<bool, DomainError> {
        Ok(self
            .entries
            .write()
            .expect("kv lock")
            .remove(&(owner.to_string(), namespace.to_string(), key.to_string()))
            .is_some())
    }

    fn list(&self, owner: &str, namespace: &str) -> Result<Vec<KvMeta>, DomainError> {
        Ok(self
            .entries
            .read()
            .expect("kv lock")
            .iter()
            .filter(|((entry_owner, entry_namespace, _), _)| {
                entry_owner == owner && entry_namespace == namespace
            })
            .map(|(_, entry)| KvMeta {
                key: entry.key.clone(),
                size_bytes: entry.value.len(),
                updated_at_ms: entry.updated_at_ms,
            })
            .collect())
    }

    fn usage(&self, owner: &str) -> Result<KvUsage, DomainError> {
        let entries = self.entries.read().expect("kv lock");
        let owned: Vec<&KvEntry> = entries
            .iter()
            .filter(|((entry_owner, _, _), _)| entry_owner == owner)
            .map(|(_, entry)| entry)
            .collect();
        Ok(KvUsage {
            keys: owned.len(),
            total_bytes: owned.iter().map(|entry| entry.value.len()).sum(),
            max_keys: pekwaab_domain::entities::MAX_KEYS_PER_OWNER,
            max_total_bytes: pekwaab_domain::entities::MAX_TOTAL_BYTES,
            max_value_bytes: pekwaab_domain::entities::MAX_VALUE_BYTES,
        })
    }
}

#[cfg(test)]
mod kv_tests {
    use super::*;

    #[test]
    fn kv_roundtrip_and_usage() {
        let store = InMemoryKvStore::new();
        let entry = KvEntry {
            owner: "device-0001".into(),
            namespace: "settings".into(),
            key: "theme".into(),
            value: "dark".into(),
            updated_at_ms: 1,
        };
        store.put(&entry).unwrap();
        assert_eq!(
            store
                .get("device-0001", "settings", "theme")
                .unwrap()
                .unwrap()
                .value,
            "dark"
        );
        assert_eq!(store.list("device-0001", "settings").unwrap().len(), 1);
        assert_eq!(store.usage("device-0001").unwrap().total_bytes, 4);
        assert!(store.delete("device-0001", "settings", "theme").unwrap());
        assert!(store
            .get("device-0001", "settings", "theme")
            .unwrap()
            .is_none());
    }
}
