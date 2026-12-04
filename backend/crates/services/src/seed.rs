//! Seed proxy service: allowlist, key normalization and response limits.
//!
//! The HTTP surface lives in the router that wraps this service
//! (`plan/API.md` §8.1–8.2). This layer holds no I/O of its own.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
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

/// Shared state of the seed routes.
#[derive(Clone)]
pub struct SeedState {
    service: Arc<SeedService>,
    cache_seconds: u32,
}

impl SeedState {
    /// Bundle the service and the public cache window.
    #[must_use]
    pub fn new(service: Arc<SeedService>, cache_seconds: u32) -> Self {
        Self {
            service,
            cache_seconds,
        }
    }
}

/// Build the seed proxy routes: `GET`/`HEAD /v1/seed/{dataset}/{key}`.
pub fn router(state: SeedState) -> axum::Router {
    axum::Router::new()
        .route("/v1/seed/{dataset}/{*key}", axum::routing::get(read_seed))
        .with_state(state)
}

fn parse_range(value: Option<&str>) -> Result<Option<(u64, u64)>, ()> {
    let Some(value) = value else {
        return Ok(None);
    };
    let Some(rest) = value.strip_prefix("bytes=") else {
        return Err(());
    };
    if rest.contains(',') {
        return Err(());
    }
    let (start, end) = rest.split_once('-').ok_or(())?;
    let start: u64 = start.trim().parse().map_err(|_| ())?;
    let end = if end.trim().is_empty() {
        u64::MAX
    } else {
        end.trim().parse::<u64>().map_err(|_| ())?
    };
    if end != u64::MAX && end < start {
        return Err(());
    }
    Ok(Some((start, end)))
}

async fn read_seed(
    State(state): State<SeedState>,
    Path((dataset, key)): Path<(String, String)>,
    headers: HeaderMap,
) -> Response {
    let range = match parse_range(
        headers
            .get(header::RANGE)
            .and_then(|value| value.to_str().ok()),
    ) {
        Ok(range) => range,
        Err(()) => return StatusCode::RANGE_NOT_SATISFIABLE.into_response(),
    };

    match state.service.read(&dataset, &key, range).await {
        Ok(object) => {
            let status = if range.is_some() {
                StatusCode::PARTIAL_CONTENT
            } else {
                StatusCode::OK
            };
            let mut response = status.into_response();
            let response_headers = response.headers_mut();

            let content_type = object
                .content_type
                .as_deref()
                .unwrap_or("application/octet-stream");
            if let Ok(value) = HeaderValue::from_str(content_type) {
                response_headers.insert(header::CONTENT_TYPE, value);
            }
            if let Some(value) = object
                .etag
                .as_deref()
                .and_then(|etag| HeaderValue::from_str(etag).ok())
            {
                response_headers.insert(header::ETAG, value);
            }
            response_headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
            if let Ok(value) =
                HeaderValue::from_str(&format!("public, max-age={}", state.cache_seconds))
            {
                response_headers.insert(header::CACHE_CONTROL, value);
            }
            if let (Some((start, _)), Some(total)) = (range, object.total_size) {
                let end = start
                    .saturating_add(object.bytes.len() as u64)
                    .saturating_sub(1);
                if let Ok(value) = HeaderValue::from_str(&format!("bytes {start}-{end}/{total}")) {
                    response_headers.insert(header::CONTENT_RANGE, value);
                }
            }
            *response.body_mut() = axum::body::Body::from(object.bytes);
            response
        }
        Err(SeedError::UnknownDataset | SeedError::NotFound) => {
            StatusCode::NOT_FOUND.into_response()
        }
        Err(SeedError::InvalidKey) => StatusCode::BAD_REQUEST.into_response(),
        Err(SeedError::TooLarge) => StatusCode::PAYLOAD_TOO_LARGE.into_response(),
        Err(SeedError::Unavailable) => {
            (StatusCode::BAD_GATEWAY, "seed_unavailable").into_response()
        }
    }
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
            total_size: Some(size as u64),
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
    #[tokio::test]
    async fn serves_an_object_with_headers() {
        use axum::body::Body;
        use axum::http::Request;
        use http_body_util::BodyExt;
        use tower::ServiceExt;

        let service = Arc::new(service(FakeStore::new(Ok(object(10))), 1024));
        let app = super::router(super::SeedState::new(service, 300));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/v1/seed/tiles/tiles/area.pmtiles")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::OK);
        assert_eq!(
            response
                .headers()
                .get(axum::http::header::CONTENT_TYPE)
                .unwrap(),
            "application/vnd.pmtiles"
        );
        assert_eq!(
            response
                .headers()
                .get(axum::http::header::CACHE_CONTROL)
                .unwrap(),
            "public, max-age=300"
        );
        assert_eq!(
            response.headers().get(axum::http::header::ETAG).unwrap(),
            "\"abc\""
        );
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(body.len(), 10);
    }

    #[tokio::test]
    async fn answers_head_without_a_body() {
        use axum::body::Body;
        use axum::http::{Method, Request};
        use http_body_util::BodyExt;
        use tower::ServiceExt;

        let service = Arc::new(service(FakeStore::new(Ok(object(10))), 1024));
        let app = super::router(super::SeedState::new(service, 60));
        let response = app
            .oneshot(
                Request::builder()
                    .method(Method::HEAD)
                    .uri("/v1/seed/tiles/tiles/area.pmtiles")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert!(body.is_empty());
    }

    #[tokio::test]
    async fn rejects_a_write_method() {
        use axum::body::Body;
        use axum::http::{Method, Request};
        use tower::ServiceExt;

        let service = Arc::new(service(FakeStore::new(Ok(object(10))), 1024));
        let app = super::router(super::SeedState::new(service, 60));
        let response = app
            .oneshot(
                Request::builder()
                    .method(Method::PUT)
                    .uri("/v1/seed/tiles/tiles/area.pmtiles")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(
            response.status(),
            axum::http::StatusCode::METHOD_NOT_ALLOWED
        );
    }

    #[tokio::test]
    async fn returns_not_found_for_an_unknown_dataset() {
        use axum::body::Body;
        use axum::http::Request;
        use tower::ServiceExt;

        let service = Arc::new(service(FakeStore::new(Ok(object(10))), 1024));
        let app = super::router(super::SeedState::new(service, 60));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/v1/seed/secrets/a.bin")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn returns_bad_gateway_when_the_store_is_unavailable() {
        use axum::body::Body;
        use axum::http::Request;
        use tower::ServiceExt;

        let service = Arc::new(service(FakeStore::new(Err(StoreError::Unavailable)), 1024));
        let app = super::router(super::SeedState::new(service, 60));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/v1/seed/tiles/tiles/a.bin")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::BAD_GATEWAY);
    }

    #[tokio::test]
    async fn answers_a_range_with_partial_content() {
        use axum::body::Body;
        use axum::http::{header, Request};
        use tower::ServiceExt;

        let service = Arc::new(service(FakeStore::new(Ok(object(10))), 1024));
        let app = super::router(super::SeedState::new(service, 60));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/v1/seed/tiles/tiles/a.pmtiles")
                    .header(header::RANGE, "bytes=0-4")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::PARTIAL_CONTENT);
        assert_eq!(
            response.headers().get(header::CONTENT_RANGE).unwrap(),
            "bytes 0-9/10"
        );
    }
}
