//! Canonical envelope signing (`plan/SPECs.md` §6.9).
//!
//! Every content envelope is signed with the node's Ed25519 key; the receiver
//! verifies it against the key it received in signaling and discards the
//! envelope otherwise.

use crate::auth::AuthError;

/// Ed25519 signing and verification of canonical payloads.
pub trait EnvelopeCrypto: Send + Sync {
    /// Sign `payload` with the node's secret seed (32 bytes, hex).
    ///
    /// # Errors
    /// Returns [`AuthError::InvalidRequest`] for a malformed seed.
    fn sign(&self, secret_seed_hex: &str, payload: &str) -> Result<String, AuthError>;

    /// Verify `signature_b64` over `payload` against the node's public key.
    ///
    /// # Errors
    /// Returns [`AuthError::InvalidToken`] when the key, signature or payload is
    /// invalid; the envelope must then be discarded.
    fn verify(
        &self,
        public_key_b64: &str,
        payload: &str,
        signature_b64: &str,
    ) -> Result<(), AuthError>;
}
