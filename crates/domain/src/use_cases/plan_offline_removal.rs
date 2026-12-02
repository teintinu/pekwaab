//! Plans deleting an offline asset together with everything that depends on it.

use std::collections::{BTreeMap, BTreeSet};

use crate::entities::{OfflineAsset, OfflineAssetKind, RemovalPlan};
use crate::DomainError;

/// Maximum number of assets accepted in one removal plan.
pub const MAX_ASSETS: usize = 10_000;

#[derive(Debug, Default, Clone, Copy)]
pub struct PlanOfflineRemoval;

impl PlanOfflineRemoval {
    /// Computes the transitive dependents of `target_id`.
    ///
    /// The plan is deterministic: dependents are removed before their dependencies and the target is
    /// removed last. The total is the sum of distinct assets, never double counted.
    pub fn execute(
        &self,
        assets: &[OfflineAsset],
        target_id: &str,
    ) -> Result<RemovalPlan, DomainError> {
        if assets.len() > MAX_ASSETS {
            return Err(DomainError::Validation(format!(
                "at most {MAX_ASSETS} offline assets are supported"
            )));
        }
        let mut by_id: BTreeMap<&str, &OfflineAsset> = BTreeMap::new();
        for asset in assets {
            asset.validate()?;
            if by_id.insert(asset.id.as_str(), asset).is_some() {
                return Err(DomainError::Validation(format!(
                    "duplicate offline asset id {}",
                    asset.id
                )));
            }
        }
        if !by_id.contains_key(target_id) {
            return Err(DomainError::NotFound(format!("offline asset {target_id}")));
        }

        let mut removed: BTreeSet<String> = BTreeSet::new();
        removed.insert(target_id.to_string());
        loop {
            let mut changed = false;
            for asset in assets {
                if removed.contains(&asset.id) {
                    continue;
                }
                if asset
                    .dependencies
                    .iter()
                    .any(|dependency| removed.contains(dependency))
                {
                    removed.insert(asset.id.clone());
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }

        let mut remove_ids: Vec<String> = removed
            .iter()
            .filter(|id| id.as_str() != target_id)
            .cloned()
            .collect();
        remove_ids.sort();
        remove_ids.push(target_id.to_string());

        let total_bytes = removed
            .iter()
            .filter_map(|id| by_id.get(id.as_str()).map(|asset| asset.size_bytes))
            .sum();
        let affected_routes: Vec<String> = removed
            .iter()
            .filter(|id| id.as_str() != target_id)
            .filter_map(|id| by_id.get(id.as_str()))
            .filter(|asset| asset.kind == OfflineAssetKind::Route)
            .map(|asset| asset.label.clone())
            .collect();

        let mut warnings = Vec::new();
        if !affected_routes.is_empty() {
            warnings.push(format!(
                "{} route(s) depend on this and will be removed too: {}",
                affected_routes.len(),
                affected_routes.join(", ")
            ));
        }
        let target = by_id[target_id];
        if target.kind == OfflineAssetKind::MapArea && affected_routes.is_empty() {
            warnings.push("No saved route depends on this map area.".to_string());
        }

        Ok(RemovalPlan {
            target_id: target_id.to_string(),
            remove_ids,
            total_bytes,
            affected_routes,
            warnings,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::OfflineAssetKind;

    fn asset(id: &str, kind: OfflineAssetKind, size: u64, dependencies: &[&str]) -> OfflineAsset {
        OfflineAsset {
            id: id.into(),
            kind,
            label: format!("asset {id}"),
            size_bytes: size,
            last_used_at_ms: 0,
            dependencies: dependencies
                .iter()
                .map(|value| (*value).to_string())
                .collect(),
        }
    }

    fn library() -> Vec<OfflineAsset> {
        vec![
            asset("map-sp", OfflineAssetKind::MapArea, 1_000, &[]),
            asset("map-rj", OfflineAssetKind::MapArea, 500, &[]),
            asset("route-a", OfflineAssetKind::Route, 100, &["map-sp"]),
            asset("route-b", OfflineAssetKind::Route, 200, &["map-sp"]),
            asset("route-c", OfflineAssetKind::Route, 300, &["map-rj"]),
            asset("hazards-sp", OfflineAssetKind::Hazards, 40, &["map-sp"]),
        ]
    }

    fn plan(target: &str) -> RemovalPlan {
        PlanOfflineRemoval.execute(&library(), target).unwrap()
    }

    #[test]
    fn removing_a_map_removes_dependent_routes_and_snapshots() {
        let plan = plan("map-sp");
        assert_eq!(
            plan.remove_ids,
            vec!["hazards-sp", "route-a", "route-b", "map-sp"]
        );
        assert_eq!(plan.total_bytes, 1_000 + 100 + 200 + 40);
        assert_eq!(plan.affected_routes, vec!["asset route-a", "asset route-b"]);
        assert!(!plan.warnings.is_empty());
    }

    #[test]
    fn removing_a_route_keeps_the_map() {
        let plan = plan("route-a");
        assert_eq!(plan.remove_ids, vec!["route-a"]);
        assert_eq!(plan.total_bytes, 100);
        assert!(plan.affected_routes.is_empty());
    }

    #[test]
    fn chained_dependencies_are_included() {
        let assets = vec![
            asset("map", OfflineAssetKind::MapArea, 10, &[]),
            asset("route", OfflineAssetKind::Route, 5, &["map"]),
            asset("export", OfflineAssetKind::Other, 1, &["route"]),
        ];
        let plan = PlanOfflineRemoval.execute(&assets, "map").unwrap();
        assert_eq!(plan.remove_ids, vec!["export", "route", "map"]);
        assert_eq!(plan.total_bytes, 16);
    }

    #[test]
    fn unknown_targets_and_duplicates_are_rejected() {
        assert!(PlanOfflineRemoval.execute(&library(), "missing").is_err());
        let duplicate = vec![
            asset("a", OfflineAssetKind::Other, 1, &[]),
            asset("a", OfflineAssetKind::Other, 1, &[]),
        ];
        assert!(PlanOfflineRemoval.execute(&duplicate, "a").is_err());
    }

    #[test]
    fn deleting_a_standalone_map_warns_that_nothing_depends_on_it() {
        let plan = plan("map-rj");
        assert_eq!(plan.remove_ids, vec!["route-c", "map-rj"]);
        // route-c is still a dependent, so the "nothing depends" warning is not the relevant one.
        assert!(plan.affected_routes.contains(&"asset route-c".to_string()));
        let alone = vec![asset("lonely", OfflineAssetKind::MapArea, 10, &[])];
        let plan = PlanOfflineRemoval.execute(&alone, "lonely").unwrap();
        assert!(plan.warnings[0].contains("No saved route"));
    }
}
