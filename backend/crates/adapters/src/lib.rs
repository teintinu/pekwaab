//! Adapter layer: concrete implementations of the ports owned by the domain.
//!
//! Adapters translate; they never decide a business rule (`plan/SPECs.md` §3.2).

pub mod apple;
pub mod clock;
pub mod cloudflare;
pub mod crypto;
pub mod envelope;
pub mod oidc;
pub mod s3;
