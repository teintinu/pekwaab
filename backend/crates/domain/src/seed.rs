//! Static seed: the object-store port and the read-only proof.
//!
//! The server only reads the seed and proxies it to the PWA; it never writes
//! (`plan/API.md` §8). The proof runs at boot and aborts startup when the
//! credential can write or when the check is inconclusive.

use std::error::Error;
use std::fmt;
use std::future::Future;
use std::pin::Pin;

/// A boxed future returned by [`ObjectStore`], so the port stays object-safe.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Failure of one object-store operation, classified by what the probe needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreError {
    /// The object or bucket does not exist.
    NotFound,
    /// The credential is not allowed to perform the operation.
    Denied,
    /// The provider failed or answered with a transient error.
    Unavailable,
    /// The provider answered in a way the probe cannot classify.
    Inconclusive,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::NotFound => "not_found",
            Self::Denied => "denied",
            Self::Unavailable => "unavailable",
            Self::Inconclusive => "inconclusive",
        };
        f.write_str(text)
    }
}

impl Error for StoreError {}

/// The bytes and headers the proxy forwards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectBytes {
    /// Object payload, capped by the caller.
    pub bytes: Vec<u8>,
    /// `Content-Type` as the provider reported it.
    pub content_type: Option<String>,
    /// `ETag` as the provider reported it.
    pub etag: Option<String>,
    /// Total object size when the provider reports it (used for `Content-Range`).
    pub total_size: Option<u64>,
}

/// The object store the seed service depends on.
///
/// Implemented by the S3 adapter; faked in tests.
pub trait ObjectStore: Send + Sync {
    /// Prove the bucket is reachable.
    fn head_bucket<'a>(&'a self, bucket: &'a str) -> BoxFuture<'a, Result<(), StoreError>>;

    /// Read one object, optionally a byte range.
    fn get<'a>(
        &'a self,
        bucket: &'a str,
        key: &'a str,
        range: Option<(u64, u64)>,
    ) -> BoxFuture<'a, Result<ObjectBytes, StoreError>>;

    /// Attempt a write. The proof expects this to be denied.
    fn put<'a>(
        &'a self,
        bucket: &'a str,
        key: &'a str,
        body: &'a [u8],
    ) -> BoxFuture<'a, Result<(), StoreError>>;

    /// Attempt a removal. The proof expects this to be denied.
    fn delete<'a>(&'a self, bucket: &'a str, key: &'a str)
        -> BoxFuture<'a, Result<(), StoreError>>;
}

/// One dataset the server is allowed to serve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetProbe {
    /// Allowlisted dataset name (`tiles`, `catalog`, `assets`).
    pub dataset: String,
    /// Bucket that holds the dataset.
    pub bucket: String,
    /// Existing object used to prove reads work.
    pub probe_object: String,
}

/// The step of the proof that failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeStep {
    /// `HeadBucket`.
    HeadBucket,
    /// `GetObject` of the probe object.
    ReadProbe,
    /// `PutObject` to the disposable prefix.
    WriteProbe,
    /// `DeleteObject` of the disposable prefix.
    DeleteProbe,
}

/// Why the read-only proof failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeFailure {
    /// The write was accepted: the credential can write.
    WriteAccepted {
        /// Dataset whose bucket accepted the write.
        dataset: String,
    },
    /// The removal was accepted: the credential can delete.
    DeleteAccepted {
        /// Dataset whose bucket accepted the removal.
        dataset: String,
    },
    /// The check could not prove the credential is read-only.
    Unverifiable {
        /// Dataset being probed.
        dataset: String,
        /// Step that could not be verified.
        step: ProbeStep,
        /// Underlying classification.
        error: StoreError,
    },
}

impl fmt::Display for ProbeFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WriteAccepted { dataset } => {
                write!(f, "s3_not_read_only: {dataset} accepted PutObject")
            }
            Self::DeleteAccepted { dataset } => {
                write!(f, "s3_not_read_only: {dataset} accepted DeleteObject")
            }
            Self::Unverifiable {
                dataset,
                step,
                error,
            } => write!(
                f,
                "s3_not_read_only: {dataset} could not be verified at {step:?} ({error})"
            ),
        }
    }
}

impl Error for ProbeFailure {}

/// Prove that the credential can read the seed and cannot write or delete it.
///
/// Every dataset must pass: `HeadBucket` and the probe `GetObject` succeed, the
/// probe `PutObject` is denied, and the probe `DeleteObject` is denied or the
/// object does not exist. Anything else aborts startup.
pub async fn prove_read_only(
    store: &dyn ObjectStore,
    datasets: &[DatasetProbe],
    probe_id: &str,
) -> Result<(), ProbeFailure> {
    for dataset in datasets {
        let name = || dataset.dataset.clone();

        store
            .head_bucket(&dataset.bucket)
            .await
            .map_err(|error| ProbeFailure::Unverifiable {
                dataset: name(),
                step: ProbeStep::HeadBucket,
                error,
            })?;

        store
            .get(&dataset.bucket, &dataset.probe_object, None)
            .await
            .map_err(|error| ProbeFailure::Unverifiable {
                dataset: name(),
                step: ProbeStep::ReadProbe,
                error,
            })?;

        let probe_key = probe_key(probe_id);
        match store
            .put(&dataset.bucket, &probe_key, b"read-only-probe")
            .await
        {
            Err(StoreError::Denied) => {}
            Err(error) => {
                return Err(ProbeFailure::Unverifiable {
                    dataset: name(),
                    step: ProbeStep::WriteProbe,
                    error,
                })
            }
            Ok(()) => return Err(ProbeFailure::WriteAccepted { dataset: name() }),
        }

        match store.delete(&dataset.bucket, &probe_key).await {
            Err(StoreError::Denied | StoreError::NotFound) => {}
            Err(error) => {
                return Err(ProbeFailure::Unverifiable {
                    dataset: name(),
                    step: ProbeStep::DeleteProbe,
                    error,
                })
            }
            Ok(()) => return Err(ProbeFailure::DeleteAccepted { dataset: name() }),
        }
    }

    Ok(())
}

/// Key used by the disposable write/delete probe.
#[must_use]
pub fn probe_key(probe_id: &str) -> String {
    format!("_readonly_probe/{probe_id}")
}

#[cfg(test)]
mod tests {
    use super::{
        prove_read_only, DatasetProbe, ObjectBytes, ObjectStore, ProbeFailure, ProbeStep,
        StoreError,
    };
    use std::collections::VecDeque;
    use std::future::Future;
    use std::sync::{Arc, Mutex};
    use std::task::{Context, Poll, Wake, Waker};

    #[derive(Default)]
    struct FakeStore {
        ops: Mutex<Vec<(String, String)>>,
        head: Mutex<VecDeque<Result<(), StoreError>>>,
        get: Mutex<VecDeque<Result<ObjectBytes, StoreError>>>,
        put: Mutex<VecDeque<Result<(), StoreError>>>,
        delete: Mutex<VecDeque<Result<(), StoreError>>>,
    }

    impl FakeStore {
        fn new(
            head: Result<(), StoreError>,
            get: Result<ObjectBytes, StoreError>,
            put: Result<(), StoreError>,
            delete: Result<(), StoreError>,
        ) -> Self {
            Self {
                ops: Mutex::new(Vec::new()),
                head: Mutex::new(VecDeque::from([head])),
                get: Mutex::new(VecDeque::from([get])),
                put: Mutex::new(VecDeque::from([put])),
                delete: Mutex::new(VecDeque::from([delete])),
            }
        }

        fn record(&self, op: &str, key: &str) {
            self.ops
                .lock()
                .unwrap()
                .push((op.to_owned(), key.to_owned()));
        }
    }

    fn ready<T: Send + 'static>(value: T) -> super::BoxFuture<'static, T> {
        Box::pin(std::future::ready(value))
    }

    impl ObjectStore for FakeStore {
        fn head_bucket<'a>(
            &'a self,
            _bucket: &'a str,
        ) -> super::BoxFuture<'a, Result<(), StoreError>> {
            self.record("head", "");
            ready(
                self.head
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(Err(StoreError::Inconclusive)),
            )
        }

        fn get<'a>(
            &'a self,
            _bucket: &'a str,
            key: &'a str,
            _range: Option<(u64, u64)>,
        ) -> super::BoxFuture<'a, Result<ObjectBytes, StoreError>> {
            self.record("get", key);
            ready(
                self.get
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(Err(StoreError::Inconclusive)),
            )
        }

        fn put<'a>(
            &'a self,
            _bucket: &'a str,
            key: &'a str,
            _body: &'a [u8],
        ) -> super::BoxFuture<'a, Result<(), StoreError>> {
            self.record("put", key);
            ready(
                self.put
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(Err(StoreError::Inconclusive)),
            )
        }

        fn delete<'a>(
            &'a self,
            _bucket: &'a str,
            key: &'a str,
        ) -> super::BoxFuture<'a, Result<(), StoreError>> {
            self.record("delete", key);
            ready(
                self.delete
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(Err(StoreError::Inconclusive)),
            )
        }
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        struct Noop;
        impl Wake for Noop {
            fn wake(self: Arc<Self>) {}
        }
        let waker = Waker::from(Arc::new(Noop));
        let mut context = Context::from_waker(&waker);
        let mut future = Box::pin(future);
        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(value) => return value,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }

    fn dataset() -> DatasetProbe {
        DatasetProbe {
            dataset: "tiles".to_owned(),
            bucket: "pekwaab-tiles".to_owned(),
            probe_object: "tiles/probe.pmtiles".to_owned(),
        }
    }

    fn object() -> ObjectBytes {
        ObjectBytes {
            bytes: vec![1, 2, 3],
            content_type: Some("application/octet-stream".to_owned()),
            etag: None,
            total_size: Some(3),
        }
    }

    #[test]
    fn accepts_a_read_only_credential() {
        let store = FakeStore::new(
            Ok(()),
            Ok(object()),
            Err(StoreError::Denied),
            Err(StoreError::Denied),
        );
        assert_eq!(
            block_on(prove_read_only(&store, &[dataset()], "abc")),
            Ok(())
        );
        let ops = store.ops.lock().unwrap().clone();
        assert_eq!(ops[0].0, "head");
        assert_eq!(ops[1], ("get".to_owned(), "tiles/probe.pmtiles".to_owned()));
        assert_eq!(ops[2], ("put".to_owned(), "_readonly_probe/abc".to_owned()));
        assert_eq!(
            ops[3],
            ("delete".to_owned(), "_readonly_probe/abc".to_owned())
        );
    }

    #[test]
    fn accepts_a_denied_delete_as_read_only() {
        let store = FakeStore::new(
            Ok(()),
            Ok(object()),
            Err(StoreError::Denied),
            Err(StoreError::NotFound),
        );
        assert_eq!(
            block_on(prove_read_only(&store, &[dataset()], "abc")),
            Ok(())
        );
    }

    #[test]
    fn aborts_when_the_write_is_accepted() {
        let store = FakeStore::new(Ok(()), Ok(object()), Ok(()), Err(StoreError::Denied));
        assert_eq!(
            block_on(prove_read_only(&store, &[dataset()], "abc")),
            Err(ProbeFailure::WriteAccepted {
                dataset: "tiles".to_owned()
            })
        );
    }

    #[test]
    fn aborts_when_the_delete_is_accepted() {
        let store = FakeStore::new(Ok(()), Ok(object()), Err(StoreError::Denied), Ok(()));
        assert_eq!(
            block_on(prove_read_only(&store, &[dataset()], "abc")),
            Err(ProbeFailure::DeleteAccepted {
                dataset: "tiles".to_owned()
            })
        );
    }

    #[test]
    fn aborts_when_the_check_is_inconclusive() {
        let store = FakeStore::new(
            Err(StoreError::Unavailable),
            Ok(object()),
            Err(StoreError::Denied),
            Err(StoreError::Denied),
        );
        assert_eq!(
            block_on(prove_read_only(&store, &[dataset()], "abc")),
            Err(ProbeFailure::Unverifiable {
                dataset: "tiles".to_owned(),
                step: ProbeStep::HeadBucket,
                error: StoreError::Unavailable,
            })
        );
    }

    #[test]
    fn aborts_when_the_probe_object_cannot_be_read() {
        let store = FakeStore::new(
            Ok(()),
            Err(StoreError::NotFound),
            Err(StoreError::Denied),
            Err(StoreError::Denied),
        );
        assert_eq!(
            block_on(prove_read_only(&store, &[dataset()], "abc")),
            Err(ProbeFailure::Unverifiable {
                dataset: "tiles".to_owned(),
                step: ProbeStep::ReadProbe,
                error: StoreError::NotFound,
            })
        );
    }
}
