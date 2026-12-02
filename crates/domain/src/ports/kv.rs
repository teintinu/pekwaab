use crate::entities::{KvEntry, KvMeta, KvUsage};
use crate::DomainError;

/// Durable storage for personal key-value data (SQLite, Redis, Deno KV, …).
pub trait KvStore: Send + Sync {
    fn get(&self, owner: &str, namespace: &str, key: &str) -> Result<Option<KvEntry>, DomainError>;
    fn put(&self, entry: &KvEntry) -> Result<(), DomainError>;
    fn delete(&self, owner: &str, namespace: &str, key: &str) -> Result<bool, DomainError>;
    fn list(&self, owner: &str, namespace: &str) -> Result<Vec<KvMeta>, DomainError>;
    fn usage(&self, owner: &str) -> Result<KvUsage, DomainError>;
}
