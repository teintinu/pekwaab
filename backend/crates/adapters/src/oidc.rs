//! `openidconnect` adapter for the login flow (`plan/API.md` §3).
//!
//! The server is a confidential client: discovery happens once at boot, the
//! authorization URL carries a state, a nonce and a PKCE challenge, and the
//! callback validates the ID token against the stored nonce.

use openidconnect::core::{CoreClient, CoreProviderMetadata, CoreResponseType};
use openidconnect::{
    AuthenticationFlow, AuthorizationCode, ClientId, ClientSecret, CsrfToken, EndpointMaybeSet,
    EndpointNotSet, EndpointSet, IssuerUrl, Nonce, PkceCodeChallenge, PkceCodeVerifier,
    RedirectUrl, TokenResponse,
};
use pekwaab_domain::auth::{AuthError, Authorization, AuthorizeRequest, IdentityProvider, Subject};
use pekwaab_domain::seed::BoxFuture;

/// Client type produced by discovery: authorization URL known, token URL maybe
/// set from metadata, everything else unused by this flow.
type ProviderClient = CoreClient<
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointMaybeSet,
    EndpointMaybeSet,
>;

/// One configured OIDC provider.
pub struct OidcProvider {
    client: ProviderClient,
    http: openidconnect::reqwest::Client,
}

impl OidcProvider {
    /// Discover the provider metadata and build the confidential client.
    ///
    /// # Errors
    /// Returns [`AuthError::ProviderUnavailable`] when the provider cannot be
    /// reached or its metadata/redirect URI is invalid.
    pub async fn connect(
        issuer: &str,
        client_id: &str,
        client_secret: &str,
        redirect_uri: &str,
    ) -> Result<Self, AuthError> {
        let http = openidconnect::reqwest::ClientBuilder::new()
            // Following redirects would open the client to SSRF.
            .redirect(openidconnect::reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| AuthError::ProviderUnavailable)?;
        let issuer =
            IssuerUrl::new(issuer.to_owned()).map_err(|_| AuthError::ProviderUnavailable)?;
        let metadata = CoreProviderMetadata::discover_async(issuer, &http)
            .await
            .map_err(|_| AuthError::ProviderUnavailable)?;
        let client = CoreClient::from_provider_metadata(
            metadata,
            ClientId::new(client_id.to_owned()),
            Some(ClientSecret::new(client_secret.to_owned())),
        )
        .set_redirect_uri(
            RedirectUrl::new(redirect_uri.to_owned())
                .map_err(|_| AuthError::ProviderUnavailable)?,
        );
        Ok(Self { client, http })
    }
}

impl IdentityProvider for OidcProvider {
    fn authorization_url<'a>(
        &'a self,
        request: AuthorizeRequest,
    ) -> BoxFuture<'a, Result<Authorization, AuthError>> {
        Box::pin(async move {
            let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
            let state = request.state;
            let nonce = request.nonce;
            let (url, _, _) = self
                .client
                .authorize_url(
                    AuthenticationFlow::<CoreResponseType>::AuthorizationCode,
                    move || CsrfToken::new(state),
                    move || Nonce::new(nonce),
                )
                .set_pkce_challenge(challenge)
                .url();
            Ok(Authorization {
                url: url.to_string(),
                verifier: verifier.secret().to_owned(),
            })
        })
    }

    fn exchange<'a>(
        &'a self,
        code: String,
        nonce: String,
        verifier: String,
    ) -> BoxFuture<'a, Result<Subject, AuthError>> {
        Box::pin(async move {
            let token = self
                .client
                .exchange_code(AuthorizationCode::new(code))
                .map_err(|_| AuthError::InvalidToken)?
                .set_pkce_verifier(PkceCodeVerifier::new(verifier))
                .request_async(&self.http)
                .await
                .map_err(|_| AuthError::InvalidToken)?;
            let id_token = token.id_token().ok_or(AuthError::InvalidToken)?;
            let verifier = self.client.id_token_verifier();
            let claims = id_token
                .claims(&verifier, &Nonce::new(nonce))
                .map_err(|_| AuthError::InvalidToken)?;
            Subject::new(claims.subject().as_str()).map_err(|_| AuthError::InvalidToken)
        })
    }
}
