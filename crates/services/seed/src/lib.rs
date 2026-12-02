//! Always-on libp2p seed for native Pekwaab clients.
//!
//! Responsibilities:
//! - accept libp2p connections over TCP and WebSocket (browser/native peers);
//! - run Kademlia for discovery and GossipSub topics for hazards/traffic;
//! - stay online as a bootstrap/relay of last resort.
//!
//! Web clients use Trystero; in v0.0.1 the backend API bridges reports between the two networks
//! (see ADR 0004). Persistence/moderation live in the existing services.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use axum::extract::State as AxumState;
use axum::routing::get;
use axum::{Json, Router};
use futures_util::StreamExt;
use libp2p::gossipsub::{self, IdentTopic};
use libp2p::identify;
use libp2p::kad::{self, store::MemoryStore};
use libp2p::swarm::NetworkBehaviour;
use libp2p::{Multiaddr, PeerId, SwarmBuilder};
use serde_json::json;
use tokio::sync::watch;

#[derive(NetworkBehaviour)]
struct Behaviour {
    gossipsub: gossipsub::Behaviour,
    kademlia: kad::Behaviour<MemoryStore>,
    identify: identify::Behaviour,
}

#[derive(Clone)]
struct Status {
    peer_id: PeerId,
    messages: Arc<AtomicU64>,
    topics: Arc<Vec<String>>,
}

pub async fn run(p2p_port: u16, ws_port: u16, health_port: u16) -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,libp2p=warn".into()),
        )
        .init();

    let mut swarm = SwarmBuilder::with_new_identity()
        .with_tokio()
        .with_tcp(
            libp2p::tcp::Config::default(),
            libp2p::noise::Config::new,
            libp2p::yamux::Config::default,
        )
        .context("tcp transport")?
        .with_websocket(libp2p::noise::Config::new, libp2p::yamux::Config::default)
        .await
        .context("websocket transport")?
        .with_behaviour(|key| {
            let gossipsub = gossipsub::Behaviour::new(
                gossipsub::MessageAuthenticity::Signed(key.clone()),
                gossipsub::Config::default(),
            )?;
            let store = MemoryStore::new(key.public().to_peer_id());
            let kademlia = kad::Behaviour::new(key.public().to_peer_id(), store);
            let identify = identify::Behaviour::new(identify::Config::new(
                "/pekwaab/0.0.1".into(),
                key.public(),
            ));
            Ok(Behaviour {
                gossipsub,
                kademlia,
                identify,
            })
        })
        .context("behaviour")?
        .with_swarm_config(|config| config.with_idle_connection_timeout(Duration::from_secs(90)))
        .build();

    let peer_id = *swarm.local_peer_id();
    let topics = vec![
        "pekwaab/v1/hazards".to_string(),
        "pekwaab/v1/traffic".to_string(),
    ];
    for topic in &topics {
        let topic = IdentTopic::new(topic.clone());
        swarm
            .behaviour_mut()
            .gossipsub
            .subscribe(&topic)
            .context("subscribe")?;
    }

    let tcp: Multiaddr = format!("/ip4/0.0.0.0/tcp/{p2p_port}").parse()?;
    let ws: Multiaddr = format!("/ip4/0.0.0.0/tcp/{ws_port}/ws").parse()?;
    swarm.listen_on(tcp.clone())?;
    swarm.listen_on(ws.clone())?;
    tracing::info!(%peer_id, tcp = %tcp, ws = %ws, "seed listening");

    let messages = Arc::new(AtomicU64::new(0));
    let status = Status {
        peer_id,
        messages: messages.clone(),
        topics: Arc::new(topics),
    };
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let health = tokio::spawn(serve_health(health_port, status, shutdown_rx.clone()));

    loop {
        tokio::select! {
          _ = tokio::signal::ctrl_c() => break,
          event = swarm.select_next_some() => {
            if let libp2p::swarm::SwarmEvent::Behaviour(BehaviourEvent::Gossipsub(
              gossipsub::Event::Message { message, .. },
            )) = event {
              let count = messages.fetch_add(1, Ordering::Relaxed) + 1;
              tracing::info!(topic = %message.topic, size = message.data.len(), count, "seed gossip");
            }
          }
        }
    }
    let _ = shutdown_tx.send(true);
    let _ = health.await;
    Ok(())
}

async fn serve_health(
    port: u16,
    status: Status,
    mut shutdown: watch::Receiver<bool>,
) -> anyhow::Result<()> {
    let app = Router::new()
        .route(
            "/health",
            get(|AxumState(state): AxumState<Status>| async move {
                Json(json!({
                  "status": "ok",
                  "service": "seed",
                  "peer_id": state.peer_id.to_string(),
                  "topics": state.topics.as_ref(),
                  "messages": state.messages.load(Ordering::Relaxed),
                }))
            }),
        )
        .with_state(status);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            let _ = shutdown.changed().await;
        })
        .await?;
    Ok(())
}
