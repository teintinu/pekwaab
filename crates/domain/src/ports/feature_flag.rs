use crate::entities::FeatureFlag;
use crate::DomainError;

/// Storage for feature flags (in-memory in v0.0.1, SQLite/Postgres later).
pub trait FeatureFlagRepository: Send + Sync {
    fn all(&self) -> Vec<FeatureFlag>;
    fn get(&self, key: &str) -> Option<FeatureFlag>;
    fn save(&self, flag: &FeatureFlag) -> Result<(), DomainError>;
}
