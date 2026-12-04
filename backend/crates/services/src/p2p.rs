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
