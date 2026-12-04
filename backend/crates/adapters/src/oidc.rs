//! OIDC discovery for the login flow (`plan/API.md` §3).
//!
//! The server is a confidential client: it reads the provider metadata,
//! checks that the document belongs to the expected issuer, and later uses the
//! endpoints for the authorization code exchange. Signature validation of the
//! ID token is the remaining step and depends on the approved JWT dependency.

use std::error::Error;
use std::fmt;

use serde::Deserialize;

/// The provider endpoints the login flow needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderMetadata {
    /// Issuer the document declares (must match the configured issuer).
    pub issuer: String,
    /// Authorization endpoint for the browser redirect.
    pub authorization_endpoint: String,
    /// Token endpoint for the code exchange.
    pub token_endpoint: String,
    /// JWKS endpoint with the signing keys.
    pub jwks_uri: String,
}

/// Why discovery could not be trusted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OidcError {
    /// The document is missing a required field or is not JSON.
    InvalidMetadata,
    /// The document declares an issuer different from the configured one.
    IssuerMismatch,
    /// The provider could not be reached or answered with an error.
    Unavailable,
}

impl fmt::Display for OidcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::InvalidMetadata => "invalid OIDC discovery document",
            Self::IssuerMismatch => "OIDC discovery issuer does not match the configured issuer",
            Self::Unavailable => "OIDC provider unavailable",
        };
        f.write_str(text)
    }
}

impl Error for OidcError {}

#[derive(Deserialize)]
struct RawMetadata {
    issuer: String,
    authorization_endpoint: String,
    token_endpoint: String,
    jwks_uri: String,
}

/// Parse a discovery document and enforce the expected issuer.
///
/// # Errors
/// Returns [`OidcError::InvalidMetadata`] for malformed documents and
/// [`OidcError::IssuerMismatch`] when the document belongs to another issuer.
pub fn parse_discovery(expected_issuer: &str, body: &str) -> Result<ProviderMetadata, OidcError> {
    let raw: RawMetadata = serde_json::from_str(body).map_err(|_| OidcError::InvalidMetadata)?;
    if raw.issuer != expected_issuer {
        return Err(OidcError::IssuerMismatch);
    }
    Ok(ProviderMetadata {
        issuer: raw.issuer,
        authorization_endpoint: raw.authorization_endpoint,
        token_endpoint: raw.token_endpoint,
        jwks_uri: raw.jwks_uri,
    })
}

/// Fetch `/.well-known/openid-configuration` from the issuer and parse it.
///
/// # Errors
/// Returns [`OidcError`] when the provider is unreachable, answers with a
/// non-success status, or returns a document that fails [`parse_discovery`].
pub async fn discover(
    client: &reqwest::Client,
    issuer: &str,
) -> Result<ProviderMetadata, OidcError> {
    let base = issuer.trim_end_matches('/');
    let response = client
        .get(format!("{base}/.well-known/openid-configuration"))
        .send()
        .await
        .map_err(|_| OidcError::Unavailable)?;
    if !response.status().is_success() {
        return Err(OidcError::Unavailable);
    }
    let body = response.text().await.map_err(|_| OidcError::Unavailable)?;
    parse_discovery(issuer, &body)
}

#[cfg(test)]
mod tests {
    use super::{parse_discovery, OidcError};

    const BODY: &str = r#"{
        "issuer": "https://accounts.example.test",
        "authorization_endpoint": "https://accounts.example.test/o/oauth2/v2/auth",
        "token_endpoint": "https://accounts.example.test/token",
        "jwks_uri": "https://accounts.example.test/oauth2/v3/certs",
        "scopes_supported": ["openid", "email"],
        "response_types_supported": ["code"]
    }"#;

    #[test]
    fn parses_a_valid_document() {
        let metadata = parse_discovery("https://accounts.example.test", BODY).unwrap();
        assert_eq!(metadata.issuer, "https://accounts.example.test");
        assert_eq!(
            metadata.token_endpoint,
            "https://accounts.example.test/token"
        );
        assert_eq!(
            metadata.jwks_uri,
            "https://accounts.example.test/oauth2/v3/certs"
        );
    }

    #[test]
    fn rejects_another_issuer() {
        assert_eq!(
            parse_discovery("https://evil.example.test", BODY),
            Err(OidcError::IssuerMismatch)
        );
    }

    #[test]
    fn rejects_a_document_without_required_fields() {
        let body = r#"{ "issuer": "https://accounts.example.test" }"#;
        assert_eq!(
            parse_discovery("https://accounts.example.test", body),
            Err(OidcError::InvalidMetadata)
        );
        assert_eq!(
            parse_discovery("https://accounts.example.test", "not json"),
            Err(OidcError::InvalidMetadata)
        );
    }
}
