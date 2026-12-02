# ADR 0004 — Rust-first P2P with the backend as an always-on seed

Status: accepted. **Option A chosen:** the web will migrate to js-libp2p so the Rust seed and all clients share one network; native clients use libp2p directly.

## Context

The backend must stay Rust and must also be a peer: always online, seeding traffic/hazard data and
receiving updates, while clients prefer other vehicles to avoid loading the server. Trystero is a
JavaScript client library; it would remove the Rust signaling service from the web path but would not
make the backend a peer/seed, and native clients would still need their own stack.

## Options

| Option | Backend seed | Web client | Native client | Complexity |
| --- | --- | --- | --- | --- |
| Trystero (`@trystero-p2p/torrent`) | no (Node via werift only) | JS, easy | separate | low, but not Rust-first |
| **rust-libp2p** | **yes** (GossipSub, Kademlia, WebRTC/WebTransport) | js-libp2p | rust-libp2p | high, best long-term fit |
| Matchbox | yes (Rust server, room-based) | WASM | native Rust | medium, no DHT |
| wasm_p2p / simple WebSocket | Rust server | WASM | native | low, centralized |
| WebRTC.rs | transport only | — | Rust | high, discovery must be built |

## Decision

1. Build the backend as a **rust-libp2p seed node**: persistent identity, Kademlia DHT for discovery,
   GossipSub topics per geohash cell for hazards/traffic, WebRTC/WebTransport transports, and rate
   limits. It validates and stores recent records and serves as fallback when no peer has data.
2. Web migrates from Trystero to **js-libp2p** with the same protocols; the Rust libp2p seed then sees every peer (or a thin bridge while the web client catches up);
   Android/iOS use rust-libp2p through FFI or the native libp2p stack. The existing Rust `swarm`
   service remains the signaling fallback until the libp2p path is proven.
3. **Peer-first reads**: clients ask peers for corridor data; the backend is contacted only for misses,
   bootstrap, moderation and persistence. Reports are gossiped immediately and synced to the seed.
4. Matchbox remains a candidate for a faster MVP if libp2p takes too long; it gives a Rust server and
   WASM/native clients but no DHT.

## Offline data

- The map pack (ADR 0003) includes tile bytes plus corridor JSON for hazards/traffic/amenities with
  timestamps and TTLs.
- Reports created offline are queued locally (already done for hazards on web) and sent when a peer or
  the backend is reachable; duplicates are resolved by id and TTL.
- Traffic/hazard snapshots are refreshed when online and can be exchanged peer-to-peer before the
  backend sees them; the backend remains authoritative for long-lived records and moderation.


## Open interoperability question

Trystero (web) and libp2p (Rust/native) are separate networks: a Rust libp2p seed cannot see Trystero peers
directly. Options:

- **A**: move the web client to js-libp2p (one network, seed sees every peer);
- **B**: run a small bridge peer that speaks Trystero and libp2p and relays hazard/traffic;
- **C**: keep the two networks and use the backend API as the bridge (peer-first only inside each network).

Recommended for v0.0.1: **C** to ship, then **A** once the native clients exist. This must be chosen before the
seed is implemented.
