//! Application services: the use cases wired to ports, without delivery concerns.
//!
//! HTTP, WebSocket and CLI live in `pekwaab-app` (`plan/SPECs.md` §3.4).

pub mod auth;
pub mod p2p;
pub mod seed;
