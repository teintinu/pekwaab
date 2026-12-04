//! Login flow: OIDC transactions, login codes, sessions and the HTTP surface.
//!
//! The flow follows `plan/API.md` §3: start a transaction (10 min), exchange the
//! provider code in the callback, hand the app a one-time login code (60 s) and
//! only then create a session (7 days, token stored as a hash).

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use pekwaab_domain::auth::{
    AccountId, AuthError, AuthorizeRequest, Clock, Hasher, IdentityProvider, PeerRef, TokenSource,
};
use serde::Deserialize;
use serde_json::{json, Value};

/// Every provider the product supports, in a stable order.
pub const PROVIDERS: [&str; 3] = ["google", "apple", "microsoft"];

const COOKIE_PREFIX: &str = "__Host-pekwaab_session=";

/// How the calling client stores the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientKind {
    /// Browser: HttpOnly cookie, no token in the body.
    Web,
    /// Native app: token in the body, stored in the keychain/Keystore.
    Native,
}

impl ClientKind {
    fn parse(value: &str) -> Result<Self, AuthError> {
        match value {
            "web" => Ok(Self::Web),
            "native" => Ok(Self::Native),
            _ => Err(AuthError::InvalidRequest),
        }
    }
}

/// Durations and allowlists of the login flow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthSettings {
    /// Public base URL of the server (web redirect allowlist).
    pub public_base_url: String,
    /// Redirect URI used by the native app.
    pub native_redirect_uri: String,
    /// Transaction lifetime (10 minutes).
    pub transaction_ttl_ms: i64,
    /// Login code lifetime (60 seconds).
    pub login_code_ttl_ms: i64,
    /// Session lifetime (7 days).
    pub session_ttl_ms: i64,
    /// How long before expiry a session becomes refreshable (1 day).
    pub refresh_margin_ms: i64,
}

impl Default for AuthSettings {
    fn default() -> Self {
        Self {
            public_base_url: "http://localhost:8080".to_owned(),
            native_redirect_uri: "pekwaab://auth".to_owned(),
            transaction_ttl_ms: 10 * 60 * 1000,
            login_code_ttl_ms: 60 * 1000,
            session_ttl_ms: 7 * 24 * 60 * 60 * 1000,
            refresh_margin_ms: 24 * 60 * 60 * 1000,
        }
    }
}

/// A session handed to the client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssuedSession {
    /// Opaque session token (cookie for web, body for native).
    pub token: String,
    /// Absolute expiry in milliseconds.
    pub expires_at_ms: i64,
    /// When the client may refresh.
    pub refresh_at_ms: i64,
    /// Cookie max-age in seconds.
    pub max_age_seconds: i64,
    /// Account the session belongs to.
    pub account: AccountId,
    /// Client kind this session was issued to.
    pub client: ClientKind,
}

/// The caller-visible view of a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionView {
    /// Account the session belongs to.
    pub account: AccountId,
    /// Provider that authenticated the account.
    pub provider: String,
    /// Rotating peer reference.
    pub peer_ref: PeerRef,
    /// CSRF token required on cookie-authenticated writes.
    pub csrf: String,
    /// Absolute expiry in milliseconds.
    pub expires_at_ms: i64,
    /// Client kind this session was issued to.
    pub client: ClientKind,
}

/// Result of a successful callback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallbackOutcome {
    /// Where the app must be redirected.
    pub redirect_uri: String,
    /// One-time login code.
    pub login_code: String,
    /// The state the app sent in `/auth/start`.
    pub state: String,
}

#[derive(Debug, Clone)]
struct Transaction {
    provider: String,
    redirect_uri: String,
    client: ClientKind,
    code_challenge: String,
    nonce: String,
    verifier: String,
    expires_at_ms: i64,
}

#[derive(Debug, Clone)]
struct LoginCode {
    account: AccountId,
    provider: String,
    client: ClientKind,
    code_challenge: String,
    expires_at_ms: i64,
}

#[derive(Debug, Clone)]
struct StoredSession {
    account: AccountId,
    provider: String,
    peer_ref: PeerRef,
    csrf: String,
    client: ClientKind,
    expires_at_ms: i64,
}

#[derive(Default)]
struct AuthState {
    transactions: HashMap<String, Transaction>,
    login_codes: HashMap<String, LoginCode>,
    sessions: HashMap<String, StoredSession>,
}

/// Orchestrates the login flow over the identity provider, token and clock ports.
pub struct AuthService {
    providers: BTreeMap<String, Arc<dyn IdentityProvider>>,
    tokens: Arc<dyn TokenSource>,
    hasher: Arc<dyn Hasher>,
    clock: Arc<dyn Clock>,
    settings: AuthSettings,
    state: Mutex<AuthState>,
}

impl AuthService {
    /// Build the service from the enabled providers and the shared ports.
    #[must_use]
    pub fn new(
        providers: BTreeMap<String, Arc<dyn IdentityProvider>>,
        tokens: Arc<dyn TokenSource>,
        hasher: Arc<dyn Hasher>,
        clock: Arc<dyn Clock>,
        settings: AuthSettings,
    ) -> Self {
        Self {
            providers,
            tokens,
            hasher,
            clock,
            settings,
            state: Mutex::new(AuthState::default()),
        }
    }

    /// Whether each supported provider is enabled.
    #[must_use]
    pub fn providers_status(&self) -> Vec<(&'static str, bool)> {
        PROVIDERS
            .iter()
            .map(|name| (*name, self.providers.contains_key(*name)))
            .collect()
    }

    /// Start a transaction and return the provider authorization URL.
    ///
    /// # Errors
    /// Returns [`AuthError`] for a disabled provider, a redirect outside the
    /// allowlist, missing PKCE or an unreachable provider.
    #[allow(clippy::too_many_arguments)]
    pub async fn start(
        &self,
        provider: &str,
        redirect_uri: &str,
        code_challenge: &str,
        state: &str,
        client: ClientKind,
    ) -> Result<String, AuthError> {
        let identity = self
            .providers
            .get(provider)
            .ok_or(AuthError::InvalidRequest)?;
        self.validate_redirect(client, redirect_uri)?;
        if !(8..=256).contains(&state.len()) {
            return Err(AuthError::InvalidRequest);
        }
        if !(43..=128).contains(&code_challenge.len()) {
            return Err(AuthError::InvalidRequest);
        }

        let now = self.clock.now_ms();
        let nonce = self.tokens.hex(16);
        let authorization = identity
            .authorization_url(AuthorizeRequest {
                state: state.to_owned(),
                nonce: nonce.clone(),
            })
            .await?;

        let transaction = Transaction {
            provider: provider.to_owned(),
            redirect_uri: redirect_uri.to_owned(),
            client,
            code_challenge: code_challenge.to_owned(),
            nonce,
            verifier: authorization.verifier,
            expires_at_ms: now + self.settings.transaction_ttl_ms,
        };
        let mut guard = self.lock();
        purge(&mut guard, now);
        guard.transactions.insert(state.to_owned(), transaction);
        Ok(authorization.url)
    }

    /// Resolve a provider error callback to the app's redirect URI, if known.
    pub fn discard_transaction(&self, state: &str) -> Option<String> {
        self.lock()
            .transactions
            .remove(state)
            .map(|transaction| transaction.redirect_uri)
    }

    /// Exchange the provider code and issue a one-time login code.
    ///
    /// # Errors
    /// Returns [`AuthError`] for an unknown/expired transaction, a provider
    /// mismatch, an invalid ID token or an unreachable provider.
    pub async fn callback(
        &self,
        provider: &str,
        code: &str,
        state: &str,
    ) -> Result<CallbackOutcome, AuthError> {
        let now = self.clock.now_ms();
        let transaction = {
            let mut guard = self.lock();
            purge(&mut guard, now);
            guard
                .transactions
                .remove(state)
                .ok_or(AuthError::InvalidState)?
        };
        if transaction.provider != provider {
            return Err(AuthError::InvalidState);
        }
        if now >= transaction.expires_at_ms {
            return Err(AuthError::Expired);
        }

        let identity = self
            .providers
            .get(provider)
            .ok_or(AuthError::ProviderUnavailable)?;
        let subject = identity
            .exchange(
                code.to_owned(),
                transaction.nonce.clone(),
                transaction.verifier.clone(),
            )
            .await?;

        let account = self.account_for(provider, subject.as_str())?;
        let login_code = format!("lc_{}", self.tokens.hex(16));
        let stored = LoginCode {
            account,
            provider: provider.to_owned(),
            client: transaction.client,
            code_challenge: transaction.code_challenge,
            expires_at_ms: now + self.settings.login_code_ttl_ms,
        };
        self.lock().login_codes.insert(login_code.clone(), stored);

        Ok(CallbackOutcome {
            redirect_uri: transaction.redirect_uri,
            login_code,
            state: state.to_owned(),
        })
    }

    /// Verify PKCE and consume the login code, creating a session.
    ///
    /// # Errors
    /// Returns [`AuthError`] when the code is unknown, expired, already used or
    /// the verifier does not match the stored challenge.
    pub fn exchange(
        &self,
        login_code: &str,
        code_verifier: &str,
    ) -> Result<IssuedSession, AuthError> {
        let now = self.clock.now_ms();
        let code = {
            let mut guard = self.lock();
            purge(&mut guard, now);
            guard
                .login_codes
                .remove(login_code)
                .ok_or(AuthError::NotFound)?
        };
        if now >= code.expires_at_ms {
            return Err(AuthError::Expired);
        }
        if self.hasher.pkce_s256(code_verifier) != code.code_challenge {
            return Err(AuthError::InvalidChallenge);
        }
        self.issue(&code.account, &code.provider, code.client, now)
    }

    /// Look up a session by its opaque token.
    ///
    /// # Errors
    /// Returns [`AuthError`] when the token is unknown or expired.
    pub fn session(&self, token: &str) -> Result<SessionView, AuthError> {
        let now = self.clock.now_ms();
        let key = self.hasher.sha256_hex(token);
        let mut guard = self.lock();
        purge(&mut guard, now);
        let session = guard.sessions.get(&key).ok_or(AuthError::NotFound)?;
        Ok(SessionView {
            account: session.account.clone(),
            provider: session.provider.clone(),
            peer_ref: session.peer_ref.clone(),
            csrf: session.csrf.clone(),
            expires_at_ms: session.expires_at_ms,
            client: session.client,
        })
    }

    /// Rotate the session: the previous one is revoked and a new peer ref issued.
    ///
    /// # Errors
    /// Returns [`AuthError`] when the token is unknown or expired.
    pub fn refresh(&self, token: &str) -> Result<IssuedSession, AuthError> {
        let now = self.clock.now_ms();
        let key = self.hasher.sha256_hex(token);
        let previous = {
            let mut guard = self.lock();
            purge(&mut guard, now);
            guard.sessions.remove(&key).ok_or(AuthError::NotFound)?
        };
        self.issue(&previous.account, &previous.provider, previous.client, now)
    }

    /// Revoke a session. Unknown tokens are already revoked.
    pub fn logout(&self, token: &str) {
        let key = self.hasher.sha256_hex(token);
        self.lock().sessions.remove(&key);
    }

    fn issue(
        &self,
        account: &AccountId,
        provider: &str,
        client: ClientKind,
        now: i64,
    ) -> Result<IssuedSession, AuthError> {
        let token = self.tokens.hex(32);
        let peer_ref = PeerRef::parse(&self.tokens.hex(16))?;
        let csrf = format!("csrf_{}", self.tokens.hex(16));
        let expires_at_ms = now + self.settings.session_ttl_ms;
        let session = StoredSession {
            account: account.clone(),
            provider: provider.to_owned(),
            peer_ref,
            csrf,
            client,
            expires_at_ms,
        };
        self.lock()
            .sessions
            .insert(self.hasher.sha256_hex(&token), session);
        Ok(IssuedSession {
            token,
            expires_at_ms,
            refresh_at_ms: expires_at_ms - self.settings.refresh_margin_ms,
            max_age_seconds: self.settings.session_ttl_ms / 1000,
            account: account.clone(),
            client,
        })
    }

    fn account_for(&self, provider: &str, subject: &str) -> Result<AccountId, AuthError> {
        let digest = self.hasher.sha256_hex(&format!("{provider}|{subject}"));
        let short = digest.get(..32).ok_or(AuthError::InvalidToken)?;
        AccountId::parse(&format!("acc_{short}"))
    }

    fn validate_redirect(&self, client: ClientKind, uri: &str) -> Result<(), AuthError> {
        match client {
            ClientKind::Native => {
                if uri == self.settings.native_redirect_uri {
                    Ok(())
                } else {
                    Err(AuthError::InvalidRedirect)
                }
            }
            ClientKind::Web => {
                let base = self.settings.public_base_url.trim_end_matches('/');
                if uri.starts_with(base) && !uri.contains('#') {
                    Ok(())
                } else {
                    Err(AuthError::InvalidRedirect)
                }
            }
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, AuthState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

fn purge(state: &mut AuthState, now: i64) {
    state
        .transactions
        .retain(|_, transaction| transaction.expires_at_ms > now);
    state.login_codes.retain(|_, code| code.expires_at_ms > now);
    state
        .sessions
        .retain(|_, session| session.expires_at_ms > now);
}

// ---------------------------------------------------------------------------
// HTTP surface
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct StartRequest {
    provider: String,
    redirect_uri: String,
    code_challenge: String,
    code_challenge_method: String,
    state: String,
    client: String,
}

#[derive(Debug, Deserialize)]
struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ExchangeRequest {
    login_code: String,
    code_verifier: String,
}

/// Build the `/v1/auth` routes.
pub fn router(service: Arc<AuthService>) -> Router {
    Router::new()
        .route("/v1/auth/providers", get(providers))
        .route("/v1/auth/start", post(start))
        .route("/v1/auth/callback/{provider}", get(callback))
        .route("/v1/auth/exchange", post(exchange))
        .route("/v1/auth/session", get(session))
        .route("/v1/auth/refresh", post(refresh))
        .route("/v1/auth/logout", post(logout))
        .with_state(service)
}

async fn providers(State(service): State<Arc<AuthService>>) -> Json<Value> {
    let providers = service
        .providers_status()
        .into_iter()
        .map(|(id, enabled)| json!({ "id": id, "enabled": enabled }))
        .collect::<Vec<_>>();
    Json(json!({ "providers": providers }))
}

async fn start(
    State(service): State<Arc<AuthService>>,
    Json(request): Json<StartRequest>,
) -> Response {
    if request.code_challenge_method != "S256" {
        return error_response(AuthError::InvalidRequest);
    }
    let client = match ClientKind::parse(&request.client) {
        Ok(client) => client,
        Err(error) => return error_response(error),
    };
    match service
        .start(
            &request.provider,
            &request.redirect_uri,
            &request.code_challenge,
            &request.state,
            client,
        )
        .await
    {
        Ok(url) => Json(json!({ "authorization_url": url })).into_response(),
        Err(error) => error_response(error),
    }
}

async fn callback(
    State(service): State<Arc<AuthService>>,
    Path(provider): Path<String>,
    Query(query): Query<CallbackQuery>,
) -> Response {
    let Some(state) = query.state.as_deref() else {
        return error_response(AuthError::InvalidRequest);
    };
    if query.error.is_some() {
        let redirect = service.discard_transaction(state);
        return match redirect {
            Some(redirect_uri) => Redirect::temporary(&append(
                &redirect_uri,
                &[("error", "provider_error"), ("state", state)],
            ))
            .into_response(),
            None => error_response(AuthError::InvalidState),
        };
    }
    let Some(code) = query.code.as_deref() else {
        return error_response(AuthError::InvalidRequest);
    };
    match service.callback(&provider, code, state).await {
        Ok(outcome) => Redirect::temporary(&append(
            &outcome.redirect_uri,
            &[
                ("login_code", &outcome.login_code),
                ("state", &outcome.state),
            ],
        ))
        .into_response(),
        Err(AuthError::InvalidState | AuthError::Expired) => {
            error_response(AuthError::InvalidState)
        }
        Err(error) => error_response(error),
    }
}

async fn exchange(
    State(service): State<Arc<AuthService>>,
    Json(request): Json<ExchangeRequest>,
) -> Response {
    match service.exchange(&request.login_code, &request.code_verifier) {
        Ok(issued) => issued_response(&issued),
        Err(error) => error_response(error),
    }
}

async fn session(State(service): State<Arc<AuthService>>, headers: HeaderMap) -> Response {
    let Some(token) = token_from(&headers) else {
        return error_response(AuthError::NotFound);
    };
    match service.session(&token) {
        Ok(view) => Json(json!({
            "account_id": view.account.as_str(),
            "provider": view.provider,
            "expires_at_ms": view.expires_at_ms,
            "csrf_token": view.csrf,
            "nodes": [],
        }))
        .into_response(),
        Err(error) => error_response(error),
    }
}

async fn refresh(State(service): State<Arc<AuthService>>, headers: HeaderMap) -> Response {
    let Some(token) = token_from(&headers) else {
        return error_response(AuthError::NotFound);
    };
    match service.refresh(&token) {
        Ok(issued) => issued_response(&issued),
        Err(error) => error_response(error),
    }
}

async fn logout(State(service): State<Arc<AuthService>>, headers: HeaderMap) -> Response {
    if let Some(token) = token_from(&headers) {
        service.logout(&token);
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    if let Ok(value) = HeaderValue::from_str(&format!(
        "{COOKIE_PREFIX}; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age=0"
    )) {
        response.headers_mut().insert(header::SET_COOKIE, value);
    }
    response
}

fn issued_response(issued: &IssuedSession) -> Response {
    let mut body = json!({
        "expires_at_ms": issued.expires_at_ms,
        "refresh_at_ms": issued.refresh_at_ms,
        "account": { "account_id": issued.account.as_str() },
    });
    let mut response = if issued.client == ClientKind::Native {
        body["session_token"] = json!(issued.token);
        Json(body).into_response()
    } else {
        Json(body).into_response()
    };
    if issued.client == ClientKind::Web {
        if let Ok(value) = HeaderValue::from_str(&format!(
            "{COOKIE_PREFIX}{}; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age={}",
            issued.token, issued.max_age_seconds
        )) {
            response.headers_mut().insert(header::SET_COOKIE, value);
        }
    }
    response
}

fn error_response(error: AuthError) -> Response {
    let (status, code) = match error {
        AuthError::ProviderUnavailable => (StatusCode::BAD_GATEWAY, "provider_error"),
        AuthError::InvalidToken
        | AuthError::InvalidChallenge
        | AuthError::InvalidState
        | AuthError::Expired
        | AuthError::NotFound => (StatusCode::UNAUTHORIZED, "unauthorized"),
        _ => (StatusCode::BAD_REQUEST, "validation_failed"),
    };
    (status, Json(json!({ "error": code }))).into_response()
}

pub(crate) fn token_from(headers: &HeaderMap) -> Option<String> {
    if let Some(value) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        if let Some(token) = value.strip_prefix("Bearer ") {
            if !token.is_empty() {
                return Some(token.to_owned());
            }
        }
    }
    let cookies = headers.get(header::COOKIE).and_then(|v| v.to_str().ok())?;
    cookies.split(';').find_map(|part| {
        part.trim()
            .strip_prefix(COOKIE_PREFIX)
            .map(std::string::ToString::to_string)
    })
}

fn append(base: &str, params: &[(&str, &str)]) -> String {
    let separator = if base.contains('?') { '&' } else { '?' };
    let mut url = String::from(base);
    url.push(separator);
    for (index, (key, value)) in params.iter().enumerate() {
        if index > 0 {
            url.push('&');
        }
        url.push_str(key);
        url.push('=');
        url.push_str(&encode(value));
    }
    url
}

fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(byte));
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{AuthService, AuthSettings, CallbackOutcome, ClientKind, PROVIDERS};
    use pekwaab_domain::auth::{
        AccountId, AuthError, Authorization, AuthorizeRequest, Clock, Hasher, IdentityProvider,
        Subject, TokenSource,
    };
    use pekwaab_domain::seed::BoxFuture;
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
    use std::sync::Arc;

    struct Provider;

    impl IdentityProvider for Provider {
        fn authorization_url<'a>(
            &'a self,
            request: AuthorizeRequest,
        ) -> BoxFuture<'a, Result<Authorization, AuthError>> {
            Box::pin(async move {
                Ok(Authorization {
                    url: format!(
                        "https://accounts.example.test/auth?state={}&nonce={}",
                        request.state, request.nonce
                    ),
                    verifier: "provider-verifier".to_owned(),
                })
            })
        }

        fn exchange<'a>(
            &'a self,
            _code: String,
            _nonce: String,
            _verifier: String,
        ) -> BoxFuture<'a, Result<Subject, AuthError>> {
            Box::pin(async move { Ok(Subject::new("provider-subject").unwrap()) })
        }
    }

    struct FailingProvider;

    impl IdentityProvider for FailingProvider {
        fn authorization_url<'a>(
            &'a self,
            _request: AuthorizeRequest,
        ) -> BoxFuture<'a, Result<Authorization, AuthError>> {
            Box::pin(async move { Err(AuthError::ProviderUnavailable) })
        }

        fn exchange<'a>(
            &'a self,
            _code: String,
            _nonce: String,
            _verifier: String,
        ) -> BoxFuture<'a, Result<Subject, AuthError>> {
            Box::pin(async move { Err(AuthError::ProviderUnavailable) })
        }
    }

    struct CounterTokens(AtomicUsize);

    impl TokenSource for CounterTokens {
        fn hex(&self, bytes: usize) -> String {
            let value = self.0.fetch_add(1, Ordering::SeqCst) + 1;
            format!("{value:0width$x}", width = bytes * 2)
        }
    }

    struct TestHasher;

    impl Hasher for TestHasher {
        fn sha256_hex(&self, input: &str) -> String {
            let mut digest: String = input.bytes().map(|byte| format!("{byte:02x}")).collect();
            while digest.len() < 64 {
                digest.push('0');
            }
            digest
        }

        fn pkce_s256(&self, verifier: &str) -> String {
            format!("{verifier:0<43}")
        }

        fn hmac_sha256_hex(&self, key: &str, message: &str) -> String {
            format!("{key}:{message}")
        }
    }

    struct ManualClock(AtomicI64);

    impl Clock for ManualClock {
        fn now_ms(&self) -> i64 {
            self.0.load(Ordering::SeqCst)
        }
    }

    struct Fixture {
        service: AuthService,
        clock: Arc<ManualClock>,
    }

    fn fixture() -> Fixture {
        let clock = Arc::new(ManualClock(AtomicI64::new(1_000_000)));
        let mut providers: BTreeMap<String, Arc<dyn IdentityProvider>> = BTreeMap::new();
        providers.insert("google".to_owned(), Arc::new(Provider));
        let service = AuthService::new(
            providers,
            Arc::new(CounterTokens(AtomicUsize::new(0))),
            Arc::new(TestHasher),
            clock.clone(),
            AuthSettings::default(),
        );
        Fixture { service, clock }
    }

    const STATE: &str = "state-12345678";

    fn challenge() -> String {
        format!("{:0<43}", "verifier-1")
    }

    #[tokio::test]
    async fn start_stores_the_transaction_and_returns_the_url() {
        let fixture = fixture();
        let url = fixture
            .service
            .start(
                "google",
                "http://localhost:8080/auth/callback",
                &challenge(),
                STATE,
                ClientKind::Web,
            )
            .await
            .unwrap();
        assert!(url.starts_with("https://accounts.example.test/auth?state="));
        assert!(url.contains(STATE));
        assert!(url.contains("nonce="));
    }

    #[tokio::test]
    async fn start_rejects_a_disabled_provider() {
        let fixture = fixture();
        let error = fixture
            .service
            .start(
                "apple",
                "http://localhost:8080/auth/callback",
                &challenge(),
                STATE,
                ClientKind::Web,
            )
            .await;
        assert_eq!(error, Err(AuthError::InvalidRequest));
    }

    #[tokio::test]
    async fn start_rejects_a_redirect_outside_the_allowlist() {
        let fixture = fixture();
        let error = fixture
            .service
            .start(
                "google",
                "https://evil.example.test/auth",
                &challenge(),
                STATE,
                ClientKind::Web,
            )
            .await;
        assert_eq!(error, Err(AuthError::InvalidRedirect));
    }

    #[tokio::test]
    async fn start_rejects_a_short_challenge() {
        let fixture = fixture();
        let error = fixture
            .service
            .start(
                "google",
                "http://localhost:8080/auth/callback",
                "short",
                STATE,
                ClientKind::Web,
            )
            .await;
        assert_eq!(error, Err(AuthError::InvalidRequest));
    }

    async fn start_and_callback(fixture: &Fixture) -> CallbackOutcome {
        fixture
            .service
            .start(
                "google",
                "http://localhost:8080/auth/callback",
                &challenge(),
                STATE,
                ClientKind::Web,
            )
            .await
            .unwrap();
        fixture
            .service
            .callback("google", "provider-code", STATE)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn callback_issues_a_login_code_and_redirects_to_the_app() {
        let fixture = fixture();
        let outcome = start_and_callback(&fixture).await;
        assert_eq!(outcome.redirect_uri, "http://localhost:8080/auth/callback");
        assert!(outcome.login_code.starts_with("lc_"));
        assert_eq!(outcome.state, STATE);
    }

    #[tokio::test]
    async fn callback_rejects_an_unknown_state() {
        let fixture = fixture();
        let error = fixture
            .service
            .callback("google", "code", "unknown-state")
            .await;
        assert_eq!(error, Err(AuthError::InvalidState));
    }

    #[tokio::test]
    async fn callback_rejects_an_expired_transaction() {
        let fixture = fixture();
        fixture
            .service
            .start(
                "google",
                "http://localhost:8080/auth/callback",
                &challenge(),
                STATE,
                ClientKind::Web,
            )
            .await
            .unwrap();
        fixture.clock.0.fetch_add(11 * 60 * 1000, Ordering::SeqCst);
        let error = fixture
            .service
            .callback("google", "provider-code", STATE)
            .await;
        assert_eq!(error, Err(AuthError::InvalidState));
    }

    #[tokio::test]
    async fn callback_reports_a_provider_failure() {
        let clock = Arc::new(ManualClock(AtomicI64::new(0)));
        let mut providers: BTreeMap<String, Arc<dyn IdentityProvider>> = BTreeMap::new();
        providers.insert("google".to_owned(), Arc::new(FailingProvider));
        let service = AuthService::new(
            providers,
            Arc::new(CounterTokens(AtomicUsize::new(0))),
            Arc::new(TestHasher),
            clock,
            AuthSettings::default(),
        );
        let error = service
            .start(
                "google",
                "http://localhost:8080/auth/callback",
                &challenge(),
                STATE,
                ClientKind::Web,
            )
            .await;
        assert_eq!(error, Err(AuthError::ProviderUnavailable));
    }

    #[tokio::test]
    async fn exchange_creates_a_session_once() {
        let fixture = fixture();
        let outcome = start_and_callback(&fixture).await;
        let issued = fixture
            .service
            .exchange(&outcome.login_code, "verifier-1")
            .unwrap();
        assert_eq!(issued.client, ClientKind::Web);
        assert!(issued.expires_at_ms > issued.refresh_at_ms);
        assert_eq!(
            fixture.service.exchange(&outcome.login_code, "verifier-1"),
            Err(AuthError::NotFound)
        );
    }

    #[tokio::test]
    async fn exchange_rejects_a_wrong_verifier() {
        let fixture = fixture();
        let outcome = start_and_callback(&fixture).await;
        assert_eq!(
            fixture
                .service
                .exchange(&outcome.login_code, "wrong-verifier"),
            Err(AuthError::InvalidChallenge)
        );
    }

    #[tokio::test]
    async fn exchange_rejects_an_expired_login_code() {
        let fixture = fixture();
        let outcome = start_and_callback(&fixture).await;
        fixture.clock.0.fetch_add(61 * 1000, Ordering::SeqCst);
        assert_eq!(
            fixture.service.exchange(&outcome.login_code, "verifier-1"),
            Err(AuthError::NotFound)
        );
    }

    #[tokio::test]
    async fn session_refresh_and_logout() {
        let fixture = fixture();
        let outcome = start_and_callback(&fixture).await;
        let issued = fixture
            .service
            .exchange(&outcome.login_code, "verifier-1")
            .unwrap();
        let view = fixture.service.session(&issued.token).unwrap();
        assert_eq!(view.account, issued.account);
        assert_eq!(view.provider, "google");
        assert_eq!(view.peer_ref.as_str().len(), 32);

        let first_peer = view.peer_ref.clone();
        let refreshed = fixture.service.refresh(&issued.token).unwrap();
        assert_ne!(refreshed.token, issued.token);
        assert_eq!(
            fixture.service.session(&issued.token),
            Err(AuthError::NotFound)
        );
        let rotated = fixture.service.session(&refreshed.token).unwrap();
        assert_ne!(rotated.peer_ref, first_peer);

        fixture.service.logout(&refreshed.token);
        assert_eq!(
            fixture.service.session(&refreshed.token),
            Err(AuthError::NotFound)
        );
    }

    #[test]
    fn account_ids_are_stable_per_provider_subject() {
        let fixture = fixture();
        let first = fixture.service.account_for("google", "subject").unwrap();
        let second = fixture.service.account_for("google", "subject").unwrap();
        let other = fixture.service.account_for("apple", "subject").unwrap();
        assert_eq!(first, second);
        assert_ne!(first, other);
        assert!(first.as_str().starts_with("acc_"));
    }

    #[test]
    fn lists_every_supported_provider() {
        let fixture = fixture();
        let status = fixture.service.providers_status();
        assert_eq!(status.len(), PROVIDERS.len());
        assert!(status
            .iter()
            .any(|(id, enabled)| *id == "google" && *enabled));
        assert!(status
            .iter()
            .any(|(id, enabled)| *id == "apple" && !*enabled));
        assert_eq!(ClientKind::parse("native").unwrap(), ClientKind::Native);
        assert_eq!(ClientKind::parse("other"), Err(AuthError::InvalidRequest));
        let _ = AccountId::parse("acc_x").unwrap();
    }
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn router_fixture() -> (axum::Router, Arc<AuthService>) {
        let fixture = fixture();
        let service = Arc::new(fixture.service);
        (super::router(service.clone()), service)
    }

    async fn body_json(response: axum::response::Response) -> serde_json::Value {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn route_lists_providers() {
        let (app, _service) = router_fixture();
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/v1/auth/providers")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = body_json(response).await;
        let providers = body["providers"].as_array().unwrap();
        assert_eq!(providers.len(), 3);
        assert_eq!(providers[0]["id"], "google");
        assert_eq!(providers[0]["enabled"], true);
        assert_eq!(providers[1]["enabled"], false);
    }

    fn start_body(client: &str, redirect: &str) -> String {
        serde_json::json!({
            "provider": "google",
            "redirect_uri": redirect,
            "code_challenge": challenge(),
            "code_challenge_method": "S256",
            "state": STATE,
            "client": client,
        })
        .to_string()
    }

    #[tokio::test]
    async fn route_start_returns_the_authorization_url() {
        let (app, _service) = router_fixture();
        let response = app
            .oneshot(
                Request::post("/v1/auth/start")
                    .header("content-type", "application/json")
                    .body(Body::from(start_body(
                        "web",
                        "http://localhost:8080/auth/callback",
                    )))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = body_json(response).await;
        let url = body["authorization_url"].as_str().unwrap();
        assert!(url.starts_with("https://accounts.example.test/auth?state="));
        assert!(url.contains("nonce="));
    }

    #[tokio::test]
    async fn route_start_rejects_an_unsupported_method() {
        let (app, _service) = router_fixture();
        let body =
            start_body("web", "http://localhost:8080/auth/callback").replace("S256", "plain");
        let response = app
            .oneshot(
                Request::post("/v1/auth/start")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn route_exchange_sets_a_cookie_for_web() {
        let (app, service) = router_fixture();
        service
            .start(
                "google",
                "http://localhost:8080/auth/callback",
                &challenge(),
                STATE,
                ClientKind::Web,
            )
            .await
            .unwrap();
        let outcome = service.callback("google", "code", STATE).await.unwrap();
        let body = serde_json::json!({
            "login_code": outcome.login_code,
            "code_verifier": "verifier-1",
        })
        .to_string();
        let response = app
            .oneshot(
                Request::post("/v1/auth/exchange")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let cookie = response
            .headers()
            .get(axum::http::header::SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        assert!(cookie.starts_with("__Host-pekwaab_session="));
        assert!(cookie.contains("HttpOnly"));
        let body = body_json(response).await;
        assert!(body["session_token"].is_null());
        assert!(body["account"]["account_id"].as_str().unwrap().len() > 4);
    }

    #[tokio::test]
    async fn route_exchange_returns_a_token_for_native() {
        let (app, service) = router_fixture();
        service
            .start(
                "google",
                "pekwaab://auth",
                &challenge(),
                STATE,
                ClientKind::Native,
            )
            .await
            .unwrap();
        let outcome = service.callback("google", "code", STATE).await.unwrap();
        let body = serde_json::json!({
            "login_code": outcome.login_code,
            "code_verifier": "verifier-1",
        })
        .to_string();
        let response = app
            .oneshot(
                Request::post("/v1/auth/exchange")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert!(response
            .headers()
            .get(axum::http::header::SET_COOKIE)
            .is_none());
        let body = body_json(response).await;
        assert!(body["session_token"].as_str().unwrap().len() >= 64);
    }
}
