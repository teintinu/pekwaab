# ADR 0002 — Peer-to-peer swarm for traffic and hazard exchange

Status: accepted for v0.0.1 (web signaling + domain policy), clients integrating incrementally.

## Context

Today every vehicle reads traffic and hazards from the backend. With many vehicles on the same road
that is redundant: they all fetch the same data and the community pays for the traffic. WebRTC data
channels can carry small JSON messages directly between vehicles, but they still need a rendezvous
point to exchange SDP offers/answers and ICE candidates. Full mesh does not scale: practical
implementations use a handful of peers (3–6 typical, 4–6 before teams move to an SFU), and each
connection costs bandwidth and battery.

## Decision

1. **Signaling only on the server.** `crates/services/swarm` (port 8089, `/swarm/ws`) keeps ephemeral
geohash rooms and relays SDP/ICE. It never stores or forwards hazard/traffic payloads. This is the
"tracker" role that WebTorrent also uses for browser peer discovery.
2. **Geohash cells with adaptive precision.** A cell is a geohash string: precision 4 ≈ 39 × 19 km,
   5 ≈ 4.9 km, 6 ≈ 1.2 × 0.6 km, 7 ≈ 150 m. `AdaptiveSwarmRegion` (domain) chooses precision from the
   number of vehicles: target 8 peers per cell, split at 16, merge at 4, with 60 s hysteresis to avoid
   oscillation. Dense São Paulo therefore ends up with many small cells; an empty Piauí highway keeps
   one large cell.
3. **Small mesh, deterministic initiator.** Each browser caps concurrent peers (6 in the web client)
   and the peer with the lexicographically smaller id creates the offer. New peers discover the
   current room members in the `welcome` message; when a room splits, the server sends `cell` with
   the new member list and clients reconnect inside the smaller cell.
4. **Data stays P2P and untrusted.** Hazards/traffic are sent as signed, TTL-bounded JSON over
   DataChannels. Receivers deduplicate by id and verify the signature before showing or re-gossiping;
   the backend remains the authority for long-lived hazard storage and moderation.
5. **NAT traversal.** Public STUN servers by default (`stun:stun.l.google.com:19302`); a TURN pool is
   an operational setting for restrictive mobile networks, not a requirement for the happy path.
6. **Not a DHT (yet).** A browser-side Kademlia DHT (libp2p/WebTorrent) would remove the signaling
   service but adds bootstrap dependencies and latency. The self-hosted tracker is cheap, and the
   service already scales to many rooms; a libp2p/Waku transport can replace it behind the same
   domain port later.

## Consequences

- Backend load becomes proportional to joins/splits, not to hazard/traffic reads.
- Mobile networks with symmetric NAT need TURN; that is the remaining server cost.
- Room split/merge is approximate (based on active peers, not vehicles that did not opt in).
- The signaling service holds no state across restarts; clients reconnect and rebuild the room.
- Clients must sign reports; v0.0.1 uses device keys stored locally and the backend still validates.

## Sources

- Geohash precision table: <https://cnes.github.io/pangeo-pyinterp/api/_generated/pyinterp.geohash.GeoHash.html>
- WebTorrent tracker as WebRTC signaling: <https://rd.springer.com/chapter/10.1007/978-3-319-91662-0_33>
- Mesh size limits (3–6 peers): <https://lists.w3.org/Archives/Public/public-webrtc/2025Nov/0023.html>
- WebRTC P2P scaling and TURN: <https://dev.videosdk.live/developer-hub/webrtc/webrtc-p2p>
- Waku/GossipSub for decentralized messaging: <https://raw.githubusercontent.com/vacp2p/rfc/31857c7434fa17efc00e3cd648d90448797d107b/specs/waku/v2/waku-v2.md>

## Component evaluation (research pass)

Reviewed the [awesome-webrtc](https://github.com/nuzulul/awesome-webrtc) catalog and the current
Trystero documentation. Candidates that fit vehicle-to-vehicle discovery:

| Component | What it solves | Fit for Pekwaab |
| --- | --- | --- |
| [Trystero](https://github.com/dmotz/trystero) (`@trystero-p2p/torrent`) | Serverless matchmaking over public BitTorrent trackers, encrypted SDP, ECDSA identities, actions/state, `scale()` plugin; ~42.6 KB brotli | **Best fit**: torrent-like discovery without running a server; can swap to self-hosted `ws-relay` later |
| [p2pt](https://github.com/subins2000/p2pt) | Minimal WebTorrent-tracker signaling | Simpler but no identity/state/scale; Trystero supersedes it |
| [discovery-swarm-webrtc](https://github.com/geut/discovery-swarm-webrtc) | Swarm discovery over WebRTC | Low-level; no room/identity model |
| [PeerJS](https://github.com/peers/peerjs) / PeerServer | Easy WebRTC with a signaling server | Central server, no torrent-like discovery |
| [libp2p / js-libp2p](https://github.com/libp2p/js-libp2p) | DHT, GossipSub, WebRTC/WebTransport transports | True DHT, but heavy, needs bootstrap/relay nodes and more integration work |
| [WebTorrent](https://github.com/webtorrent/webtorrent) | Tracker + WebRTC data | Torrent semantics unnecessary; tracker model already covered by Trystero |
| [Matchbox](https://github.com/johanhelsing/matchbox) | Rust/WASM WebRTC networking | Useful if the shared domain later runs as WASM on clients |
| [WebRTC.rs](https://github.com/webrtc-rs/webrtc) / [Pion](https://github.com/pion/webrtc) | Native WebRTC stacks | Needed for Android/iOS peers |
| [Coturn](https://github.com/coturn/coturn) / [turn-rs](https://github.com/mycrl/turn-rs) / [STUNner](https://github.com/l7mp/stunner) | STUN/TURN relay | Required for symmetric mobile NATs; not yet deployed |
| Trystero `scale()` | Multi-hop gossip for large rooms | Avoids full-mesh explosion; complements adaptive cells |

### Recommendation

Adopt **Trystero `@trystero-p2p/torrent`** as the default discovery layer, keeping the current Rust
swarm service as a self-hosted fallback and for native clients. Rooms stay geohash cells, so the
existing `AdaptiveSwarmRegion` policy still decides precision; Trystero removes the custom SDP/ICE
handling and gives encrypted signaling, per-peer identities and room actions out of the box. Use
`scale()` when a room exceeds the 6-peer mesh cap and add Coturn/turn-rs for NAT-restricted networks.

This is a **proposal**: switching the transport is an architecture change and, per `AGENTS.md`, needs
the user's approval before replacing `web/src/swarm/PeerSwarm.ts` as the default. The current
implementation remains functional meanwhile.


## Network policy (v0.0.1)

TURN requirement is a property of NAT/firewall, not of 3G/4G/Wi-Fi. For v0.0.1 the client therefore
tries **direct-only** P2P when the network is cheap and the user consented: Wi-Fi, 4G/5G, no data
saver, no roaming. On 2G/3G, data saver, roaming or an unknown network class it stays on the backend.
If ICE cannot connect directly there is no TURN fallback; the backend remains authoritative. This is
encoded in `DecideP2p` (domain) and evaluated before any `RTCPeerConnection` is created.
