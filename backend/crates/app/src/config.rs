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

/// One OIDC provider the server can act as a confidential client for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    /// Google identity.
    Google,
    /// Apple identity.
    Apple,
    /// Microsoft identity.
    Microsoft,
}

/// Configuration of a single OIDC provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderConfig {
    /// Which provider this is.
    pub provider: Provider,
    /// OIDC client id.
    pub client_id: String,
    /// OIDC client secret (Google, Microsoft).
    pub client_secret: Option<String>,
    /// Microsoft tenant.
    pub tenant: Option<String>,
    /// Apple team id.
    pub team_id: Option<String>,
    /// Apple key id.
    pub key_id: Option<String>,
    /// Apple private key.
    pub private_key: Option<String>,
}

/// Authentication configuration: public base URL and enabled providers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthConfig {
    /// Public base URL used to build the redirect URI.
    pub public_base_url: String,
    /// Providers that have a complete configuration.
    pub providers: Vec<ProviderConfig>,
}

impl AuthConfig {
    /// Read the OIDC configuration, or `None` when no provider is configured.
    ///
    /// # Errors
    /// Returns [`ConfigError`] when a provider is partially configured or the
    /// public base URL is missing or invalid.
    pub fn from_env<F>(get: F) -> Result<Option<Self>, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let mut providers = Vec::new();

        if any_present(&get, &["OIDC_GOOGLE_CLIENT_ID", "OIDC_GOOGLE_SECRET"]) {
            providers.push(ProviderConfig {
                provider: Provider::Google,
                client_id: required(&get, "OIDC_GOOGLE_CLIENT_ID")?,
                client_secret: Some(required(&get, "OIDC_GOOGLE_SECRET")?),
                tenant: None,
                team_id: None,
                key_id: None,
                private_key: None,
            });
        }

        if any_present(
            &get,
            &[
                "OIDC_APPLE_CLIENT_ID",
                "OIDC_APPLE_TEAM_ID",
                "OIDC_APPLE_KEY_ID",
                "OIDC_APPLE_PRIVATE_KEY",
            ],
        ) {
            providers.push(ProviderConfig {
                provider: Provider::Apple,
                client_id: required(&get, "OIDC_APPLE_CLIENT_ID")?,
                client_secret: None,
                tenant: None,
                team_id: Some(required(&get, "OIDC_APPLE_TEAM_ID")?),
                key_id: Some(required(&get, "OIDC_APPLE_KEY_ID")?),
                private_key: Some(required(&get, "OIDC_APPLE_PRIVATE_KEY")?),
            });
        }

        if any_present(
            &get,
            &[
                "OIDC_MICROSOFT_CLIENT_ID",
                "OIDC_MICROSOFT_SECRET",
                "OIDC_MICROSOFT_TENANT",
            ],
        ) {
            providers.push(ProviderConfig {
                provider: Provider::Microsoft,
                client_id: required(&get, "OIDC_MICROSOFT_CLIENT_ID")?,
                client_secret: Some(required(&get, "OIDC_MICROSOFT_SECRET")?),
                tenant: Some(required(&get, "OIDC_MICROSOFT_TENANT")?),
                team_id: None,
                key_id: None,
                private_key: None,
            });
        }

        if providers.is_empty() {
            return Ok(None);
        }

        let public_base_url = required(&get, "AUTH_PUBLIC_BASE_URL")?;
        if !(public_base_url.starts_with("https://") || public_base_url.starts_with("http://")) {
            return Err(ConfigError::Invalid("AUTH_PUBLIC_BASE_URL"));
        }

        Ok(Some(Self {
            public_base_url,
            providers,
        }))
    }
}

fn any_present<F>(get: &F, names: &[&str]) -> bool
where
    F: Fn(&str) -> Option<String>,
{
    names
        .iter()
        .any(|name| get(name).is_some_and(|value| !value.trim().is_empty()))
}

#[cfg(test)]
mod tests {
    use super::{AuthConfig, ConfigError, Provider, SeedConfig};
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
    #[test]
    fn auth_is_disabled_without_providers() {
        let empty = env(&[]);
        assert_eq!(
            AuthConfig::from_env(|key| empty.get(key).cloned()),
            Ok(None)
        );
    }

    #[test]
    fn parses_google_apple_and_microsoft() {
        let values = env(&[
            ("OIDC_GOOGLE_CLIENT_ID", "g-id"),
            ("OIDC_GOOGLE_SECRET", "g-secret"),
            ("OIDC_APPLE_CLIENT_ID", "a-id"),
            ("OIDC_APPLE_TEAM_ID", "team"),
            ("OIDC_APPLE_KEY_ID", "key"),
            ("OIDC_APPLE_PRIVATE_KEY", "pem"),
            ("OIDC_MICROSOFT_CLIENT_ID", "m-id"),
            ("OIDC_MICROSOFT_SECRET", "m-secret"),
            ("OIDC_MICROSOFT_TENANT", "common"),
            ("AUTH_PUBLIC_BASE_URL", "https://api.example.test"),
        ]);
        let config = AuthConfig::from_env(|key| values.get(key).cloned())
            .unwrap()
            .unwrap();
        assert_eq!(config.providers.len(), 3);
        assert_eq!(config.public_base_url, "https://api.example.test");
        assert!(config
            .providers
            .iter()
            .any(|p| p.provider == Provider::Google));
        assert_eq!(
            config
                .providers
                .iter()
                .find(|p| p.provider == Provider::Apple)
                .and_then(|p| p.key_id.as_deref()),
            Some("key")
        );
        assert_eq!(
            config
                .providers
                .iter()
                .find(|p| p.provider == Provider::Microsoft)
                .and_then(|p| p.tenant.as_deref()),
            Some("common")
        );
    }

    #[test]
    fn refuses_a_partial_provider() {
        let values = env(&[("OIDC_GOOGLE_CLIENT_ID", "g-id")]);
        assert_eq!(
            AuthConfig::from_env(|key| values.get(key).cloned()),
            Err(ConfigError::Missing("OIDC_GOOGLE_SECRET"))
        );
    }

    #[test]
    fn refuses_a_provider_without_a_public_base_url() {
        let values = env(&[
            ("OIDC_GOOGLE_CLIENT_ID", "g-id"),
            ("OIDC_GOOGLE_SECRET", "g-secret"),
        ]);
        assert_eq!(
            AuthConfig::from_env(|key| values.get(key).cloned()),
            Err(ConfigError::Missing("AUTH_PUBLIC_BASE_URL"))
        );
    }

    #[test]
    fn refuses_an_invalid_public_base_url() {
        let values = env(&[
            ("OIDC_GOOGLE_CLIENT_ID", "g-id"),
            ("OIDC_GOOGLE_SECRET", "g-secret"),
            ("AUTH_PUBLIC_BASE_URL", "api.example.test"),
        ]);
        assert_eq!(
            AuthConfig::from_env(|key| values.get(key).cloned()),
            Err(ConfigError::Invalid("AUTH_PUBLIC_BASE_URL"))
        );
    }
}
