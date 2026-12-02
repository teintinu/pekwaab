//! Personal key-value operations with quota enforcement.

use crate::entities::{
    validate_name, validate_owner, KvEntry, KvMeta, KvUsage, MAX_KEYS_PER_OWNER, MAX_TOTAL_BYTES,
    MAX_VALUE_BYTES,
};
use crate::ports::{Clock, KvStore};
use crate::DomainError;

pub struct SetValue<'a> {
    pub store: &'a dyn KvStore,
    pub clock: &'a dyn Clock,
}

impl SetValue<'_> {
    /// Creates or replaces a value after checking the owner's quota.
    pub fn execute(
        &self,
        owner: &str,
        namespace: &str,
        key: &str,
        value: &str,
    ) -> Result<KvEntry, DomainError> {
        validate_owner(owner)?;
        validate_name("namespace", namespace)?;
        validate_name("key", key)?;
        if value.len() > MAX_VALUE_BYTES {
            return Err(DomainError::Validation(format!(
                "value exceeds {MAX_VALUE_BYTES} bytes"
            )));
        }
        let usage = self.store.usage(owner)?;
        let existing = self.store.get(owner, namespace, key)?;
        let new_key = existing.is_none();
        let delta = value.len() as isize
            - existing
                .as_ref()
                .map(|entry| entry.value.len() as isize)
                .unwrap_or(0);
        if new_key && usage.keys >= MAX_KEYS_PER_OWNER {
            return Err(DomainError::Conflict(format!(
                "quota exceeded: at most {MAX_KEYS_PER_OWNER} keys per owner"
            )));
        }
        if usage.total_bytes as isize + delta > MAX_TOTAL_BYTES as isize {
            return Err(DomainError::Conflict(format!(
                "quota exceeded: at most {MAX_TOTAL_BYTES} bytes per owner"
            )));
        }
        let entry = KvEntry {
            owner: owner.to_string(),
            namespace: namespace.to_string(),
            key: key.to_string(),
            value: value.to_string(),
            updated_at_ms: self.clock.now_ms(),
        };
        self.store.put(&entry)?;
        Ok(entry)
    }
}

pub struct GetValue<'a> {
    pub store: &'a dyn KvStore,
}

impl GetValue<'_> {
    pub fn execute(
        &self,
        owner: &str,
        namespace: &str,
        key: &str,
    ) -> Result<Option<KvEntry>, DomainError> {
        validate_owner(owner)?;
        validate_name("namespace", namespace)?;
        validate_name("key", key)?;
        self.store.get(owner, namespace, key)
    }
}

pub struct DeleteValue<'a> {
    pub store: &'a dyn KvStore,
}

impl DeleteValue<'_> {
    pub fn execute(&self, owner: &str, namespace: &str, key: &str) -> Result<bool, DomainError> {
        validate_owner(owner)?;
        validate_name("namespace", namespace)?;
        validate_name("key", key)?;
        self.store.delete(owner, namespace, key)
    }
}

pub struct ListValues<'a> {
    pub store: &'a dyn KvStore,
}

impl ListValues<'_> {
    pub fn execute(&self, owner: &str, namespace: &str) -> Result<Vec<KvMeta>, DomainError> {
        validate_owner(owner)?;
        validate_name("namespace", namespace)?;
        self.store.list(owner, namespace)
    }
}

impl ListValues<'_> {
    pub fn usage(&self, owner: &str) -> Result<KvUsage, DomainError> {
        validate_owner(owner)?;
        self.store.usage(owner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    struct Memory(Mutex<BTreeMap<(String, String, String), KvEntry>>);

    impl Memory {
        fn new() -> Self {
            Self(Mutex::new(BTreeMap::new()))
        }
    }

    impl KvStore for Memory {
        fn get(
            &self,
            owner: &str,
            namespace: &str,
            key: &str,
        ) -> Result<Option<KvEntry>, DomainError> {
            Ok(self
                .0
                .lock()
                .unwrap()
                .get(&(owner.to_string(), namespace.to_string(), key.to_string()))
                .cloned())
        }

        fn put(&self, entry: &KvEntry) -> Result<(), DomainError> {
            self.0.lock().unwrap().insert(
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
                .0
                .lock()
                .unwrap()
                .remove(&(owner.to_string(), namespace.to_string(), key.to_string()))
                .is_some())
        }

        fn list(&self, owner: &str, namespace: &str) -> Result<Vec<KvMeta>, DomainError> {
            let entries = self.0.lock().unwrap();
            Ok(entries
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
            let entries = self.0.lock().unwrap();
            let owned: Vec<&KvEntry> = entries
                .iter()
                .filter(|((entry_owner, _, _), _)| entry_owner == owner)
                .map(|(_, entry)| entry)
                .collect();
            Ok(KvUsage {
                keys: owned.len(),
                total_bytes: owned.iter().map(|entry| entry.value.len()).sum(),
                max_keys: MAX_KEYS_PER_OWNER,
                max_total_bytes: MAX_TOTAL_BYTES,
                max_value_bytes: MAX_VALUE_BYTES,
            })
        }
    }

    struct FixedClock(u64);
    impl Clock for FixedClock {
        fn now_ms(&self) -> u64 {
            self.0
        }
    }

    fn set<'a>(
        store: &'a Memory,
        clock: &'a FixedClock,
        key: &str,
        value: &str,
    ) -> Result<KvEntry, DomainError> {
        SetValue { store, clock }.execute("device-0001", "settings", key, value)
    }

    #[test]
    fn reads_writes_and_deletes() {
        let store = Memory::new();
        let clock = FixedClock(10);
        let entry = set(&store, &clock, "theme", "dark").unwrap();
        assert_eq!(entry.updated_at_ms, 10);
        let read = GetValue { store: &store }
            .execute("device-0001", "settings", "theme")
            .unwrap()
            .unwrap();
        assert_eq!(read.value, "dark");
        assert_eq!(
            ListValues { store: &store }
                .execute("device-0001", "settings")
                .unwrap()
                .len(),
            1
        );
        assert!(DeleteValue { store: &store }
            .execute("device-0001", "settings", "theme")
            .unwrap());
        assert!(GetValue { store: &store }
            .execute("device-0001", "settings", "theme")
            .unwrap()
            .is_none());
    }

    #[test]
    fn replaces_without_double_counting() {
        let store = Memory::new();
        let clock = FixedClock(1);
        set(&store, &clock, "a", "12345").unwrap();
        set(&store, &clock, "a", "123").unwrap();
        let usage = ListValues { store: &store }.usage("device-0001").unwrap();
        assert_eq!(usage.keys, 1);
        assert_eq!(usage.total_bytes, 3);
    }

    #[test]
    fn enforces_the_per_value_limit() {
        let store = Memory::new();
        let clock = FixedClock(1);
        let huge = "x".repeat(MAX_VALUE_BYTES + 1);
        assert!(set(&store, &clock, "big", &huge).is_err());
    }

    #[test]
    fn enforces_the_total_quota() {
        let store = Memory::new();
        let clock = FixedClock(1);
        let chunk = "x".repeat(MAX_VALUE_BYTES);
        for index in 0..(MAX_TOTAL_BYTES / MAX_VALUE_BYTES) {
            set(&store, &clock, &format!("k{index}"), &chunk).unwrap();
        }
        // The next write would exceed 1 MiB in total.
        let result = set(&store, &clock, "overflow", "x");
        assert!(result.is_err());
    }

    #[test]
    fn enforces_the_key_count_quota() {
        let store = Memory::new();
        let clock = FixedClock(1);
        for index in 0..MAX_KEYS_PER_OWNER {
            set(&store, &clock, &format!("k{index}"), "x").unwrap();
        }
        assert!(set(&store, &clock, "extra", "x").is_err());
        // Replacing an existing key is still allowed at the limit.
        assert!(set(&store, &clock, "k0", "xy").is_ok());
    }

    #[test]
    fn rejects_bad_owners_and_names() {
        let store = Memory::new();
        let clock = FixedClock(1);
        assert!(SetValue {
            store: &store,
            clock: &clock
        }
        .execute("short", "settings", "key", "v")
        .is_err());
        assert!(SetValue {
            store: &store,
            clock: &clock
        }
        .execute("device-0001", "Bad Namespace", "key", "v")
        .is_err());
    }
}
