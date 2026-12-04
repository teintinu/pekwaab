//! Node directory and rendezvous (`plan/API.md` §4–§5).
//!
//! Nodes register, heartbeat and expire; the rendezvous returns only peers of the
//! requested cell and topic, never an account, `node_id`, IP or coordinate.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use pekwaab_domain::auth::{AccountId, AuthError, Clock, Hasher, TokenSource};
use pekwaab_domain::node::{
    all_topics, epoch_start, NodeKind, NodeRegistration, NodeResponse, PeerView, Rendezvous,
    EPOCH_MS, HEARTBEAT_S, MAX_RENDEZVOUS_LIMIT, NODE_TTL_MS, TOPICS,
};

/// Default peers returned by the rendezvous.
pub const DEFAULT_RENDEZVOUS_LIMIT: usize = 8;
/// Cell used for a seed pod's `peer_ref`.
const SEED_CELL: &str = "*";

#[derive(Debug, Clone)]
struct Node {
    account: AccountId,
    kind: NodeKind,
    cell: Option<String>,
    capabilities: Vec<String>,
    public_key: String,
    peer_ref: String,
    epoch: i64,
    expires_at_ms: i64,
}

/// The in-memory node directory.
pub struct NodeService {
    secret: String,
    clock: Arc<dyn Clock>,
    tokens: Arc<dyn TokenSource>,
    hasher: Arc<dyn Hasher>,
    nodes: Mutex<HashMap<String, Node>>,
}

impl NodeService {
    /// Build the directory with the HMAC secret used to derive `peer_ref`.
    #[must_use]
    pub fn new(
        secret: String,
        clock: Arc<dyn Clock>,
        tokens: Arc<dyn TokenSource>,
        hasher: Arc<dyn Hasher>,
    ) -> Self {
        Self {
            secret,
            clock,
            tokens,
            hasher,
            nodes: Mutex::new(HashMap::new()),
        }
    }

    /// Register a node and return its private id, `peer_ref` and expiry.
    ///
    /// # Errors
    /// Returns [`AuthError::InvalidRequest`] for a malformed registration.
    pub fn register(
        &self,
        account: AccountId,
        registration: NodeRegistration,
    ) -> Result<NodeResponse, AuthError> {
        registration.validate()?;
        let now = self.clock.now_ms();
        let epoch = epoch_start(now);
        let node_id = format!("nd_{}", self.tokens.hex(16));
        let cell = match registration.kind {
            NodeKind::Seed => Some(SEED_CELL.to_owned()),
            NodeKind::User => registration.cell.clone(),
        };
        let capabilities = match registration.kind {
            NodeKind::Seed => all_topics(),
            NodeKind::User => registration.capabilities.clone(),
        };
        let peer_ref = self.derive_peer_ref(&node_id, epoch, cell.as_deref().unwrap_or(SEED_CELL));
        let node = Node {
            account,
            kind: registration.kind,
            cell,
            capabilities,
            public_key: registration.public_key,
            peer_ref,
            epoch,
            expires_at_ms: now + NODE_TTL_MS,
        };
        let response = Self::response(&node_id, &node, now);
        self.lock().insert(node_id, node);
        Ok(response)
    }

    /// Extend a node's life and rotate `peer_ref` at a new epoch.
    ///
    /// # Errors
    /// Returns [`AuthError::NotFound`] for an unknown node and
    /// [`AuthError::Expired`] when the node already expired.
    pub fn heartbeat(&self, node_id: &str, account: &AccountId) -> Result<NodeResponse, AuthError> {
        let now = self.clock.now_ms();
        let mut guard = self.lock();
        let node = guard.get_mut(node_id).ok_or(AuthError::NotFound)?;
        if &node.account != account {
            return Err(AuthError::NotFound);
        }
        if now >= node.expires_at_ms {
            guard.remove(node_id);
            return Err(AuthError::Expired);
        }
        let epoch = epoch_start(now);
        if epoch != node.epoch {
            node.epoch = epoch;
            node.peer_ref =
                self.derive_peer_ref(node_id, epoch, node.cell.as_deref().unwrap_or(SEED_CELL));
        }
        node.expires_at_ms = now + NODE_TTL_MS;
        Ok(Self::response(node_id, node, now))
    }

    /// Update the cell, capabilities or public key (one key per epoch).
    ///
    /// # Errors
    /// Returns [`AuthError`] for an unknown/expired node or invalid input.
    pub fn update(
        &self,
        node_id: &str,
        account: &AccountId,
        cell: Option<String>,
        capabilities: Option<Vec<String>>,
        public_key: Option<String>,
    ) -> Result<NodeResponse, AuthError> {
        let now = self.clock.now_ms();
        let epoch = epoch_start(now);
        let mut guard = self.lock();
        let node = guard.get_mut(node_id).ok_or(AuthError::NotFound)?;
        if &node.account != account {
            return Err(AuthError::NotFound);
        }
        if now >= node.expires_at_ms {
            guard.remove(node_id);
            return Err(AuthError::Expired);
        }
        if let Some(cell) = cell {
            if node.kind == NodeKind::Seed {
                return Err(AuthError::InvalidRequest);
            }
            if !(5..=6).contains(&cell.len()) {
                return Err(AuthError::InvalidRequest);
            }
            node.cell = Some(cell);
            node.epoch = epoch;
            node.peer_ref =
                self.derive_peer_ref(node_id, epoch, node.cell.as_deref().unwrap_or(SEED_CELL));
        }
        if let Some(capabilities) = capabilities {
            if capabilities.is_empty()
                || capabilities
                    .iter()
                    .any(|capability| !TOPICS.contains(&capability.as_str()))
            {
                return Err(AuthError::InvalidRequest);
            }
            node.capabilities = capabilities;
        }
        if let Some(public_key) = public_key {
            if public_key.is_empty()
                || public_key.len() > 256
                || node.epoch == epoch && node.public_key == public_key
            {
                return Err(AuthError::InvalidRequest);
            }
            node.public_key = public_key;
        }
        Ok(Self::response(node_id, node, now))
    }

    /// Peers of one cell and topic, excluding the requesting node.
    ///
    /// # Errors
    /// Returns [`AuthError::InvalidRequest`] for a missing cell, unknown topic or
    /// out-of-range limit.
    pub fn rendezvous(
        &self,
        requesting: Option<&str>,
        cell: &str,
        topic: &str,
        limit: Option<usize>,
    ) -> Result<Rendezvous, AuthError> {
        if cell.is_empty() || !(5..=6).contains(&cell.len()) || !TOPICS.contains(&topic) {
            return Err(AuthError::InvalidRequest);
        }
        let limit = limit.unwrap_or(DEFAULT_RENDEZVOUS_LIMIT);
        if limit == 0 || limit > MAX_RENDEZVOUS_LIMIT {
            return Err(AuthError::InvalidRequest);
        }
        let now = self.clock.now_ms();
        let epoch = epoch_start(now);
        let mut guard = self.lock();
        guard.retain(|_, node| node.expires_at_ms > now);
        let mut peers = guard
            .iter()
            .filter(|(node_id, _node)| Some(node_id.as_str()) != requesting)
            .filter(|(_, node)| {
                node.capabilities
                    .iter()
                    .any(|capability| capability == topic)
            })
            .filter(|(_, node)| node.kind == NodeKind::Seed || node.cell.as_deref() == Some(cell))
            .map(|(_, node)| PeerView {
                peer_ref: node.peer_ref.clone(),
                public_key: node.public_key.clone(),
                capabilities: node.capabilities.clone(),
                seed: node.kind == NodeKind::Seed,
                expires_at_ms: node.expires_at_ms,
            })
            .collect::<Vec<_>>();
        peers.sort_by(|left, right| left.peer_ref.cmp(&right.peer_ref));
        peers.truncate(limit);
        Ok(Rendezvous {
            cell: cell.to_owned(),
            topic: topic.to_owned(),
            epoch,
            next_epoch_ms: epoch + EPOCH_MS,
            peers,
        })
    }

    fn derive_peer_ref(&self, node_id: &str, epoch: i64, cell: &str) -> String {
        let digest = self
            .hasher
            .hmac_sha256_hex(&self.secret, &format!("{node_id}|{epoch}|{cell}"));
        let short = digest.get(..32).unwrap_or(digest.as_str());
        format!("pr_{short}")
    }

    fn response(node_id: &str, node: &Node, _now: i64) -> NodeResponse {
        NodeResponse {
            node_id: node_id.to_owned(),
            kind: node.kind,
            coverage: match node.kind {
                NodeKind::Seed => "all".to_owned(),
                NodeKind::User => node.cell.clone().unwrap_or_default(),
            },
            peer_ref: node.peer_ref.clone(),
            epoch: node.epoch,
            expires_at_ms: node.expires_at_ms,
            heartbeat_s: HEARTBEAT_S,
            next_epoch_ms: node.epoch + EPOCH_MS,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Node>> {
        self.nodes
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::NodeService;
    use pekwaab_domain::auth::{AccountId, AuthError, Clock, Hasher, TokenSource};
    use pekwaab_domain::node::{NodeKind, NodeRegistration, EPOCH_MS};
    use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
    use std::sync::Arc;

    struct ManualClock(AtomicI64);
    impl Clock for ManualClock {
        fn now_ms(&self) -> i64 {
            self.0.load(Ordering::SeqCst)
        }
    }

    struct CounterTokens(AtomicUsize);
    impl TokenSource for CounterTokens {
        fn hex(&self, bytes: usize) -> String {
            let value = self.0.fetch_add(1, Ordering::SeqCst) + 1;
            format!("{value:0width$x}", width = bytes * 2)
        }
    }

    struct TestHasher;
    impl Hasher for TestHasher {
        fn sha256_hex(&self, input: &str) -> String {
            format!("{input:0<64}")
        }
        fn pkce_s256(&self, verifier: &str) -> String {
            verifier.to_owned()
        }
        fn hmac_sha256_hex(&self, key: &str, message: &str) -> String {
            let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
            for byte in format!("{key}:{message}").bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
            format!("{hash:016x}{hash:016x}")
        }
    }

    struct Fixture {
        service: NodeService,
        clock: Arc<ManualClock>,
    }

    fn fixture() -> Fixture {
        let clock = Arc::new(ManualClock(AtomicI64::new(1_000_000)));
        let service = NodeService::new(
            "secret".to_owned(),
            clock.clone(),
            Arc::new(CounterTokens(AtomicUsize::new(0))),
            Arc::new(TestHasher),
        );
        Fixture { service, clock }
    }

    fn user(cell: &str) -> NodeRegistration {
        NodeRegistration {
            kind: NodeKind::User,
            cell: Some(cell.to_owned()),
            prefer_ipv6: true,
            capabilities: vec!["hazard".to_owned()],
            public_key: "key".to_owned(),
        }
    }

    fn seed() -> NodeRegistration {
        NodeRegistration {
            kind: NodeKind::Seed,
            cell: None,
            prefer_ipv6: true,
            capabilities: vec!["hazard".to_owned()],
            public_key: "seed-key".to_owned(),
        }
    }

    fn account(name: &str) -> AccountId {
        AccountId::parse(name).unwrap()
    }

    #[test]
    fn registers_a_user_node() {
        let fixture = fixture();
        let node = fixture
            .service
            .register(account("acc-1"), user("6gkzw"))
            .unwrap();
        assert!(node.node_id.starts_with("nd_"));
        assert!(node.peer_ref.starts_with("pr_"));
        assert_eq!(node.coverage, "6gkzw");
        assert_eq!(node.heartbeat_s, 30);
        assert!(node.expires_at_ms > 1_000_000);
    }

    #[test]
    fn rejects_an_invalid_registration() {
        let fixture = fixture();
        let mut registration = user("abc");
        assert_eq!(
            fixture
                .service
                .register(account("acc-1"), registration.clone()),
            Err(AuthError::InvalidRequest)
        );
        registration.cell = Some("6gkzw".to_owned());
        registration.capabilities = vec!["unknown".to_owned()];
        assert_eq!(
            fixture.service.register(account("acc-1"), registration),
            Err(AuthError::InvalidRequest)
        );
    }

    #[test]
    fn heartbeat_extends_the_expiry() {
        let fixture = fixture();
        let node = fixture
            .service
            .register(account("acc-1"), user("6gkzw"))
            .unwrap();
        fixture.clock.0.fetch_add(60_000, Ordering::SeqCst);
        let renewed = fixture
            .service
            .heartbeat(&node.node_id, &account("acc-1"))
            .unwrap();
        assert!(renewed.expires_at_ms > node.expires_at_ms);
    }

    #[test]
    fn peer_ref_rotates_at_the_next_epoch() {
        let fixture = fixture();
        let node = fixture
            .service
            .register(account("acc-1"), user("6gkzw"))
            .unwrap();
        for _ in 0..EPOCH_MS / 60_000 {
            fixture.clock.0.fetch_add(60_000, Ordering::SeqCst);
            fixture
                .service
                .heartbeat(&node.node_id, &account("acc-1"))
                .unwrap();
        }
        let rotated = fixture
            .service
            .heartbeat(&node.node_id, &account("acc-1"))
            .unwrap();
        assert_ne!(rotated.peer_ref, node.peer_ref);
        assert_eq!(rotated.epoch, node.epoch + EPOCH_MS);
    }

    #[test]
    fn rendezvous_matches_cell_topic_and_seeds() {
        let fixture = fixture();
        let alice = fixture
            .service
            .register(account("acc-1"), user("6gkzw"))
            .unwrap();
        fixture
            .service
            .register(account("acc-2"), user("6gkzw"))
            .unwrap();
        fixture
            .service
            .register(account("acc-3"), user("6gkt0"))
            .unwrap();
        let seed = fixture.service.register(account("svc"), seed()).unwrap();

        let view = fixture
            .service
            .rendezvous(Some(&alice.node_id), "6gkzw", "hazard", None)
            .unwrap();
        assert_eq!(view.peers.len(), 2);
        assert!(view.peers.iter().any(|peer| peer.seed));
        assert!(view.peers.iter().any(|peer| peer.peer_ref == seed.peer_ref));
        assert!(!view
            .peers
            .iter()
            .any(|peer| peer.peer_ref == alice.peer_ref));
        assert!(view.peers.iter().all(|peer| peer
            .capabilities
            .iter()
            .any(|capability| capability == "hazard")));
        assert_eq!(view.next_epoch_ms, view.epoch + EPOCH_MS);
    }

    #[test]
    fn rendezvous_respects_the_limit_and_rejects_bad_input() {
        let fixture = fixture();
        for index in 0..4 {
            fixture
                .service
                .register(account(&format!("acc-{index}")), user("6gkzw"))
                .unwrap();
        }
        let view = fixture
            .service
            .rendezvous(None, "6gkzw", "hazard", Some(2))
            .unwrap();
        assert_eq!(view.peers.len(), 2);
        assert_eq!(
            fixture.service.rendezvous(None, "", "hazard", None),
            Err(AuthError::InvalidRequest)
        );
        assert_eq!(
            fixture.service.rendezvous(None, "6gkzw", "unknown", None),
            Err(AuthError::InvalidRequest)
        );
        assert_eq!(
            fixture.service.rendezvous(None, "6gkzw", "hazard", Some(0)),
            Err(AuthError::InvalidRequest)
        );
    }

    #[test]
    fn expired_nodes_disappear_from_the_rendezvous() {
        let fixture = fixture();
        fixture
            .service
            .register(account("acc-1"), user("6gkzw"))
            .unwrap();
        fixture.clock.0.fetch_add(121_000, Ordering::SeqCst);
        let view = fixture
            .service
            .rendezvous(None, "6gkzw", "hazard", None)
            .unwrap();
        assert!(view.peers.is_empty());
    }
}

// ---------------------------------------------------------------------------
// HTTP surface
// ---------------------------------------------------------------------------

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::Router;
use pekwaab_domain::node::{IceServer, TurnBroker};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::auth::token_from;

/// Resolves a session token to its account (implemented by the auth service).
pub trait SessionLookup: Send + Sync {
    /// Account behind a valid session token.
    ///
    /// # Errors
    /// Returns [`AuthError`] when the token is unknown or expired.
    fn account(&self, token: &str) -> Result<AccountId, AuthError>;
}

/// STUN server advertised to clients.
pub const STUN_URL: &str = "stun:stun.cloudflare.com:3478";
/// TURN credential lifetime requested from the broker.
pub const TURN_TTL_S: u64 = 600;
/// Minimum interval between TURN requests per node.
pub const TURN_RATE_LIMIT_MS: i64 = 5 * 60 * 1000;

struct TurnCache {
    servers: Vec<IceServer>,
    expires_at_ms: i64,
    last_request: HashMap<String, i64>,
}

/// Shared state of the P2P routes.
#[derive(Clone)]
pub struct P2pState {
    /// Node directory.
    pub nodes: Arc<NodeService>,
    /// Session lookup.
    pub sessions: Arc<dyn SessionLookup>,
    /// TURN credential broker.
    pub turn: Arc<dyn TurnBroker>,
    /// Clock for TURN cache and rate limit.
    pub clock: Arc<dyn Clock>,
    /// Public signaling URL.
    pub signal_url: String,
    /// TURN endpoint path.
    pub turn_url: String,
    /// Connected signaling sockets.
    pub hub: Arc<SignalHub>,
    cache: Arc<Mutex<TurnCache>>,
}

impl P2pState {
    /// Build the route state.
    #[must_use]
    pub fn new(
        nodes: Arc<NodeService>,
        sessions: Arc<dyn SessionLookup>,
        turn: Arc<dyn TurnBroker>,
        clock: Arc<dyn Clock>,
        signal_url: String,
        turn_url: String,
    ) -> Self {
        Self {
            nodes,
            sessions,
            turn,
            clock,
            signal_url,
            turn_url,
            hub: Arc::new(SignalHub::default()),
            cache: Arc::new(Mutex::new(TurnCache {
                servers: Vec::new(),
                expires_at_ms: 0,
                last_request: HashMap::new(),
            })),
        }
    }
}

/// Build the node, rendezvous and TURN routes.
pub fn router(state: P2pState) -> Router {
    Router::new()
        .route("/v1/nodes", post(create_node))
        .route("/v1/nodes/{node_id}", patch(update_node))
        .route("/v1/nodes/{node_id}/heartbeat", post(heartbeat))
        .route("/v1/rendezvous", get(rendezvous))
        .route("/v1/turn", post(turn))
        .route("/v1/signal", get(signal))
        .with_state(state)
}

#[derive(Deserialize)]
struct CreateNodeRequest {
    kind: String,
    cell: Option<String>,
    #[serde(default)]
    prefer_ipv6: bool,
    capabilities: Vec<String>,
    public_key: String,
}

#[derive(Deserialize)]
struct UpdateNodeRequest {
    cell: Option<String>,
    capabilities: Option<Vec<String>>,
    public_key: Option<String>,
}

#[derive(Deserialize)]
struct RendezvousQuery {
    cell: String,
    topic: String,
    limit: Option<usize>,
}

#[derive(Deserialize)]
struct TurnRequest {
    #[serde(default = "default_ttl")]
    ttl_s: u64,
}

fn default_ttl() -> u64 {
    TURN_TTL_S
}

fn account(state: &P2pState, headers: &HeaderMap) -> Result<AccountId, AuthError> {
    let token = token_from(headers).ok_or(AuthError::NotFound)?;
    state.sessions.account(&token)
}

fn node_response(state: &P2pState, node: NodeResponse) -> Value {
    json!({
        "node_id": node.node_id,
        "kind": node.kind.as_str(),
        "coverage": node.coverage,
        "peer_ref": node.peer_ref,
        "epoch": node.epoch,
        "expires_at_ms": node.expires_at_ms,
        "heartbeat_s": node.heartbeat_s,
        "next_epoch_ms": node.next_epoch_ms,
        "rendezvous_url": "/v1/rendezvous",
        "signal_url": state.signal_url,
        "turn_url": state.turn_url,
        "ice_policy": "all",
        "ip_family_policy": "ipv6-first",
        "ice_servers": [ { "urls": [STUN_URL] } ],
    })
}

async fn create_node(
    State(state): State<P2pState>,
    headers: HeaderMap,
    axum::Json(request): axum::Json<CreateNodeRequest>,
) -> Response {
    let Ok(account) = account(&state, &headers) else {
        return unauthorized();
    };
    let Ok(kind) = NodeKind::parse(&request.kind) else {
        return validation();
    };
    let registration = NodeRegistration {
        kind,
        cell: request.cell,
        prefer_ipv6: request.prefer_ipv6,
        capabilities: request.capabilities,
        public_key: request.public_key,
    };
    match state.nodes.register(account, registration) {
        Ok(node) => (StatusCode::CREATED, axum::Json(node_response(&state, node))).into_response(),
        Err(_) => validation(),
    }
}

async fn update_node(
    State(state): State<P2pState>,
    Path(node_id): Path<String>,
    headers: HeaderMap,
    axum::Json(request): axum::Json<UpdateNodeRequest>,
) -> Response {
    let Ok(account) = account(&state, &headers) else {
        return unauthorized();
    };
    match state.nodes.update(
        &node_id,
        &account,
        request.cell,
        request.capabilities,
        request.public_key,
    ) {
        Ok(node) => axum::Json(node_response(&state, node)).into_response(),
        Err(AuthError::Expired | AuthError::NotFound) => not_found(),
        Err(_) => validation(),
    }
}

async fn heartbeat(
    State(state): State<P2pState>,
    Path(node_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Ok(account) = account(&state, &headers) else {
        return unauthorized();
    };
    match state.nodes.heartbeat(&node_id, &account) {
        Ok(node) => axum::Json(node_response(&state, node)).into_response(),
        Err(AuthError::Expired | AuthError::NotFound) => not_found(),
        Err(_) => validation(),
    }
}

async fn rendezvous(
    State(state): State<P2pState>,
    headers: HeaderMap,
    Query(query): Query<RendezvousQuery>,
) -> Response {
    let Ok(account) = account(&state, &headers) else {
        return unauthorized();
    };
    let _ = account;
    let node_id = headers
        .get("x-node-id")
        .and_then(|value| value.to_str().ok())
        .map(std::string::ToString::to_string);
    match state
        .nodes
        .rendezvous(node_id.as_deref(), &query.cell, &query.topic, query.limit)
    {
        Ok(view) => {
            let peers = view
                .peers
                .into_iter()
                .map(|peer| {
                    json!({
                        "peer_ref": peer.peer_ref,
                        "public_key": peer.public_key,
                        "capabilities": peer.capabilities,
                        "seed": peer.seed,
                        "expires_at_ms": peer.expires_at_ms,
                    })
                })
                .collect::<Vec<_>>();
            axum::Json(json!({
                "cell": view.cell,
                "topic": view.topic,
                "epoch": view.epoch,
                "next_epoch_ms": view.next_epoch_ms,
                "peers": peers,
            }))
            .into_response()
        }
        Err(_) => validation(),
    }
}

async fn turn(
    State(state): State<P2pState>,
    headers: HeaderMap,
    axum::Json(request): axum::Json<TurnRequest>,
) -> Response {
    let Ok(account) = account(&state, &headers) else {
        return unauthorized();
    };
    let _ = account;
    let Some(node_id) = headers
        .get("x-node-id")
        .and_then(|value| value.to_str().ok())
        .map(std::string::ToString::to_string)
    else {
        return validation();
    };
    let ttl = request.ttl_s.clamp(60, 3600);
    let now = state.clock.now_ms();
    {
        let mut cache = state
            .cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(last) = cache.last_request.get(&node_id) {
            if now - last < TURN_RATE_LIMIT_MS {
                return (
                    StatusCode::TOO_MANY_REQUESTS,
                    axum::Json(json!({"error": "rate_limited"})),
                )
                    .into_response();
            }
        }
        if now < cache.expires_at_ms && !cache.servers.is_empty() {
            cache.last_request.insert(node_id, now);
            let servers = cache.servers.clone();
            return axum::Json(json!({ "ttl_s": ttl, "ice_servers": servers_json(&servers) }))
                .into_response();
        }
    }
    match state.turn.ice_servers(ttl).await {
        Ok(servers) => {
            let mut cache = state
                .cache
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            cache.servers.clone_from(&servers);
            cache.expires_at_ms = now + i64::try_from(ttl).unwrap_or(600).saturating_sub(60) * 1000;
            cache.last_request.insert(node_id, now);
            axum::Json(json!({ "ttl_s": ttl, "ice_servers": servers_json(&servers) }))
                .into_response()
        }
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            axum::Json(json!({"error": "turn_unavailable"})),
        )
            .into_response(),
    }
}

fn servers_json(servers: &[IceServer]) -> Vec<Value> {
    servers
        .iter()
        .map(|server| {
            let mut value = json!({ "urls": server.urls });
            if let Some(username) = &server.username {
                value["username"] = json!(username);
            }
            if let Some(credential) = &server.credential {
                value["credential"] = json!(credential);
            }
            value
        })
        .collect()
}

fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        axum::Json(json!({"error": "unauthorized"})),
    )
        .into_response()
}

fn not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        axum::Json(json!({"error": "not_found"})),
    )
        .into_response()
}

fn validation() -> Response {
    (
        StatusCode::BAD_REQUEST,
        axum::Json(json!({"error": "validation_failed"})),
    )
        .into_response()
}

#[cfg(test)]
mod route_tests {
    use super::{router, NodeService, P2pState, SessionLookup};
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use pekwaab_domain::auth::{AccountId, AuthError, Clock, Hasher, TokenSource};
    use pekwaab_domain::node::{IceServer, TurnBroker};
    use pekwaab_domain::seed::BoxFuture;
    use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
    use std::sync::Arc;
    use tower::ServiceExt;

    struct ManualClock(AtomicI64);
    impl Clock for ManualClock {
        fn now_ms(&self) -> i64 {
            self.0.load(Ordering::SeqCst)
        }
    }

    struct CounterTokens(AtomicUsize);
    impl TokenSource for CounterTokens {
        fn hex(&self, bytes: usize) -> String {
            let value = self.0.fetch_add(1, Ordering::SeqCst) + 1;
            format!("{value:0width$x}", width = bytes * 2)
        }
    }

    struct TestHasher;
    impl Hasher for TestHasher {
        fn sha256_hex(&self, input: &str) -> String {
            format!("{input:0<64}")
        }
        fn pkce_s256(&self, verifier: &str) -> String {
            verifier.to_owned()
        }
        fn hmac_sha256_hex(&self, key: &str, message: &str) -> String {
            let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
            for byte in format!("{key}:{message}").bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
            format!("{hash:016x}{hash:016x}")
        }
    }

    struct AllowSessions;
    impl SessionLookup for AllowSessions {
        fn account(&self, _token: &str) -> Result<AccountId, AuthError> {
            AccountId::parse("acc-1")
        }
    }

    struct FakeTurn;
    impl TurnBroker for FakeTurn {
        fn ice_servers<'a>(
            &'a self,
            _ttl_s: u64,
        ) -> BoxFuture<'a, Result<Vec<IceServer>, AuthError>> {
            Box::pin(async move {
                Ok(vec![IceServer {
                    urls: vec!["turn:turn.example.test:3478".to_owned()],
                    username: Some("user".to_owned()),
                    credential: Some("secret".to_owned()),
                }])
            })
        }
    }

    fn app() -> (axum::Router, Arc<ManualClock>) {
        let clock = Arc::new(ManualClock(AtomicI64::new(1_000_000)));
        let nodes = Arc::new(NodeService::new(
            "secret".to_owned(),
            clock.clone(),
            Arc::new(CounterTokens(AtomicUsize::new(0))),
            Arc::new(TestHasher),
        ));
        let state = P2pState::new(
            nodes,
            Arc::new(AllowSessions),
            Arc::new(FakeTurn),
            clock.clone(),
            "wss://api.example.test/v1/signal".to_owned(),
            "/v1/turn".to_owned(),
        );
        (router(state), clock)
    }

    async fn body_json(response: axum::response::Response) -> serde_json::Value {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn registers_a_node_over_http() {
        let (app, _clock) = app();
        let response = app
            .oneshot(
                Request::post("/v1/nodes")
                    .header("authorization", "Bearer token")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "kind": "user",
                            "cell": "6gkzw",
                            "prefer_ipv6": true,
                            "capabilities": ["hazard"],
                            "public_key": "key"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
        let body = body_json(response).await;
        assert!(body["node_id"].as_str().unwrap().starts_with("nd_"));
        assert!(body["peer_ref"].as_str().unwrap().starts_with("pr_"));
        assert_eq!(body["ip_family_policy"], "ipv6-first");
        assert_eq!(body["signal_url"], "wss://api.example.test/v1/signal");
    }

    #[tokio::test]
    async fn rendezvous_requires_a_session() {
        let (app, _clock) = app();
        let response = app
            .oneshot(
                Request::get("/v1/rendezvous?cell=6gkzw&topic=hazard")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn turn_caches_and_rate_limits() {
        let (app, clock) = app();
        let turn_request = || {
            Request::post("/v1/turn")
                .header("authorization", "Bearer token")
                .header("x-node-id", "nd_1")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::json!({ "ttl_s": 600 }).to_string()))
                .unwrap()
        };
        let first = app.clone().oneshot(turn_request()).await.unwrap();
        assert_eq!(first.status(), StatusCode::OK);
        let body = body_json(first).await;
        assert_eq!(body["ice_servers"][0]["username"], "user");

        let second = app.clone().oneshot(turn_request()).await.unwrap();
        assert_eq!(second.status(), StatusCode::TOO_MANY_REQUESTS);

        clock.0.fetch_add(5 * 60 * 1000 + 1, Ordering::SeqCst);
        let third = app.oneshot(turn_request()).await.unwrap();
        assert_eq!(third.status(), StatusCode::OK);
    }
}

// ---------------------------------------------------------------------------
// Signaling (WebSocket)
// ---------------------------------------------------------------------------

/// Connected signaling sockets, keyed by private `node_id`.
#[derive(Default)]
pub struct SignalHub {
    sockets: Mutex<HashMap<String, tokio::sync::mpsc::UnboundedSender<String>>>,
}

impl SignalHub {
    /// Register a node's outgoing channel.
    pub fn register(&self, node_id: String, sender: tokio::sync::mpsc::UnboundedSender<String>) {
        self.lock().insert(node_id, sender);
    }

    /// Remove a node's outgoing channel.
    pub fn unregister(&self, node_id: &str) {
        self.lock().remove(node_id);
    }

    /// Deliver a message to a connected node; returns whether it was connected.
    pub fn send(&self, node_id: &str, message: String) -> bool {
        self.lock()
            .get(node_id)
            .is_some_and(|sender| sender.send(message).is_ok())
    }

    fn lock(
        &self,
    ) -> std::sync::MutexGuard<'_, HashMap<String, tokio::sync::mpsc::UnboundedSender<String>>>
    {
        self.sockets
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl NodeService {
    /// Private node id owning a current `peer_ref`.
    #[must_use]
    pub fn node_id_for_peer_ref(&self, peer_ref: &str) -> Option<String> {
        self.lock()
            .iter()
            .find(|(_, node)| node.peer_ref == peer_ref)
            .map(|(node_id, _)| node_id.clone())
    }

    /// Current `peer_ref` of a node.
    #[must_use]
    pub fn peer_ref_of(&self, node_id: &str) -> Option<String> {
        self.lock().get(node_id).map(|node| node.peer_ref.clone())
    }

    /// Whether the node belongs to the account.
    #[must_use]
    pub fn owns(&self, node_id: &str, account: &AccountId) -> bool {
        self.lock()
            .get(node_id)
            .is_some_and(|node| &node.account == account)
    }
}

#[derive(Deserialize)]
struct SignalQuery {
    node_id: String,
}

async fn signal(
    State(state): State<P2pState>,
    headers: HeaderMap,
    Query(query): Query<SignalQuery>,
    ws: axum::extract::ws::WebSocketUpgrade,
) -> Response {
    let Ok(account) = account(&state, &headers) else {
        return unauthorized();
    };
    if !state.nodes.owns(&query.node_id, &account) {
        return unauthorized();
    }
    ws.on_upgrade(move |socket| signal_socket(socket, state, query.node_id))
}

async fn signal_socket(socket: axum::extract::ws::WebSocket, state: P2pState, node_id: String) {
    use futures_util::{SinkExt, StreamExt};

    let (mut sink, mut stream) = socket.split();
    let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel::<String>();
    state.hub.register(node_id.clone(), sender);

    loop {
        tokio::select! {
            outgoing = receiver.recv() => {
                let Some(outgoing) = outgoing else { break };
                if sink
                    .send(axum::extract::ws::Message::Text(outgoing.into()))
                    .await
                    .is_err()
                {
                    break;
                }
            }
            incoming = stream.next() => {
                let Some(Ok(message)) = incoming else { break };
                let axum::extract::ws::Message::Text(text) = message else { continue };
                let Ok(value) = serde_json::from_str::<Value>(&text) else { continue };
                let Some(to) = value.get("to").and_then(Value::as_str) else { continue };
                let Some(target) = state.nodes.node_id_for_peer_ref(to) else {
                    let error = json!({ "error": "peer_offline" }).to_string();
                    let _ = sink.send(axum::extract::ws::Message::Text(error.into())).await;
                    continue;
                };
                let from = state.nodes.peer_ref_of(&node_id).unwrap_or_default();
                let forwarded = json!({
                    "from": from,
                    "kind": value.get("kind"),
                    "payload": value.get("payload"),
                })
                .to_string();
                state.hub.send(&target, forwarded);
            }
        }
    }

    state.hub.unregister(&node_id);
}

#[cfg(test)]
mod signal_tests {
    use super::{router, NodeService, P2pState, SessionLookup, SignalHub};
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use pekwaab_domain::auth::{AccountId, AuthError, Clock, Hasher, TokenSource};
    use pekwaab_domain::node::{IceServer, NodeKind, NodeRegistration, TurnBroker};
    use pekwaab_domain::seed::BoxFuture;
    use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
    use std::sync::Arc;
    use tower::ServiceExt;

    struct ManualClock(AtomicI64);
    impl Clock for ManualClock {
        fn now_ms(&self) -> i64 {
            self.0.load(Ordering::SeqCst)
        }
    }

    struct CounterTokens(AtomicUsize);
    impl TokenSource for CounterTokens {
        fn hex(&self, bytes: usize) -> String {
            let value = self.0.fetch_add(1, Ordering::SeqCst) + 1;
            format!("{value:0width$x}", width = bytes * 2)
        }
    }

    struct TestHasher;
    impl Hasher for TestHasher {
        fn sha256_hex(&self, input: &str) -> String {
            format!("{input:0<64}")
        }
        fn pkce_s256(&self, verifier: &str) -> String {
            verifier.to_owned()
        }
        fn hmac_sha256_hex(&self, key: &str, message: &str) -> String {
            let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
            for byte in format!("{key}:{message}").bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
            format!("{hash:016x}{hash:016x}")
        }
    }

    struct AllowSessions;
    impl SessionLookup for AllowSessions {
        fn account(&self, _token: &str) -> Result<AccountId, AuthError> {
            AccountId::parse("acc-1")
        }
    }

    struct FakeTurn;
    impl TurnBroker for FakeTurn {
        fn ice_servers<'a>(
            &'a self,
            _ttl_s: u64,
        ) -> BoxFuture<'a, Result<Vec<IceServer>, AuthError>> {
            Box::pin(async move { Ok(Vec::new()) })
        }
    }

    fn app() -> axum::Router {
        let clock = Arc::new(ManualClock(AtomicI64::new(1_000_000)));
        let nodes = Arc::new(NodeService::new(
            "secret".to_owned(),
            clock.clone(),
            Arc::new(CounterTokens(AtomicUsize::new(0))),
            Arc::new(TestHasher),
        ));
        let state = P2pState::new(
            nodes,
            Arc::new(AllowSessions),
            Arc::new(FakeTurn),
            clock,
            "wss://api.example.test/v1/signal".to_owned(),
            "/v1/turn".to_owned(),
        );
        router(state)
    }

    #[tokio::test]
    async fn two_clients_exchange_messages_through_the_hub() {
        let hub = SignalHub::default();
        let (alice_tx, mut alice_rx) = tokio::sync::mpsc::unbounded_channel();
        let (bob_tx, mut bob_rx) = tokio::sync::mpsc::unbounded_channel();
        hub.register("nd_alice".to_owned(), alice_tx);
        hub.register("nd_bob".to_owned(), bob_tx);

        assert!(hub.send("nd_bob", r#"{"from":"pr_a","kind":"offer"}"#.to_owned()));
        assert!(bob_rx.recv().await.unwrap().contains("offer"));

        assert!(hub.send("nd_alice", r#"{"from":"pr_b","kind":"answer"}"#.to_owned()));
        assert!(alice_rx.recv().await.unwrap().contains("answer"));

        hub.unregister("nd_bob");
        assert!(!hub.send("nd_bob", "late".to_owned()));
    }

    async fn connect_ws(addr: std::net::SocketAddr, node_id: &str) -> tokio::net::TcpStream {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        // RFC 6455 sample key; the server only hashes it.
        let request = format!(
            "GET /v1/signal?node_id={node_id} HTTP/1.1\r\nHost: {addr}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\nAuthorization: Bearer token\r\n\r\n"
        );
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut headers = Vec::new();
        let mut byte = [0_u8; 1];
        while !headers.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).await.unwrap();
            headers.push(byte[0]);
        }
        let head = String::from_utf8_lossy(&headers);
        assert!(
            head.starts_with("HTTP/1.1 101"),
            "unexpected response: {head}"
        );
        stream
    }

    async fn send_text(stream: &mut tokio::net::TcpStream, text: &str) {
        use tokio::io::AsyncWriteExt;
        let payload = text.as_bytes();
        let mask = [1_u8, 2, 3, 4];
        let mut frame = vec![0x81];
        assert!(payload.len() < 126);
        frame.push(0x80 | payload.len() as u8);
        frame.extend_from_slice(&mask);
        frame.extend(
            payload
                .iter()
                .enumerate()
                .map(|(index, byte)| byte ^ mask[index % 4]),
        );
        stream.write_all(&frame).await.unwrap();
    }

    async fn read_text(stream: &mut tokio::net::TcpStream) -> serde_json::Value {
        use tokio::io::AsyncReadExt;
        let mut header = [0_u8; 2];
        stream.read_exact(&mut header).await.unwrap();
        assert_eq!(header[0] & 0x80, 0x80, "expected a final frame");
        assert_eq!(header[1] & 0x80, 0, "server frames are not masked");
        let mut length = usize::from(header[1] & 0x7f);
        if length == 126 {
            let mut extended = [0_u8; 2];
            stream.read_exact(&mut extended).await.unwrap();
            length = usize::from(u16::from_be_bytes(extended));
        }
        let mut payload = vec![0_u8; length];
        stream.read_exact(&mut payload).await.unwrap();
        serde_json::from_slice(&payload).unwrap()
    }

    #[tokio::test]
    async fn two_clients_complete_a_signaling_session() {
        let clock = Arc::new(ManualClock(AtomicI64::new(1_000_000)));
        let nodes = Arc::new(NodeService::new(
            "secret".to_owned(),
            clock.clone(),
            Arc::new(CounterTokens(AtomicUsize::new(0))),
            Arc::new(TestHasher),
        ));
        let account = AccountId::parse("acc-1").unwrap();
        let alice = nodes
            .register(
                account.clone(),
                NodeRegistration {
                    kind: NodeKind::User,
                    cell: Some("6gkzw".to_owned()),
                    prefer_ipv6: true,
                    capabilities: vec!["hazard".to_owned()],
                    public_key: "a".to_owned(),
                },
            )
            .unwrap();
        let bob = nodes
            .register(
                account.clone(),
                NodeRegistration {
                    kind: NodeKind::User,
                    cell: Some("6gkzw".to_owned()),
                    prefer_ipv6: true,
                    capabilities: vec!["hazard".to_owned()],
                    public_key: "b".to_owned(),
                },
            )
            .unwrap();
        let state = P2pState::new(
            nodes,
            Arc::new(AllowSessions),
            Arc::new(FakeTurn),
            clock,
            "wss://api.example.test/v1/signal".to_owned(),
            "/v1/turn".to_owned(),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, router(state)).await.unwrap();
        });

        let mut client_a = connect_ws(address, &alice.node_id).await;
        let mut client_b = connect_ws(address, &bob.node_id).await;

        send_text(
            &mut client_a,
            &serde_json::json!({
                "to": bob.peer_ref,
                "kind": "offer",
                "payload": { "sdp": "v=0" }
            })
            .to_string(),
        )
        .await;
        let offer = read_text(&mut client_b).await;
        assert_eq!(offer["kind"], "offer");
        assert_eq!(offer["from"], alice.peer_ref);
        assert_eq!(offer["payload"]["sdp"], "v=0");

        send_text(
            &mut client_b,
            &serde_json::json!({
                "to": alice.peer_ref,
                "kind": "answer",
                "payload": { "sdp": "v=0-answer" }
            })
            .to_string(),
        )
        .await;
        let answer = read_text(&mut client_a).await;
        assert_eq!(answer["kind"], "answer");
        assert_eq!(answer["from"], bob.peer_ref);
    }

    #[tokio::test]
    async fn signal_route_rejects_a_plain_request() {
        // A real client upgrades to WebSocket; without the upgrade header the
        // extractor refuses before the handler runs.
        let response = app()
            .oneshot(
                Request::get("/v1/signal?node_id=nd_1")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}
