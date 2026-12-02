//! KV persistence tests.

use pekwaab_domain::entities::KvEntry;
use pekwaab_domain::ports::KvStore;
use pekwaab_sqlite::SqliteKvStore;

fn temp_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("pekwaab-kv-{name}-{}.sqlite", std::process::id()));
    let _ = std::fs::remove_file(&path);
    path
}

fn entry(owner: &str, key: &str, value: &str) -> KvEntry {
    KvEntry {
        owner: owner.into(),
        namespace: "settings".into(),
        key: key.into(),
        value: value.into(),
        updated_at_ms: 1,
    }
}

#[test]
fn roundtrip_and_reopen() {
    let path = temp_path("roundtrip");
    {
        let store = SqliteKvStore::open(&path).unwrap();
        store.put(&entry("device-0001", "theme", "dark")).unwrap();
    }
    let store = SqliteKvStore::open(&path).unwrap();
    let stored = store
        .get("device-0001", "settings", "theme")
        .unwrap()
        .unwrap();
    assert_eq!(stored.value, "dark");
    assert_eq!(store.usage("device-0001").unwrap().total_bytes, 4);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn lists_deletes_and_separates_owners() {
    let path = temp_path("list");
    let store = SqliteKvStore::open(&path).unwrap();
    store.put(&entry("device-0001", "a", "1")).unwrap();
    store.put(&entry("device-0001", "b", "22")).unwrap();
    store.put(&entry("device-0002", "a", "333")).unwrap();
    assert_eq!(store.list("device-0001", "settings").unwrap().len(), 2);
    assert_eq!(store.usage("device-0001").unwrap().total_bytes, 3);
    assert!(store.delete("device-0001", "settings", "a").unwrap());
    assert!(!store.delete("device-0001", "settings", "missing").unwrap());
    assert!(store.get("device-0001", "settings", "a").unwrap().is_none());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn replace_updates_the_same_row() {
    let path = temp_path("replace");
    let store = SqliteKvStore::open(&path).unwrap();
    store.put(&entry("device-0001", "a", "12345")).unwrap();
    let mut updated = entry("device-0001", "a", "1");
    updated.updated_at_ms = 2;
    store.put(&updated).unwrap();
    assert_eq!(store.usage("device-0001").unwrap().keys, 1);
    assert_eq!(
        store
            .get("device-0001", "settings", "a")
            .unwrap()
            .unwrap()
            .updated_at_ms,
        2
    );
    let _ = std::fs::remove_file(&path);
}
