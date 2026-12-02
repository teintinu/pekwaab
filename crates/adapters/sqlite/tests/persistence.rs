//! Persistence tests for the SQLite adapters.
//!
//! Every test builds its own temporary directory with `std` only and removes it on drop, so the
//! suite needs no extra dev dependency and no database service.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use pekwaab_domain::entities::{
    FeatureFlag, GeoPoint, Hazard, HazardKind, VehicleKind, VehicleProfile,
};
use pekwaab_domain::ports::{FeatureFlagRepository, HazardRepository, VehicleRepository};
use pekwaab_sqlite::{
    open, SqliteFeatureFlagRepository, SqliteHazardRepository, SqliteVehicleRepository,
};

const NOW_MS: u64 = 1_700_000_000_000;

/// Self-cleaning temporary directory (create on construction, `remove_dir_all` on drop).
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "pekwaab-sqlite-{label}-{}-{nanos}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create temporary directory");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn db(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn point(lat: f64, lon: f64) -> GeoPoint {
    GeoPoint {
        lat,
        lon,
        altitude_m: Some(760.0),
        timestamp_ms: NOW_MS,
    }
}

fn flag(key: &str, enabled: bool, rollout_percent: u8) -> FeatureFlag {
    FeatureFlag {
        key: key.into(),
        description: format!("{key} flag"),
        enabled,
        rollout_percent,
        allowlist: Vec::new(),
    }
}

#[test]
fn vehicle_roundtrip_survives_reopen() {
    let dir = TempDir::new("vehicle-roundtrip");
    let path = dir.db("trips.sqlite");
    let profile = VehicleProfile {
        kind: VehicleKind::Combustion,
        fuel_l_per_100km: Some(7.4),
        tank_liters: Some(52.0),
        ..Default::default()
    };

    {
        let repository = SqliteVehicleRepository::open(&path).expect("open vehicle database");
        assert!(repository.get().is_none());
        repository.save(&profile).expect("save profile");
        assert_eq!(repository.get(), Some(profile.clone()));
    }

    let repository = SqliteVehicleRepository::open(&path).expect("reopen vehicle database");
    assert_eq!(repository.get(), Some(profile));
}

#[test]
fn vehicle_save_replaces_the_single_row() {
    let dir = TempDir::new("vehicle-replace");
    let path = dir.db("trips.sqlite");
    let first = VehicleProfile::default();
    let second = VehicleProfile {
        soc_percent: Some(42.0),
        ..Default::default()
    };

    {
        let repository = SqliteVehicleRepository::open(&path).expect("open vehicle database");
        repository.save(&first).expect("save first profile");
        repository.save(&second).expect("save second profile");
    }

    let repository = SqliteVehicleRepository::open(&path).expect("reopen vehicle database");
    let stored = repository.get().expect("stored profile");
    assert_eq!(stored, second);
    assert_eq!(stored.soc_percent, Some(42.0));
}

#[test]
fn vehicle_rejects_invalid_profile_without_persisting() {
    let dir = TempDir::new("vehicle-invalid");
    let path = dir.db("trips.sqlite");
    let repository = SqliteVehicleRepository::open(&path).expect("open vehicle database");

    let invalid = VehicleProfile {
        mass_kg: 0.0,
        ..Default::default()
    };
    assert!(repository.save(&invalid).is_err());
    assert!(repository.get().is_none());
}

#[test]
fn hazard_bbox_filters_and_preserves_insertion_order() {
    let dir = TempDir::new("hazard-bbox");
    let path = dir.db("hazards.sqlite");
    let repository = SqliteHazardRepository::open(&path).expect("open hazard database");

    let near_a = Hazard::new(HazardKind::Pothole, point(-23.50, -46.60), NOW_MS).expect("hazard a");
    let near_b =
        Hazard::new(HazardKind::Flooding, point(-23.60, -46.70), NOW_MS).expect("hazard b");
    let far = Hazard::new(HazardKind::Debris, point(10.0, 10.0), NOW_MS).expect("hazard c");
    for hazard in [&near_a, &near_b, &far] {
        repository.save(hazard).expect("save hazard");
    }

    let inside = repository.list_bbox(-24.0, -47.0, -23.0, -46.0);
    assert_eq!(inside, vec![near_a.clone(), near_b.clone()]);
    assert_eq!(repository.list_bbox(9.0, 9.0, 11.0, 11.0), vec![far]);
    assert!(repository.list_bbox(0.0, 0.0, 1.0, 1.0).is_empty());
}

#[test]
fn hazard_idempotency_lookup_survives_reopen() {
    let dir = TempDir::new("hazard-idempotency");
    let path = dir.db("hazards.sqlite");
    let hazard = Hazard::new_with_key(
        HazardKind::Accident,
        point(-23.5, -46.6),
        NOW_MS,
        Some("offline-1".into()),
    )
    .expect("hazard");

    {
        let repository = SqliteHazardRepository::open(&path).expect("open hazard database");
        repository.save(&hazard).expect("save hazard");
        assert_eq!(
            repository.find_idempotent("offline-1"),
            Some(hazard.clone())
        );
    }

    let repository = SqliteHazardRepository::open(&path).expect("reopen hazard database");
    assert_eq!(
        repository.find_idempotent("offline-1"),
        Some(hazard.clone())
    );
    assert_eq!(repository.get(hazard.id), Some(hazard));
    assert!(repository.find_idempotent("offline-2").is_none());
}

#[test]
fn hazard_save_replaces_the_row_with_the_new_payload() {
    let dir = TempDir::new("hazard-replace");
    let path = dir.db("hazards.sqlite");
    let mut hazard = Hazard::new(HazardKind::Pothole, point(-23.5, -46.6), NOW_MS).expect("hazard");

    {
        let repository = SqliteHazardRepository::open(&path).expect("open hazard database");
        repository.save(&hazard).expect("save hazard");
        hazard.confirm();
        hazard.confirm();
        repository.save(&hazard).expect("save confirmed hazard");
        assert_eq!(repository.get(hazard.id), Some(hazard.clone()));
    }

    let repository = SqliteHazardRepository::open(&path).expect("reopen hazard database");
    let stored = repository.get(hazard.id).expect("stored hazard");
    assert_eq!(stored.confirmations, 2);
    assert!((stored.confidence - 0.8).abs() < 1e-9);
    assert_eq!(repository.list_bbox(-24.0, -47.0, -23.0, -46.0).len(), 1);
}

#[test]
fn hazard_duplicate_lookup_uses_domain_radius_and_visibility() {
    let dir = TempDir::new("hazard-duplicate");
    let path = dir.db("hazards.sqlite");
    let hazard = Hazard::new(HazardKind::Pothole, point(-23.5, -46.6), NOW_MS).expect("hazard");
    let repository = SqliteHazardRepository::open(&path).expect("open hazard database");
    repository.save(&hazard).expect("save hazard");

    let near = point(-23.5001, -46.6001);
    assert_eq!(
        repository.find_duplicate(HazardKind::Pothole, near, NOW_MS + 1),
        Some(hazard.clone())
    );
    assert!(repository
        .find_duplicate(HazardKind::Flooding, near, NOW_MS + 1)
        .is_none());
    assert!(repository
        .find_duplicate(HazardKind::Pothole, point(-23.7, -46.8), NOW_MS + 1)
        .is_none());
    assert!(repository
        .find_duplicate(HazardKind::Pothole, near, hazard.expires_at_ms)
        .is_none());
}

#[test]
fn feature_flag_roundtrip_survives_reopen() {
    let dir = TempDir::new("flag-roundtrip");
    let path = dir.db("flags.sqlite");
    let beta = flag("beta_ui", true, 25);

    {
        let repository = SqliteFeatureFlagRepository::open(&path).expect("open flags database");
        assert!(repository.all().is_empty());
        repository.save(&beta).expect("save flag");
        assert_eq!(repository.get("beta_ui"), Some(beta.clone()));
    }

    let repository = SqliteFeatureFlagRepository::open(&path).expect("reopen flags database");
    assert_eq!(repository.get("beta_ui"), Some(beta.clone()));
    assert_eq!(repository.all(), vec![beta]);
    assert!(repository.get("missing").is_none());
}

#[test]
fn feature_flag_save_replaces_and_orders_by_key() {
    let dir = TempDir::new("flag-replace");
    let path = dir.db("flags.sqlite");
    let repository = SqliteFeatureFlagRepository::open(&path).expect("open flags database");

    let zeta = flag("zeta", true, 100);
    let alpha = flag("alpha", true, 0);
    repository.save(&zeta).expect("save zeta");
    repository.save(&alpha).expect("save alpha");

    let mut updated = zeta.clone();
    updated.rollout_percent = 5;
    updated.allowlist = vec!["tester-user".into()];
    repository.save(&updated).expect("update zeta");

    let all = repository.all();
    assert_eq!(
        all.iter()
            .map(|entry| entry.key.as_str())
            .collect::<Vec<_>>(),
        vec!["alpha", "zeta"]
    );
    assert_eq!(repository.get("zeta"), Some(updated));
    assert_eq!(all.len(), 2);
}

#[test]
fn feature_flag_rejects_invalid_key_without_persisting() {
    let dir = TempDir::new("flag-invalid");
    let path = dir.db("flags.sqlite");
    let repository = SqliteFeatureFlagRepository::open(&path).expect("open flags database");

    let invalid = flag("Not A Key", true, 100);
    assert!(repository.save(&invalid).is_err());
    assert!(repository.get("Not A Key").is_none());
    assert!(repository.all().is_empty());
}

#[test]
fn open_creates_missing_parents_and_enables_wal() {
    let dir = TempDir::new("open-parents");
    let path = dir.path().join("nested").join("data").join("trips.sqlite");

    let connection = open(&path).expect("open nested database");
    let journal_mode: String = connection
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .expect("read journal_mode");
    let busy_timeout: i64 = connection
        .query_row("PRAGMA busy_timeout", [], |row| row.get(0))
        .expect("read busy_timeout");

    assert_eq!(journal_mode.to_ascii_lowercase(), "wal");
    assert_eq!(busy_timeout, 5_000);
    assert!(path.is_file());
}

#[test]
fn open_rejects_a_path_that_is_a_directory() {
    let dir = TempDir::new("open-directory");
    let path = dir.db("hazards.sqlite");
    fs::create_dir(&path).expect("create directory at the database path");

    let error = SqliteHazardRepository::open(&path)
        .map(|_| ())
        .expect_err("a directory cannot be a database");
    assert!(matches!(error, pekwaab_sqlite::SqliteError::Sqlite(_)));
    assert!(path.is_dir());
}

#[test]
fn open_reports_a_parent_that_is_not_a_directory() {
    let dir = TempDir::new("open-parent-file");
    let parent = dir.db("not-a-directory");
    fs::write(&parent, b"file").expect("create blocking file");

    let error = open(parent.join("trips.sqlite"))
        .map(|_| ())
        .expect_err("a file cannot be used as the database directory");
    assert!(matches!(error, pekwaab_sqlite::SqliteError::Io(_)));
}
