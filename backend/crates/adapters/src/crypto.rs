//! Random tokens and hashing (`plan/API.md` §3): session tokens, login codes,
//! state/nonce and the PKCE challenge check.

use pekwaab_domain::auth::{Hasher, TokenSource};
use rand::RngCore;
use sha2::{Digest, Sha256};

/// Cryptographically random, hex-encoded tokens.
pub struct RandomTokens;

impl TokenSource for RandomTokens {
    fn hex(&self, bytes: usize) -> String {
        let mut buffer = vec![0_u8; bytes];
        rand::thread_rng().fill_bytes(&mut buffer);
        hex::encode(buffer)
    }
}

/// SHA-256 hashing for stored session tokens and PKCE S256.
pub struct Sha256Hasher;

impl Hasher for Sha256Hasher {
    fn sha256_hex(&self, input: &str) -> String {
        hex::encode(Sha256::digest(input.as_bytes()))
    }

    fn pkce_s256(&self, verifier: &str) -> String {
        let verifier = openidconnect::PkceCodeVerifier::new(verifier.to_owned());
        openidconnect::PkceCodeChallenge::from_code_verifier_sha256(&verifier)
            .as_str()
            .to_owned()
    }
}
