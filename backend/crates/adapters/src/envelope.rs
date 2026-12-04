//! Ed25519 implementation of the envelope crypto port.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use pekwaab_domain::auth::AuthError;
use pekwaab_domain::envelope::EnvelopeCrypto;

/// Ed25519 (RFC 8032) signer and verifier.
pub struct Ed25519Crypto;

impl EnvelopeCrypto for Ed25519Crypto {
    fn sign(&self, secret_seed_hex: &str, payload: &str) -> Result<String, AuthError> {
        let seed: [u8; 32] = hex::decode(secret_seed_hex)
            .map_err(|_| AuthError::InvalidRequest)?
            .try_into()
            .map_err(|_| AuthError::InvalidRequest)?;
        let key = SigningKey::from_bytes(&seed);
        Ok(BASE64.encode(key.sign(payload.as_bytes()).to_bytes()))
    }

    fn verify(
        &self,
        public_key_b64: &str,
        payload: &str,
        signature_b64: &str,
    ) -> Result<(), AuthError> {
        let key_bytes: [u8; 32] = BASE64
            .decode(public_key_b64)
            .map_err(|_| AuthError::InvalidToken)?
            .try_into()
            .map_err(|_| AuthError::InvalidToken)?;
        let key = VerifyingKey::from_bytes(&key_bytes).map_err(|_| AuthError::InvalidToken)?;
        let signature_bytes: [u8; 64] = BASE64
            .decode(signature_b64)
            .map_err(|_| AuthError::InvalidToken)?
            .try_into()
            .map_err(|_| AuthError::InvalidToken)?;
        let signature = Signature::from_bytes(&signature_bytes);
        key.verify(payload.as_bytes(), &signature)
            .map_err(|_| AuthError::InvalidToken)
    }
}

#[cfg(test)]
mod tests {
    use super::Ed25519Crypto;
    use base64::engine::general_purpose::STANDARD as BASE64;
    use base64::Engine;
    use ed25519_dalek::SigningKey;
    use pekwaab_domain::auth::AuthError;
    use pekwaab_domain::envelope::EnvelopeCrypto;

    const SEED_HEX: &str = "0707070707070707070707070707070707070707070707070707070707070707";

    fn public_key_b64() -> String {
        let seed: [u8; 32] = hex::decode(SEED_HEX).unwrap().try_into().unwrap();
        BASE64.encode(SigningKey::from_bytes(&seed).verifying_key().to_bytes())
    }

    #[test]
    fn signs_and_verifies_a_payload() {
        let crypto = Ed25519Crypto;
        let signature = crypto.sign(SEED_HEX, r#"{"kind":"hazard"}"#).unwrap();
        assert_eq!(
            crypto.verify(&public_key_b64(), r#"{"kind":"hazard"}"#, &signature),
            Ok(())
        );
    }

    #[test]
    fn rejects_a_tampered_payload() {
        let crypto = Ed25519Crypto;
        let signature = crypto.sign(SEED_HEX, r#"{"kind":"hazard"}"#).unwrap();
        assert_eq!(
            crypto.verify(&public_key_b64(), r#"{"kind":"traffic"}"#, &signature),
            Err(AuthError::InvalidToken)
        );
    }

    #[test]
    fn rejects_another_key_and_malformed_input() {
        let crypto = Ed25519Crypto;
        let signature = crypto.sign(SEED_HEX, "payload").unwrap();
        let other: [u8; 32] = [9u8; 32];
        let other_key = BASE64.encode(SigningKey::from_bytes(&other).verifying_key().to_bytes());
        assert_eq!(
            crypto.verify(&other_key, "payload", &signature),
            Err(AuthError::InvalidToken)
        );
        assert_eq!(
            crypto.verify("not-base64", "payload", &signature),
            Err(AuthError::InvalidToken)
        );
        assert_eq!(
            crypto.sign("short", "payload"),
            Err(AuthError::InvalidRequest)
        );
    }
}
