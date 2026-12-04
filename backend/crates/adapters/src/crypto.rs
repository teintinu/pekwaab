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

    fn hmac_sha256_hex(&self, key: &str, message: &str) -> String {
        const BLOCK: usize = 64;
        let mut key = key.as_bytes().to_vec();
        if key.len() > BLOCK {
            key = Sha256::digest(&key).to_vec();
        }
        key.resize(BLOCK, 0);
        let mut inner = Sha256::new();
        inner.update(key.iter().map(|byte| byte ^ 0x36).collect::<Vec<_>>());
        inner.update(message.as_bytes());
        let inner = inner.finalize();
        let mut outer = Sha256::new();
        outer.update(key.iter().map(|byte| byte ^ 0x5c).collect::<Vec<_>>());
        outer.update(inner);
        hex::encode(outer.finalize())
    }
}
