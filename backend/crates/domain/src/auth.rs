//! Identity: opaque account ids, rotating peer references and sessions.
//!
//! The server is the only party that links an account to a node
//! (`plan/API.md` §3): peers only ever see a rotating `peer_ref`.

use std::error::Error;
use std::fmt;

/// Opaque account identity; never an e-mail, name or provider claim.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AccountId(String);

/// A rotating, opaque reference peers use instead of the account.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PeerRef(String);

/// A server session bound to one account and one peer reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    account: AccountId,
    peer_ref: PeerRef,
    expires_at_ms: i64,
}

/// Why an identity value was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthError {
    /// The account id is empty.
    EmptyAccount,
    /// The account id is longer than 64 characters.
    AccountTooLong,
    /// The account id contains characters outside `[A-Za-z0-9._-]`.
    InvalidAccount,
    /// The peer reference is not 32 lowercase hexadecimal characters.
    InvalidPeerRef,
    /// The provider subject is empty or too long.
    InvalidSubject,
    /// The provider could not be reached or answered with an error.
    ProviderUnavailable,
    /// The ID token is invalid, expired or not signed by the provider.
    InvalidToken,
    /// The PKCE verifier does not match the stored challenge.
    InvalidChallenge,
    /// The authorization state is unknown or does not match a pending transaction.
    InvalidState,
    /// The pending transaction, login code or session expired.
    Expired,
    /// The login code or session was already consumed.
    NotFound,
    /// The request is malformed (missing or invalid field).
    InvalidRequest,
    /// The redirect URI is outside the allowlist for that client kind.
    InvalidRedirect,
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::EmptyAccount => "account id must not be empty",
            Self::AccountTooLong => "account id must be at most 64 characters",
            Self::InvalidAccount => "account id must be ASCII alphanumeric, '.', '-' or '_'",
            Self::InvalidPeerRef => "peer_ref must be 32 lowercase hexadecimal characters",
            Self::InvalidSubject => "provider subject must be 1..=255 characters",
            Self::ProviderUnavailable => "identity provider unavailable",
            Self::InvalidToken => "invalid ID token",
            Self::InvalidChallenge => "PKCE verifier does not match the challenge",
            Self::InvalidState => "unknown authorization state",
            Self::Expired => "credential expired",
            Self::NotFound => "credential already consumed or unknown",
            Self::InvalidRequest => "invalid request",
            Self::InvalidRedirect => "redirect URI is not allowed",
        };
        f.write_str(text)
    }
}

impl Error for AuthError {}

impl AccountId {
    /// Parse an opaque account id produced by the server.
    ///
    /// # Errors
    /// Returns [`AuthError`] when the value is empty, too long or has an invalid character.
    pub fn parse(raw: &str) -> Result<Self, AuthError> {
        if raw.is_empty() {
            return Err(AuthError::EmptyAccount);
        }
        if raw.len() > 64 {
            return Err(AuthError::AccountTooLong);
        }
        if !raw
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
        {
            return Err(AuthError::InvalidAccount);
        }
        Ok(Self(raw.to_owned()))
    }

    /// The id as stored.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl PeerRef {
    /// Parse a rotating peer reference (128-bit value in lowercase hex).
    ///
    /// # Errors
    /// Returns [`AuthError::InvalidPeerRef`] when the value is not 32 hex characters.
    pub fn parse(raw: &str) -> Result<Self, AuthError> {
        let valid = raw.len() == 32
            && raw
                .chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase());
        if !valid {
            return Err(AuthError::InvalidPeerRef);
        }
        Ok(Self(raw.to_owned()))
    }

    /// The reference as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Session {
    /// Build a session from a validated account and peer reference.
    #[must_use]
    pub fn new(account: AccountId, peer_ref: PeerRef, expires_at_ms: i64) -> Self {
        Self {
            account,
            peer_ref,
            expires_at_ms,
        }
    }

    /// The account bound to this session.
    #[must_use]
    pub fn account(&self) -> &AccountId {
        &self.account
    }

    /// The peer reference peers see.
    #[must_use]
    pub fn peer_ref(&self) -> &PeerRef {
        &self.peer_ref
    }

    /// Whether the session has expired at `now_ms`.
    #[must_use]
    pub fn is_expired(&self, now_ms: i64) -> bool {
        now_ms >= self.expires_at_ms
    }
}

/// Stable subject claim from the provider; opaque outside the identity boundary.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Subject(String);

impl Subject {
    /// Validate a provider subject claim.
    ///
    /// # Errors
    /// Returns [`AuthError::InvalidSubject`] when the value is empty or longer than 255 characters.
    pub fn new(raw: &str) -> Result<Self, AuthError> {
        if raw.is_empty() || raw.len() > 255 {
            return Err(AuthError::InvalidSubject);
        }
        Ok(Self(raw.to_owned()))
    }

    /// The subject as the provider returned it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Where the browser must be sent to start the provider flow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizeRequest {
    /// CSRF state this server generated and stored.
    pub state: String,
    /// Nonce this server generated and stored.
    pub nonce: String,
}

/// The authorization URL plus the provider-side PKCE verifier to keep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Authorization {
    /// URL the browser must open.
    pub url: String,
    /// PKCE verifier for the provider code exchange.
    pub verifier: String,
}

/// The OIDC provider, as the login flow needs it.
pub trait IdentityProvider: Send + Sync {
    /// Build the provider authorization URL for a stored transaction.
    fn authorization_url<'a>(
        &'a self,
        request: AuthorizeRequest,
    ) -> crate::seed::BoxFuture<'a, Result<Authorization, AuthError>>;

    /// Exchange the authorization code and validate the ID token against `nonce`.
    fn exchange<'a>(
        &'a self,
        code: String,
        nonce: String,
        verifier: String,
    ) -> crate::seed::BoxFuture<'a, Result<Subject, AuthError>>;
}

/// Random, unpredictable tokens (session tokens, login codes, state, nonce, peer refs).
pub trait TokenSource: Send + Sync {
    /// Return `bytes` random bytes encoded as lowercase hex.
    fn hex(&self, bytes: usize) -> String;
}

/// One-way hashing used to store session tokens and check PKCE challenges.
pub trait Hasher: Send + Sync {
    /// SHA-256 of `input`, lowercase hex.
    fn sha256_hex(&self, input: &str) -> String;

    /// `BASE64URL(SHA256(verifier))` used by PKCE S256.
    fn pkce_s256(&self, verifier: &str) -> String;

    /// HMAC-SHA256 of `message` under `key`, lowercase hex.
    fn hmac_sha256_hex(&self, key: &str, message: &str) -> String;
}

/// Wall clock used by expirations so tests can control time.
pub trait Clock: Send + Sync {
    /// Milliseconds since the Unix epoch.
    fn now_ms(&self) -> i64;
}

#[cfg(test)]
mod tests {
    use super::{AccountId, AuthError, PeerRef, Session, Subject};

    #[test]
    fn accepts_an_opaque_account_id() {
        assert_eq!(
            AccountId::parse("acc_01H-abc.9").unwrap().as_str(),
            "acc_01H-abc.9"
        );
    }

    #[test]
    fn rejects_bad_account_ids() {
        assert_eq!(AccountId::parse(""), Err(AuthError::EmptyAccount));
        assert_eq!(
            AccountId::parse(&"a".repeat(65)),
            Err(AuthError::AccountTooLong)
        );
        assert_eq!(
            AccountId::parse("acc@example"),
            Err(AuthError::InvalidAccount)
        );
    }

    #[test]
    fn accepts_a_peer_reference() {
        let peer = PeerRef::parse("0123456789abcdef0123456789abcdef").unwrap();
        assert_eq!(peer.as_str(), "0123456789abcdef0123456789abcdef");
    }

    #[test]
    fn rejects_bad_peer_references() {
        assert_eq!(
            PeerRef::parse("0123456789ABCDEF0123456789abcdef"),
            Err(AuthError::InvalidPeerRef)
        );
        assert_eq!(PeerRef::parse("abc"), Err(AuthError::InvalidPeerRef));
        assert_eq!(
            PeerRef::parse("0123456789abcdef0123456789abcdeZ"),
            Err(AuthError::InvalidPeerRef)
        );
    }

    #[test]
    fn session_binds_account_peer_and_expiry() {
        let account = AccountId::parse("acc-1").unwrap();
        let peer = PeerRef::parse("0123456789abcdef0123456789abcdef").unwrap();
        let session = Session::new(account.clone(), peer.clone(), 1_000);
        assert_eq!(session.account(), &account);
        assert_eq!(session.peer_ref(), &peer);
        assert!(!session.is_expired(999));
        assert!(session.is_expired(1_000));
        assert!(session.is_expired(1_001));
    }
    #[test]
    fn validates_a_subject() {
        assert_eq!(Subject::new("abc").unwrap().as_str(), "abc");
        assert_eq!(Subject::new(""), Err(AuthError::InvalidSubject));
        assert_eq!(
            Subject::new(&"s".repeat(256)),
            Err(AuthError::InvalidSubject)
        );
    }
}
