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
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::EmptyAccount => "account id must not be empty",
            Self::AccountTooLong => "account id must be at most 64 characters",
            Self::InvalidAccount => "account id must be ASCII alphanumeric, '.', '-' or '_'",
            Self::InvalidPeerRef => "peer_ref must be 32 lowercase hexadecimal characters",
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

#[cfg(test)]
mod tests {
    use super::{AccountId, AuthError, PeerRef, Session};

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
}
