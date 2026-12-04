//! Process configuration read from the environment (`plan/API.md` §8.4).
//!
//! Secrets are only carried, never logged. The seed is disabled when
//! `S3_DATASETS` is absent; with datasets configured, every other seed
//! variable becomes mandatory.

use std::collections::BTreeSet;

/// One allowlisted dataset and its bucket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetConfig {
    /// Dataset name exposed by the proxy (`tiles`, `catalog`, `assets`).
    pub name: String,
    /// Bucket that stores the dataset.
    pub bucket: String,
}

/// Static seed configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedConfig {
    /// S3-compatible endpoint.
    pub endpoint: String,
    /// Signing region.
    pub region: String,
    /// Path-style addressing for providers that require it.
    pub force_path_style: bool,
    /// Read-only access key.
    pub access_key: String,
    /// Read-only secret.
    pub secret_key: String,
    /// Allowlisted datasets, in declaration order.
    pub datasets: Vec<DatasetConfig>,
    /// Existing object used by the read proof.
    pub probe_object: String,
    /// Cap per proxy response.
    pub proxy_max_bytes: usize,
    /// Public cache window in seconds.
    pub proxy_cache_seconds: u32,
}

/// Why the environment could not be turned into a configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    /// A required variable is missing.
    Missing(&'static str),
    /// A variable is present but invalid.
    Invalid(&'static str),
}

const DEFAULT_REGION: &str = "us-east-1";
const DEFAULT_MAX_BYTES: usize = 1024 * 1024;
const DEFAULT_CACHE_SECONDS: u32 = 3600;

impl SeedConfig {
    /// Read the seed configuration, or `None` when the seed is disabled.
    ///
    /// # Errors
    /// Returns [`ConfigError`] when a required variable is missing or invalid.
    pub fn from_env<F>(get: F) -> Result<Option<Self>, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let Some(raw_datasets) = get("S3_DATASETS").filter(|value| !value.trim().is_empty()) else {
            return Ok(None);
        };

        let endpoint = required(&get, "S3_ENDPOINT")?;
        let access_key = required(&get, "S3_READONLY_ACCESS_KEY")?;
        let secret_key = required(&get, "S3_READONLY_SECRET")?;
        let probe_object = required(&get, "S3_PROBE_OBJECT")?;

        let region = get("S3_REGION").unwrap_or_else(|| DEFAULT_REGION.to_owned());
        let force_path_style = match get("S3_FORCE_PATH_STYLE").as_deref() {
            None => false,
            Some("1" | "true" | "yes") => true,
            Some("0" | "false" | "no") => false,
            Some(_) => return Err(ConfigError::Invalid("S3_FORCE_PATH_STYLE")),
        };
        let proxy_max_bytes = number(&get, "S3_PROXY_MAX_BYTES")?.unwrap_or(DEFAULT_MAX_BYTES);
        let proxy_cache_seconds =
            number(&get, "S3_PROXY_CACHE_SECONDS")?.unwrap_or(DEFAULT_CACHE_SECONDS);

        let datasets = parse_datasets(&raw_datasets)?;

        Ok(Some(Self {
            endpoint,
            region,
            force_path_style,
            access_key,
            secret_key,
            datasets,
            probe_object,
            proxy_max_bytes,
            proxy_cache_seconds,
        }))
    }
}

fn required<F>(get: &F, name: &'static str) -> Result<String, ConfigError>
where
    F: Fn(&str) -> Option<String>,
{
    get(name)
        .filter(|value| !value.trim().is_empty())
        .ok_or(ConfigError::Missing(name))
}

fn number<F, T>(get: &F, name: &'static str) -> Result<Option<T>, ConfigError>
where
    F: Fn(&str) -> Option<String>,
    T: std::str::FromStr,
{
    match get(name) {
        None => Ok(None),
        Some(value) => value
            .trim()
            .parse::<T>()
            .map(Some)
            .map_err(|_| ConfigError::Invalid(name)),
    }
}

fn parse_datasets(raw: &str) -> Result<Vec<DatasetConfig>, ConfigError> {
    let mut seen = BTreeSet::new();
    let mut datasets = Vec::new();
    for entry in raw.split(',') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        let (name, bucket) = entry
            .split_once('=')
            .ok_or(ConfigError::Invalid("S3_DATASETS"))?;
        let (name, bucket) = (name.trim(), bucket.trim());
        if name.is_empty() || bucket.is_empty() || !seen.insert(name.to_owned()) {
            return Err(ConfigError::Invalid("S3_DATASETS"));
        }
        datasets.push(DatasetConfig {
            name: name.to_owned(),
            bucket: bucket.to_owned(),
        });
    }
    if datasets.is_empty() {
        return Err(ConfigError::Invalid("S3_DATASETS"));
    }
    Ok(datasets)
}

#[cfg(test)]
mod tests {
    use super::{ConfigError, SeedConfig};
    use std::collections::HashMap;

    fn env(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn seed_is_disabled_without_datasets() {
        let empty = env(&[]);
        assert_eq!(
            SeedConfig::from_env(|key| empty.get(key).cloned()),
            Ok(None)
        );
    }

    #[test]
    fn parses_a_complete_environment() {
        let values = env(&[
            ("S3_DATASETS", "tiles=pekwaab-tiles,catalog=pekwaab-catalog"),
            ("S3_ENDPOINT", "https://s3.example.test"),
            ("S3_READONLY_ACCESS_KEY", "AKIA"),
            ("S3_READONLY_SECRET", "secret"),
            ("S3_PROBE_OBJECT", "tiles/probe.pmtiles"),
            ("S3_FORCE_PATH_STYLE", "true"),
            ("S3_PROXY_MAX_BYTES", "2048"),
            ("S3_PROXY_CACHE_SECONDS", "120"),
        ]);
        let config = SeedConfig::from_env(|key| values.get(key).cloned())
            .unwrap()
            .unwrap();
        assert_eq!(config.endpoint, "https://s3.example.test");
        assert_eq!(config.region, "us-east-1");
        assert!(config.force_path_style);
        assert_eq!(config.datasets.len(), 2);
        assert_eq!(config.datasets[0].name, "tiles");
        assert_eq!(config.datasets[1].bucket, "pekwaab-catalog");
        assert_eq!(config.proxy_max_bytes, 2048);
        assert_eq!(config.proxy_cache_seconds, 120);
    }

    #[test]
    fn applies_defaults() {
        let values = env(&[
            ("S3_DATASETS", "tiles=bucket"),
            ("S3_ENDPOINT", "https://s3.example.test"),
            ("S3_READONLY_ACCESS_KEY", "AKIA"),
            ("S3_READONLY_SECRET", "secret"),
            ("S3_PROBE_OBJECT", "probe.bin"),
        ]);
        let config = SeedConfig::from_env(|key| values.get(key).cloned())
            .unwrap()
            .unwrap();
        assert!(!config.force_path_style);
        assert_eq!(config.proxy_max_bytes, 1024 * 1024);
        assert_eq!(config.proxy_cache_seconds, 3600);
    }

    #[test]
    fn refuses_a_missing_probe_object() {
        let values = env(&[
            ("S3_DATASETS", "tiles=bucket"),
            ("S3_ENDPOINT", "https://s3.example.test"),
            ("S3_READONLY_ACCESS_KEY", "AKIA"),
            ("S3_READONLY_SECRET", "secret"),
        ]);
        assert_eq!(
            SeedConfig::from_env(|key| values.get(key).cloned()),
            Err(ConfigError::Missing("S3_PROBE_OBJECT"))
        );
    }

    #[test]
    fn refuses_a_malformed_dataset_map() {
        let values = env(&[
            ("S3_DATASETS", "tiles-bucket"),
            ("S3_ENDPOINT", "https://s3.example.test"),
            ("S3_READONLY_ACCESS_KEY", "AKIA"),
            ("S3_READONLY_SECRET", "secret"),
            ("S3_PROBE_OBJECT", "probe.bin"),
        ]);
        assert_eq!(
            SeedConfig::from_env(|key| values.get(key).cloned()),
            Err(ConfigError::Invalid("S3_DATASETS"))
        );
    }

    #[test]
    fn refuses_a_duplicate_dataset() {
        let values = env(&[
            ("S3_DATASETS", "tiles=a,tiles=b"),
            ("S3_ENDPOINT", "https://s3.example.test"),
            ("S3_READONLY_ACCESS_KEY", "AKIA"),
            ("S3_READONLY_SECRET", "secret"),
            ("S3_PROBE_OBJECT", "probe.bin"),
        ]);
        assert_eq!(
            SeedConfig::from_env(|key| values.get(key).cloned()),
            Err(ConfigError::Invalid("S3_DATASETS"))
        );
    }

    #[test]
    fn refuses_a_bad_boolean() {
        let values = env(&[
            ("S3_DATASETS", "tiles=bucket"),
            ("S3_ENDPOINT", "https://s3.example.test"),
            ("S3_READONLY_ACCESS_KEY", "AKIA"),
            ("S3_READONLY_SECRET", "secret"),
            ("S3_PROBE_OBJECT", "probe.bin"),
            ("S3_FORCE_PATH_STYLE", "maybe"),
        ]);
        assert_eq!(
            SeedConfig::from_env(|key| values.get(key).cloned()),
            Err(ConfigError::Invalid("S3_FORCE_PATH_STYLE"))
        );
    }
}
