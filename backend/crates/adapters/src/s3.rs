//! S3 adapter for the static seed (`plan/API.md` §8).
//!
//! Wraps `rust-s3` and translates the provider's answers into the port's
//! classification. The credential is read-only; the boot probe proves it.

use std::collections::BTreeMap;

use pekwaab_domain::seed::{BoxFuture, ObjectBytes, ObjectStore, StoreError};
use s3::creds::Credentials;
use s3::error::S3Error;
use s3::{Bucket, Region};

/// Object store backed by S3-compatible buckets.
pub struct S3ObjectStore {
    buckets: BTreeMap<String, Box<Bucket>>,
}

impl S3ObjectStore {
    /// Build one client per bucket, all pointing at the same endpoint.
    ///
    /// # Errors
    /// Returns [`StoreError`] when the client cannot be created.
    pub fn new(
        endpoint: &str,
        region: &str,
        access_key: &str,
        secret_key: &str,
        force_path_style: bool,
        buckets: impl IntoIterator<Item = String>,
    ) -> Result<Self, StoreError> {
        let mut clients = BTreeMap::new();
        for name in buckets {
            if clients.contains_key(&name) {
                continue;
            }
            let credentials =
                Credentials::new(Some(access_key), Some(secret_key), None, None, None)
                    .map_err(|_| StoreError::Inconclusive)?;
            let region = Region::Custom {
                region: region.to_owned(),
                endpoint: endpoint.to_owned(),
            };
            let mut bucket = Bucket::new(&name, region, credentials).map_err(map_s3_error)?;
            if force_path_style {
                bucket.set_path_style();
            }
            clients.insert(name, bucket);
        }
        Ok(Self { buckets: clients })
    }

    fn bucket(&self, name: &str) -> Result<&Bucket, StoreError> {
        self.buckets
            .get(name)
            .map(Box::as_ref)
            .ok_or(StoreError::NotFound)
    }
}

impl ObjectStore for S3ObjectStore {
    fn head_bucket<'a>(&'a self, bucket: &'a str) -> BoxFuture<'a, Result<(), StoreError>> {
        Box::pin(async move {
            // `location()` is a bucket-level GET; its status proves bucket access
            // without requiring the account-wide ListBuckets permission.
            let (_, status) = self
                .bucket(bucket)?
                .location()
                .await
                .map_err(map_s3_error)?;
            match status_error(status) {
                Some(error) => Err(error),
                None => Ok(()),
            }
        })
    }

    fn get<'a>(
        &'a self,
        bucket: &'a str,
        key: &'a str,
        range: Option<(u64, u64)>,
    ) -> BoxFuture<'a, Result<ObjectBytes, StoreError>> {
        Box::pin(async move {
            let bucket = self.bucket(bucket)?;
            let response = match range {
                Some((start, end)) => {
                    let end = if end == u64::MAX { None } else { Some(end) };
                    bucket.get_object_range(key, start, end).await
                }
                None => bucket.get_object(key).await,
            }
            .map_err(map_s3_error)?;

            if let Some(error) = status_error(response.status_code()) {
                return Err(error);
            }

            let headers = response.headers();
            Ok(ObjectBytes {
                bytes: response.into_bytes().to_vec(),
                content_type: header(&headers, "content-type"),
                etag: header(&headers, "etag"),
                total_size: header(&headers, "content-range").and_then(|value| {
                    value
                        .rsplit('/')
                        .next()
                        .and_then(|total| total.parse().ok())
                }),
            })
        })
    }

    fn put<'a>(
        &'a self,
        bucket: &'a str,
        key: &'a str,
        body: &'a [u8],
    ) -> BoxFuture<'a, Result<(), StoreError>> {
        Box::pin(async move {
            let response = self
                .bucket(bucket)?
                .put_object(key, body)
                .await
                .map_err(map_s3_error)?;
            match status_error(response.status_code()) {
                Some(error) => Err(error),
                None => Ok(()),
            }
        })
    }

    fn delete<'a>(
        &'a self,
        bucket: &'a str,
        key: &'a str,
    ) -> BoxFuture<'a, Result<(), StoreError>> {
        Box::pin(async move {
            let response = self
                .bucket(bucket)?
                .delete_object(key)
                .await
                .map_err(map_s3_error)?;
            match status_error(response.status_code()) {
                Some(error) => Err(error),
                None => Ok(()),
            }
        })
    }
}

fn header(headers: &std::collections::HashMap<String, String>, name: &str) -> Option<String> {
    headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.clone())
}

fn status_error(code: u16) -> Option<StoreError> {
    match code {
        200..=299 => None,
        401 | 403 => Some(StoreError::Denied),
        404 => Some(StoreError::NotFound),
        408 | 429 | 500..=599 => Some(StoreError::Unavailable),
        _ => Some(StoreError::Inconclusive),
    }
}

fn map_s3_error(error: S3Error) -> StoreError {
    match error {
        S3Error::HttpFailWithBody(code, _) => {
            status_error(code).unwrap_or(StoreError::Inconclusive)
        }
        S3Error::Reqwest(_) | S3Error::Io(_) => StoreError::Unavailable,
        _ => StoreError::Inconclusive,
    }
}

#[cfg(test)]
mod tests {
    use super::{header, status_error};
    use pekwaab_domain::seed::StoreError;
    use std::collections::HashMap;

    #[test]
    fn classifies_http_status_codes() {
        assert_eq!(status_error(200), None);
        assert_eq!(status_error(206), None);
        assert_eq!(status_error(401), Some(StoreError::Denied));
        assert_eq!(status_error(403), Some(StoreError::Denied));
        assert_eq!(status_error(404), Some(StoreError::NotFound));
        assert_eq!(status_error(503), Some(StoreError::Unavailable));
        assert_eq!(status_error(429), Some(StoreError::Unavailable));
        assert_eq!(status_error(418), Some(StoreError::Inconclusive));
    }

    #[test]
    fn reads_headers_case_insensitively() {
        let mut headers = HashMap::new();
        headers.insert(
            "Content-Type".to_owned(),
            "application/vnd.pmtiles".to_owned(),
        );
        headers.insert("ETag".to_owned(), "\"abc\"".to_owned());
        assert_eq!(
            header(&headers, "content-type").as_deref(),
            Some("application/vnd.pmtiles")
        );
        assert_eq!(header(&headers, "etag").as_deref(), Some("\"abc\""));
        assert_eq!(header(&headers, "missing"), None);
    }
}
