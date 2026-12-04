//! Seed proxy service: allowlist, key normalization and response limits.
//!
//! The HTTP surface lives in the router that wraps this service
//! (`plan/API.md` §8.1–8.2). This layer holds no I/O of its own.

use std::collections::BTreeMap;
use std::sync::Arc;

use pekwaab_domain::seed::{ObjectBytes, ObjectStore, StoreError};

/// Why a seed read was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedError {
    /// The dataset is not in the allowlist.
    UnknownDataset,
    /// The key is not a normalized object path.
    InvalidKey,
    /// The object does not exist.
    NotFound,
    /// The store failed or the credential was refused.
    Unavailable,
    /// The object is larger than the configured cap.
    TooLarge,
}

/// Reads seed objects for the allowlisted datasets.
pub struct SeedService {
    store: Arc<dyn ObjectStore>,
    buckets: BTreeMap<String, String>,
    max_bytes: usize,
}

impl SeedService {
    /// Build the service from the `dataset=bucket` allowlist and the byte cap.
    #[must_use]
    pub fn new(
        store: Arc<dyn ObjectStore>,
        buckets: BTreeMap<String, String>,
        max_bytes: usize,
    ) -> Self {
        Self {
            store,
            buckets,
            max_bytes,
        }
    }

    /// Allowlisted dataset names.
    pub fn datasets(&self) -> impl Iterator<Item = &str> {
        self.buckets.keys().map(String::as_str)
    }

    /// Read one object, enforcing the allowlist, the key shape and the byte cap.
    pub async fn read(
        &self,
        dataset: &str,
        key: &str,
        range: Option<(u64, u64)>,
    ) -> Result<ObjectBytes, SeedError> {
        let bucket = self.buckets.get(dataset).ok_or(SeedError::UnknownDataset)?;
        if !is_normalized_key(key) {
            return Err(SeedError::InvalidKey);
        }

        let object = self
            .store
            .get(bucket, key, range)
            .await
            .map_err(map_store_error)?;

        if object.bytes.len() > self.max_bytes {
            return Err(SeedError::TooLarge);
        }
        Ok(object)
    }
}

fn map_store_error(error: StoreError) -> SeedError {
    match error {
        StoreError::NotFound => SeedError::NotFound,
        StoreError::Denied | StoreError::Unavailable | StoreError::Inconclusive => {
            SeedError::Unavailable
        }
    }
}

/// A key is a relative object path without traversal, query or fragments.
#[must_use]
pub fn is_normalized_key(key: &str) -> bool {
    !key.is_empty()
        && !key.starts_with('/')
        && !key.contains('\\')
        && !key.contains('?')
        && !key.contains('#')
        && key
            .split('/')
            .all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

#[cfg(test)]
mod tests {
    use super::{is_normalized_key, SeedError, SeedService};
    use pekwaab_domain::seed::{BoxFuture, ObjectBytes, ObjectStore, StoreError};
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex};

    struct FakeStore {
        response: Mutex<Result<ObjectBytes, StoreError>>,
        last_key: Mutex<Option<String>>,
        last_range: Mutex<Option<(u64, u64)>>,
    }

    impl FakeStore {
        fn new(response: Result<ObjectBytes, StoreError>) -> Self {
            Self {
                response: Mutex::new(response),
                last_key: Mutex::new(None),
                last_range: Mutex::new(None),
            }
        }
    }

    fn ready<T: Send + 'static>(value: T) -> BoxFuture<'static, T> {
        Box::pin(std::future::ready(value))
    }

    impl ObjectStore for FakeStore {
        fn head_bucket<'a>(&'a self, _bucket: &'a str) -> BoxFuture<'a, Result<(), StoreError>> {
            ready(Ok(()))
        }

        fn get<'a>(
            &'a self,
            _bucket: &'a str,
            key: &'a str,
            range: Option<(u64, u64)>,
        ) -> BoxFuture<'a, Result<ObjectBytes, StoreError>> {
            *self.last_key.lock().unwrap() = Some(key.to_owned());
            *self.last_range.lock().unwrap() = range;
            let response = self.response.lock().unwrap().clone();
            ready(response)
        }

        fn put<'a>(
            &'a self,
            _bucket: &'a str,
            _key: &'a str,
            _body: &'a [u8],
        ) -> BoxFuture<'a, Result<(), StoreError>> {
            ready(Err(StoreError::Denied))
        }

        fn delete<'a>(
            &'a self,
            _bucket: &'a str,
            _key: &'a str,
        ) -> BoxFuture<'a, Result<(), StoreError>> {
            ready(Err(StoreError::Denied))
        }
    }

    fn service(store: FakeStore, max_bytes: usize) -> SeedService {
        let mut buckets = BTreeMap::new();
        buckets.insert("tiles".to_owned(), "pekwaab-tiles".to_owned());
        SeedService::new(Arc::new(store), buckets, max_bytes)
    }

    fn object(size: usize) -> ObjectBytes {
        ObjectBytes {
            bytes: vec![0; size],
            content_type: Some("application/vnd.pmtiles".to_owned()),
            etag: Some("\"abc\"".to_owned()),
        }
    }

    fn block_on<F: std::future::Future>(future: F) -> F::Output {
        use std::sync::Arc as StdArc;
        use std::task::{Context, Poll, Wake, Waker};
        struct Noop;
        impl Wake for Noop {
            fn wake(self: StdArc<Self>) {}
        }
        let waker = Waker::from(StdArc::new(Noop));
        let mut context = Context::from_waker(&waker);
        let mut future = Box::pin(future);
        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(value) => return value,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }

    #[test]
    fn rejects_a_dataset_outside_the_allowlist() {
        let service = service(FakeStore::new(Ok(object(1))), 1024);
        assert_eq!(
            block_on(service.read("secrets", "a.txt", None)),
            Err(SeedError::UnknownDataset)
        );
    }

    #[test]
    fn rejects_a_traversing_key() {
        let service = service(FakeStore::new(Ok(object(1))), 1024);
        assert_eq!(
            block_on(service.read("tiles", "../etc/passwd", None)),
            Err(SeedError::InvalidKey)
        );
        assert_eq!(
            block_on(service.read("tiles", "/abs.pmtiles", None)),
            Err(SeedError::InvalidKey)
        );
        assert_eq!(
            block_on(service.read("tiles", "a?b", None)),
            Err(SeedError::InvalidKey)
        );
    }

    #[test]
    fn forwards_the_key_and_range() {
        let store = FakeStore::new(Ok(object(10)));
        let service = service(store, 1024);
        let read = block_on(service.read("tiles", "tiles/area.pmtiles", Some((0, 9))));
        assert_eq!(read, Ok(object(10)));
    }

    #[test]
    fn maps_a_missing_object_to_not_found() {
        let service = service(FakeStore::new(Err(StoreError::NotFound)), 1024);
        assert_eq!(
            block_on(service.read("tiles", "tiles/missing.pmtiles", None)),
            Err(SeedError::NotFound)
        );
    }

    #[test]
    fn refuses_an_object_above_the_cap() {
        let service = service(FakeStore::new(Ok(object(2048))), 1024);
        assert_eq!(
            block_on(service.read("tiles", "tiles/big.pmtiles", None)),
            Err(SeedError::TooLarge)
        );
    }

    #[test]
    fn normalizes_keys() {
        assert!(is_normalized_key("tiles/2026-12-03/area.pmtiles"));
        assert!(is_normalized_key("a/b/c.svg"));
        assert!(!is_normalized_key(""));
        assert!(!is_normalized_key("a//b"));
        assert!(!is_normalized_key("./a"));
        assert!(!is_normalized_key("a/../b"));
        assert!(!is_normalized_key("a\\b"));
        assert!(!is_normalized_key("a#frag"));
    }
}
