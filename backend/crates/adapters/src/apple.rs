//! Apple's signed client secret (`plan/API.md` §3).
//!
//! Apple does not issue a static client secret: the server signs a short-lived
//! ES256 JWT with the team key, and presents it to the token endpoint.

use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use pekwaab_domain::auth::AuthError;
use serde::Serialize;

/// Apple's issuer, used as the `aud` of the client secret.
pub const APPLE_ISSUER: &str = "https://appleid.apple.com";

/// Lifetime of the generated client secret, in seconds.
pub const CLIENT_SECRET_TTL_SECONDS: u64 = 300;

#[derive(Serialize)]
struct AppleClientSecretClaims {
    iss: String,
    iat: u64,
    exp: u64,
    aud: String,
    sub: String,
}

/// Sign the Apple client secret with the team's private key.
///
/// # Errors
/// Returns [`AuthError::ProviderUnavailable`] when the private key cannot be
/// parsed or the token cannot be signed.
pub fn client_secret(
    client_id: &str,
    team_id: &str,
    key_id: &str,
    private_key_pem: &str,
    now_seconds: u64,
) -> Result<String, AuthError> {
    let mut header = Header::new(Algorithm::ES256);
    header.kid = Some(key_id.to_owned());
    // Environments often carry the PEM with escaped newlines.
    let private_key_pem = private_key_pem.replace("\\n", "\n");
    let claims = AppleClientSecretClaims {
        iss: team_id.to_owned(),
        iat: now_seconds,
        exp: now_seconds + CLIENT_SECRET_TTL_SECONDS,
        aud: APPLE_ISSUER.to_owned(),
        sub: client_id.to_owned(),
    };
    let key = EncodingKey::from_ec_pem(private_key_pem.as_bytes())
        .map_err(|_| AuthError::ProviderUnavailable)?;
    encode(&header, &claims, &key).map_err(|_| AuthError::ProviderUnavailable)
}

#[cfg(test)]
mod tests {
    use super::client_secret;
    use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};

    const PRIVATE_KEY: &str = "-----BEGIN PRIVATE KEY-----
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQgzid5/naRinAjnJJl
bzmniwjPXalffk6Innr4jJb5kqGhRANCAAT1s1wrF7LfRnepM8XQEfX2MZegkT1X
c7mVPMl64myy0qqIGyVotjUPxL8UpenXdYoKi1dav6ctkmKEowDhjnor
-----END PRIVATE KEY-----";

    const PUBLIC_KEY: &str = "-----BEGIN PUBLIC KEY-----
MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE9bNcKxey30Z3qTPF0BH19jGXoJE9
V3O5lTzJeuJsstKqiBslaLY1D8S/FKXp13WKCotXWr+nLZJihKMA4Y56Kw==
-----END PUBLIC KEY-----";

    #[test]
    fn signs_a_short_lived_es256_secret() {
        let token = client_secret("client", "TEAM", "KEY", PRIVATE_KEY, 1_000).unwrap();
        let header = decode_header(&token).unwrap();
        assert_eq!(header.alg, Algorithm::ES256);
        assert_eq!(header.kid.as_deref(), Some("KEY"));

        let mut validation = Validation::new(Algorithm::ES256);
        validation.validate_aud = false;
        validation.validate_exp = false;
        let key = DecodingKey::from_ec_pem(PUBLIC_KEY.as_bytes()).unwrap();
        let data = decode::<serde_json::Value>(&token, &key, &validation).unwrap();
        let claims = data.claims;
        assert_eq!(claims["iss"], "TEAM");
        assert_eq!(claims["sub"], "client");
        assert_eq!(claims["aud"], "https://appleid.apple.com");
        assert_eq!(claims["iat"], 1_000);
        assert_eq!(claims["exp"], 1_300);
    }
}
