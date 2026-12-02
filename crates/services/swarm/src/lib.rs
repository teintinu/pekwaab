//! Peer swarm signaling (port 8089).
//!
//! Vehicles in the same geohash cell meet here only to exchange WebRTC offers/answers and ICE
//! candidates. Hazards, traffic and presence then travel directly over DataChannels; this service
//! never sees them and keeps no history.
//!
//! Cells are dynamic: a room that reaches `SPLIT_AT` peers is split into four children (geohash
//! precision + 1), so a dense city ends up with many small swarms and an empty highway keeps one
//! large swarm. The decision itself lives in `pekwaab-domain` (`AdaptiveSwarmRegion`).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State as AxumState};
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use pekwaab_domain::entities::{cell_at, encode, MAX_GEOHASH_PRECISION, MIN_GEOHASH_PRECISION};
use pekwaab_domain::use_cases::SPLIT_AT;
use pekwaab_http::health;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::{mpsc, Mutex};

type Sender = mpsc::UnboundedSender<String>;

#[derive(Debug, Clone)]
struct Peer {
    lat: f64,
    lon: f64,
    cell: String,
    tx: Sender,
}

/// In-memory room registry. One process owns it; rooms are ephemeral by design.
#[derive(Default)]
pub struct Hub {
    peers: HashMap<String, Peer>,
}

impl Hub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn peer_count(&self) -> usize {
        self.peers.len()
    }

    fn peers_in(&self, cell: &str) -> Vec<String> {
        let mut peers: Vec<String> = self
            .peers
            .iter()
            .filter(|(_, peer)| peer.cell == cell)
            .map(|(id, _)| id.clone())
            .collect();
        peers.sort();
        peers
    }

    /// Assigns the finest cell below the split threshold for this position.
    fn assign(&self, lat: f64, lon: f64) -> (String, u8) {
        let mut precision = MIN_GEOHASH_PRECISION;
        loop {
            let hash = encode(lat, lon, precision).unwrap_or_default();
            let occupied = self.peers_in(&hash).len();
            if precision < MAX_GEOHASH_PRECISION && occupied >= SPLIT_AT as usize {
                precision += 1;
                continue;
            }
            return (hash, precision);
        }
    }

    /// Registers a peer and returns the JSON messages to deliver (target id, text).
    pub fn join(&mut self, peer_id: &str, lat: f64, lon: f64, tx: Sender) {
        let (cell, precision) = self.assign(lat, lon);
        self.peers.insert(
            peer_id.to_string(),
            Peer {
                lat,
                lon,
                cell: cell.clone(),
                tx,
            },
        );
        let mut messages = Vec::new();
        let peers = self.peers_in(&cell);
        let welcome = json!({
          "type": "welcome",
          "peer_id": peer_id,
          "cell": cell,
          "precision": precision,
          "peers": peers.iter().filter(|id| id.as_str() != peer_id).collect::<Vec<_>>(),
        });
        messages.push((peer_id.to_string(), welcome.to_string()));
        for other in peers.iter().filter(|id| id.as_str() != peer_id) {
            messages.push((
                other.clone(),
                json!({ "type": "peer_joined", "peer_id": peer_id, "cell": cell }).to_string(),
            ));
        }
        messages.extend(self.split_if_crowded(&cell));
        self.dispatch(messages);
    }

    fn dispatch(&self, messages: Vec<(String, String)>) {
        for (target, message) in messages {
            if let Some(peer) = self.peers.get(&target) {
                let _ = peer.tx.send(message);
            }
        }
    }

    /// Splits a cell that reached the threshold, moving every member to a child cell.
    fn split_if_crowded(&mut self, cell: &str) -> Vec<(String, String)> {
        let precision = cell.len() as u8;
        if precision >= MAX_GEOHASH_PRECISION {
            return Vec::new();
        }
        let members = self.peers_in(cell);
        if members.len() < SPLIT_AT as usize {
            return Vec::new();
        }
        let mut by_child: HashMap<String, Vec<String>> = HashMap::new();
        for id in &members {
            if let Some(peer) = self.peers.get_mut(id) {
                let child = encode(peer.lat, peer.lon, precision + 1).unwrap_or_default();
                peer.cell = child.clone();
                by_child.entry(child).or_default().push(id.clone());
            }
        }
        let mut messages = Vec::new();
        for (child, child_peers) in by_child {
            for id in &child_peers {
                messages.push((
                    id.clone(),
                    json!({
                      "type": "cell",
                      "cell": child,
                      "precision": precision + 1,
                      "peers": child_peers.iter().filter(|other| *other != id).collect::<Vec<_>>(),
                    })
                    .to_string(),
                ));
            }
        }
        messages
    }

    /// Removes a peer and tells its room.
    pub fn leave(&mut self, peer_id: &str) {
        let Some(peer) = self.peers.remove(peer_id) else {
            return;
        };
        let messages: Vec<(String, String)> = self
            .peers_in(&peer.cell)
            .into_iter()
            .map(|id| {
                (
                    id,
                    json!({ "type": "peer_left", "peer_id": peer_id }).to_string(),
                )
            })
            .collect();
        self.dispatch(messages);
    }

    pub fn relay(&self, from: &str, to: &str, payload: Value) -> Result<(), &'static str> {
        let Some(target) = self.peers.get(to) else {
            return Err("unknown peer");
        };
        target
            .tx
            .send(json!({ "type": "signal", "from": from, "payload": payload }).to_string())
            .map_err(|_| "peer disconnected")
    }

    /// Current cell for a peer (used by tests and diagnostics).
    pub fn cell_of(&self, peer_id: &str) -> Option<(String, u8)> {
        self.peers
            .get(peer_id)
            .map(|peer| (peer.cell.clone(), peer.cell.len() as u8))
    }
}

#[derive(Clone)]
pub struct State {
    pub hub: Arc<Mutex<Hub>>,
}

impl State {
    pub fn new() -> Self {
        Self {
            hub: Arc::new(Mutex::new(Hub::new())),
        }
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

pub fn router(state: State) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/swarm/ws", get(ws))
        .with_state(state)
}

#[derive(Debug, Deserialize)]
struct JoinQuery {
    lat: f64,
    lon: f64,
    #[serde(default)]
    peer_id: Option<String>,
}

async fn ws(
    AxumState(state): AxumState<State>,
    Query(query): Query<JoinQuery>,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade.on_upgrade(move |socket| handle(socket, state, query))
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

async fn handle(socket: WebSocket, state: State, query: JoinQuery) {
    let peer_id = query
        .peer_id
        .filter(|id| !id.trim().is_empty() && id.len() <= 64)
        .unwrap_or_else(|| format!("peer-{}", now_ms()));
    if cell_at(query.lat, query.lon, MIN_GEOHASH_PRECISION).is_err() {
        return;
    }
    let (mut sink, mut stream) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();

    {
        let mut hub = state.hub.lock().await;
        hub.join(&peer_id, query.lat, query.lon, tx);
    }

    loop {
        tokio::select! {
          outgoing = rx.recv() => {
            match outgoing {
              Some(text) => {
                if sink.send(Message::Text(text.into())).await.is_err() { break; }
              }
              None => break,
            }
          }
          incoming = stream.next() => {
            match incoming {
              Some(Ok(Message::Text(text))) => {
                if handle_client_message(&state, &peer_id, &text).await.is_err() { break; }
              }
              Some(Ok(Message::Close(_))) | None => break,
              Some(Err(_)) => break,
              _ => {}
            }
          }
        }
    }

    {
        let mut hub = state.hub.lock().await;
        hub.leave(&peer_id);
    }
}

async fn handle_client_message(state: &State, from: &str, text: &str) -> Result<(), ()> {
    let value: Value = serde_json::from_str(text).map_err(|_| ())?;
    match value.get("type").and_then(Value::as_str) {
        Some("signal") => {
            let to = value.get("to").and_then(Value::as_str).ok_or(())?;
            let payload = value.get("payload").cloned().unwrap_or(Value::Null);
            let hub = state.hub.lock().await;
            hub.relay(from, to, payload).map_err(|_| ())
        }
        Some("ping") => Ok(()),
        _ => Ok(()),
    }
}

use futures_util::{SinkExt, StreamExt};

#[cfg(test)]
mod tests {
    use super::*;

    fn tx() -> (Sender, mpsc::UnboundedReceiver<String>) {
        mpsc::unbounded_channel()
    }

    #[test]
    fn assigns_a_coarse_cell_to_an_empty_area() {
        let mut hub = Hub::new();
        let (sender, _rx) = tx();
        hub.join("a", -23.55, -46.63, sender);
        let (cell, precision) = hub.cell_of("a").unwrap();
        assert_eq!(precision, MIN_GEOHASH_PRECISION);
        assert_eq!(cell.len(), precision as usize);
    }

    #[test]
    fn splits_when_the_cell_reaches_the_threshold() {
        let mut hub = Hub::new();
        let mut receivers = Vec::new();
        for index in 0..SPLIT_AT {
            let (sender, rx) = tx();
            let lat = -23.55 + (index as f64) * 0.00001;
            hub.join(&format!("p{index}"), lat, -46.63, sender);
            receivers.push(rx);
        }
        let (cell, precision) = hub.cell_of("p0").unwrap();
        assert_eq!(precision, MIN_GEOHASH_PRECISION + 1);
        assert_eq!(cell.len(), precision as usize);
    }

    #[test]
    fn leaving_notifies_the_room() {
        let mut hub = Hub::new();
        let (sender_a, _rx_a) = tx();
        let (sender_b, mut rx_b) = tx();
        hub.join("a", -23.55, -46.63, sender_a);
        hub.join("b", -23.5501, -46.6301, sender_b);
        hub.leave("a");
        let mut saw_left = false;
        while let Ok(text) = rx_b.try_recv() {
            if text.contains("peer_left") {
                saw_left = true;
            }
        }
        assert!(saw_left);
    }

    #[test]
    fn relays_signals_between_peers() {
        let mut hub = Hub::new();
        let (sender_a, _rx_a) = tx();
        let (sender_b, mut rx_b) = tx();
        hub.join("a", -23.55, -46.63, sender_a);
        hub.join("b", -23.5501, -46.6301, sender_b);
        let _ = rx_b.try_recv();
        hub.relay("a", "b", json!({"sdp": "offer"})).unwrap();
        let text = rx_b.try_recv().unwrap();
        let value: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["type"], "signal");
        assert_eq!(value["from"], "a");
        assert_eq!(value["payload"]["sdp"], "offer");
        assert!(hub.relay("a", "missing", json!({})).is_err());
    }
}
