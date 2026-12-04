//! Nodes and rendezvous (`plan/API.md` §4–§5).
//!
//! A node is an authenticated online instance able to open data channels.
//! Peers only ever see a rotating `peer_ref` and the public key.

use crate::auth::AuthError;
use crate::seed::BoxFuture;

/// Epoch length: `peer_ref` and the public key rotate every 10 minutes.
pub const EPOCH_MS: i64 = 10 * 60 * 1000;
/// A node expires after 120 s without a heartbeat.
pub const NODE_TTL_MS: i64 = 120 * 1000;
/// Heartbeat interval advertised to clients.
pub const HEARTBEAT_S: i64 = 30;
/// Topics the server routes (content lives in the envelopes).
pub const TOPICS: [&str; 5] = ["hazard", "traffic", "signal", "route", "seed"];
/// Rendezvous page size ceiling.
pub const MAX_RENDEZVOUS_LIMIT: usize = 32;

/// A node is either an authenticated user device or an always-on seed pod.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    /// Authenticated user device (OIDC session).
    User,
    /// Community pod authenticated by a service token.
    Seed,
}

impl NodeKind {
    /// Wire name.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Seed => "seed",
        }
    }

    /// Parse the wire name.
    ///
    /// # Errors
    /// Returns [`AuthError::InvalidRequest`] for an unknown kind.
    pub fn parse(value: &str) -> Result<Self, AuthError> {
        match value {
            "user" => Ok(Self::User),
            "seed" => Ok(Self::Seed),
            _ => Err(AuthError::InvalidRequest),
        }
    }
}

/// What a client registers as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeRegistration {
    /// User device or seed pod.
    pub kind: NodeKind,
    /// Coarse geohash cell (5–6 chars); ignored for seeds.
    pub cell: Option<String>,
    /// Whether the client prefers IPv6 candidates.
    pub prefer_ipv6: bool,
    /// Topics the node can serve, from [`TOPICS`].
    pub capabilities: Vec<String>,
    /// Ed25519 public key for the current epoch, base64.
    pub public_key: String,
}

impl NodeRegistration {
    /// Validate the registration.
    ///
    /// # Errors
    /// Returns [`AuthError::InvalidRequest`] when a field is malformed.
    pub fn validate(&self) -> Result<(), AuthError> {
        if self.capabilities.is_empty()
            || self
                .capabilities
                .iter()
                .any(|capability| !TOPICS.contains(&capability.as_str()))
        {
            return Err(AuthError::InvalidRequest);
        }
        if self.public_key.is_empty() || self.public_key.len() > 256 {
            return Err(AuthError::InvalidRequest);
        }
        if self.kind == NodeKind::User {
            let cell = self.cell.as_deref().ok_or(AuthError::InvalidRequest)?;
            if !(5..=6).contains(&cell.len())
                || !cell
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            {
                return Err(AuthError::InvalidRequest);
            }
        }
        Ok(())
    }
}

/// What a node receives on registration and heartbeat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeResponse {
    /// Private node id (never sent to peers).
    pub node_id: String,
    /// User device or seed pod.
    pub kind: NodeKind,
    /// `cell` for users, `all` for seeds.
    pub coverage: String,
    /// Rotating reference peers see.
    pub peer_ref: String,
    /// Current epoch start, ms.
    pub epoch: i64,
    /// Absolute expiry, ms.
    pub expires_at_ms: i64,
    /// Heartbeat interval, seconds.
    pub heartbeat_s: i64,
    /// When the next epoch starts, ms.
    pub next_epoch_ms: i64,
}

/// What peers see in the rendezvous.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerView {
    /// Rotating opaque reference.
    pub peer_ref: String,
    /// Public key for the current epoch.
    pub public_key: String,
    /// Topics the peer serves.
    pub capabilities: Vec<String>,
    /// Whether this is an always-on seed pod.
    pub seed: bool,
    /// Absolute expiry, ms.
    pub expires_at_ms: i64,
}

/// Rendezvous response for one cell and topic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendezvous {
    /// Requested cell.
    pub cell: String,
    /// Requested topic.
    pub topic: String,
    /// Current epoch start, ms.
    pub epoch: i64,
    /// Next epoch start, ms.
    pub next_epoch_ms: i64,
    /// Eligible peers, capped by the request limit.
    pub peers: Vec<PeerView>,
}

/// Start of the epoch containing `now_ms`.
#[must_use]
pub fn epoch_start(now_ms: i64) -> i64 {
    now_ms - now_ms.rem_euclid(EPOCH_MS)
}

/// Capabilities keyed by topic, for a seed that covers everything.
#[must_use]
pub fn all_topics() -> Vec<String> {
    TOPICS
        .iter()
        .map(std::string::ToString::to_string)
        .collect()
}

/// One ICE server entry returned to clients.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IceServer {
    /// STUN/TURN URLs, IPv6-first order.
    pub urls: Vec<String>,
    /// TURN username (absent for STUN).
    pub username: Option<String>,
    /// TURN credential (absent for STUN).
    pub credential: Option<String>,
}

/// Issues ephemeral Cloudflare STUN/TURN credentials (`plan/API.md` §7).
pub trait TurnBroker: Send + Sync {
    /// Fetch fresh ICE servers valid for `ttl_s` seconds.
    fn ice_servers<'a>(&'a self, ttl_s: u64) -> BoxFuture<'a, Result<Vec<IceServer>, AuthError>>;
}
