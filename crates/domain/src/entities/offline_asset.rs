//! What was downloaded for offline use, and what depends on what.

use serde::{Deserialize, Serialize};

use crate::DomainError;

/// Kind of offline asset shown in the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OfflineAssetKind {
    MapArea,
    Route,
    Hazards,
    Traffic,
    Other,
}

/// One downloaded item.
///
/// `dependencies` lists assets this one needs (a route may depend on a map area). Deleting an asset
/// must also delete everything that transitively depends on it, otherwise the app would keep a route
/// whose map is gone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OfflineAsset {
    pub id: String,
    pub kind: OfflineAssetKind,
    pub label: String,
    pub size_bytes: u64,
    pub last_used_at_ms: u64,
    #[serde(default)]
    pub dependencies: Vec<String>,
}

impl OfflineAsset {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.id.trim().is_empty() {
            return Err(DomainError::Validation(
                "offline asset id must not be empty".into(),
            ));
        }
        if self.label.trim().is_empty() {
            return Err(DomainError::Validation(
                "offline asset label must not be empty".into(),
            ));
        }
        if self
            .dependencies
            .iter()
            .any(|dependency| dependency == &self.id)
        {
            return Err(DomainError::Validation(
                "an offline asset cannot depend on itself".into(),
            ));
        }
        Ok(())
    }
}

/// Result of planning a deletion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemovalPlan {
    pub target_id: String,
    /// Assets to delete, dependents first and the target last.
    pub remove_ids: Vec<String>,
    pub total_bytes: u64,
    /// Labels of the routes that will disappear because they depend on the target.
    pub affected_routes: Vec<String>,
    /// Human-readable warnings for the confirmation dialog.
    pub warnings: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(id: &str) -> OfflineAsset {
        OfflineAsset {
            id: id.into(),
            kind: OfflineAssetKind::MapArea,
            label: "São Paulo".into(),
            size_bytes: 10,
            last_used_at_ms: 1,
            dependencies: vec![],
        }
    }

    #[test]
    fn validates_ids_labels_and_self_dependency() {
        assert!(asset("a").validate().is_ok());
        let mut value = asset("a");
        value.id = " ".into();
        assert!(value.validate().is_err());
        value = asset("a");
        value.label = "".into();
        assert!(value.validate().is_err());
        value = asset("a");
        value.dependencies = vec!["a".into()];
        assert!(value.validate().is_err());
    }
}
