//! Cloudflare Realtime TURN credential broker (`plan/API.md` §7).
//!
//! The API token never leaves the server; the client receives only the
//! ephemeral `iceServers` entry.

use std::time::Duration;

use pekwaab_domain::auth::AuthError;
use pekwaab_domain::node::{IceServer, TurnBroker};
use pekwaab_domain::seed::BoxFuture;
use serde::Deserialize;

const DEFAULT_ENDPOINT: &str = "https://rtc.live.cloudflare.com/v1/turn/credentials";

/// Cloudflare TURN credentials client.
pub struct CloudflareTurn {
    key_id: String,
    api_token: String,
    endpoint: String,
    http: reqwest::Client,
}

impl CloudflareTurn {
    /// Build the broker from the Cloudflare TURN key id and API token.
    #[must_use]
    pub fn new(key_id: String, api_token: String) -> Self {
        Self {
            key_id,
            api_token,
            endpoint: DEFAULT_ENDPOINT.to_owned(),
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(5))
                .build()
                .unwrap_or_default(),
        }
    }
}

#[derive(Deserialize)]
struct CredentialsResponse {
    #[serde(rename = "iceServers")]
    ice_servers: Vec<RawIceServer>,
}

#[derive(Deserialize)]
struct RawIceServer {
    urls: Vec<String>,
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    credential: Option<String>,
}

impl TurnBroker for CloudflareTurn {
    fn ice_servers<'a>(&'a self, ttl_s: u64) -> BoxFuture<'a, Result<Vec<IceServer>, AuthError>> {
        Box::pin(async move {
            let response = self
                .http
                .get(&self.endpoint)
                .query(&[
                    ("apiToken", self.key_id.as_str()),
                    ("ttl", &ttl_s.to_string()),
                ])
                .bearer_auth(&self.api_token)
                .send()
                .await
                .map_err(|_| AuthError::ProviderUnavailable)?;
            if !response.status().is_success() {
                return Err(AuthError::ProviderUnavailable);
            }
            let body: CredentialsResponse = response
                .json()
                .await
                .map_err(|_| AuthError::ProviderUnavailable)?;
            Ok(body
                .ice_servers
                .into_iter()
                .map(|server| IceServer {
                    urls: server.urls,
                    username: server.username,
                    credential: server.credential,
                })
                .collect())
        })
    }
}

/// Broker used when Cloudflare is not configured: TURN stays unavailable and
/// clients fall back to direct connections.
pub struct UnavailableTurn;

impl TurnBroker for UnavailableTurn {
    fn ice_servers<'a>(&'a self, _ttl_s: u64) -> BoxFuture<'a, Result<Vec<IceServer>, AuthError>> {
        Box::pin(async move { Err(AuthError::ProviderUnavailable) })
    }
}
