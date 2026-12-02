//! Shared HTTP plumbing for the Pekwaab services.
//!
//! This crate holds transport concerns only: the public health payload, the `bbox` query parser and
//! the JSON error envelope from `docs/API.md`. Business rules stay in `pekwaab-domain`; no route,
//! state or adapter lives here.

use std::time::Duration;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use pekwaab_domain::{DomainError, DomainResult};
use serde::{Deserialize, Serialize};

/// Budget for one service-to-service call before it is reported as an upstream failure.
pub const UPSTREAM_TIMEOUT: Duration = Duration::from_secs(5);

/// Builds the HTTP client used by charging and the gateway for internal calls.
pub fn upstream_client() -> Result<reqwest::Client, reqwest::Error> {
    reqwest::Client::builder()
        .timeout(UPSTREAM_TIMEOUT)
        .user_agent(concat!("pekwaab/", env!("CARGO_PKG_VERSION")))
        .build()
}

/// The `GET /health` payload every service exposes.
#[derive(Debug, Serialize)]
pub struct Health {
    pub status: &'static str,
    pub version: &'static str,
}

/// Readiness handler shared by all services.
pub async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

/// `?bbox=minLon,minLat,maxLon,maxLat` as documented in `docs/API.md`.
#[derive(Debug, Deserialize)]
pub struct BboxQuery {
    pub bbox: String,
}

/// Parses a bbox query into `(min_lat, min_lon, max_lat, max_lon)`.
///
/// The messages are part of the public contract and are preserved verbatim.
pub fn parse_bbox(raw: &str) -> DomainResult<(f64, f64, f64, f64)> {
    let values: Vec<f64> = raw
        .split(',')
        .map(|part| part.trim().parse::<f64>())
        .collect::<Result<_, _>>()
        .map_err(|_| DomainError::Validation("bbox must be minLon,minLat,maxLon,maxLat".into()))?;
    if values.len() != 4 {
        return Err(DomainError::Validation("bbox must have four values".into()));
    }
    let (min_lon, min_lat, max_lon, max_lat) = (values[0], values[1], values[2], values[3]);
    if min_lat > max_lat || min_lon > max_lon {
        return Err(DomainError::Validation("bbox min must be <= max".into()));
    }
    Ok((min_lat, min_lon, max_lat, max_lon))
}

/// HTTP status for a domain error, matching the v0.0.1 contract.
pub fn status_for(error: &DomainError) -> StatusCode {
    match error {
        DomainError::Validation(_) => StatusCode::BAD_REQUEST,
        DomainError::NotFound(_) => StatusCode::NOT_FOUND,
        DomainError::Conflict(_) => StatusCode::CONFLICT,
        DomainError::Upstream(_) => StatusCode::BAD_GATEWAY,
    }
}

/// Serializes the documented `{"error":"message"}` envelope.
pub fn error_response(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(serde_json::json!({ "error": message.into() }))).into_response()
}

/// Maps a domain error to its status and the documented error envelope.
pub fn to_response(error: DomainError) -> Response {
    error_response(status_for(&error), error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bbox_in_lon_lat_order() {
        let (min_lat, min_lon, max_lat, max_lon) =
            parse_bbox("-47.2,-24.0,-46.0,-22.5").expect("bbox");
        assert_eq!(min_lat, -24.0);
        assert_eq!(min_lon, -47.2);
        assert_eq!(max_lat, -22.5);
        assert_eq!(max_lon, -46.0);
    }

    #[test]
    fn rejects_malformed_bboxes_with_the_contract_messages() {
        assert_eq!(
            parse_bbox("north,south").unwrap_err(),
            DomainError::Validation("bbox must be minLon,minLat,maxLon,maxLat".into())
        );
        assert_eq!(
            parse_bbox("1,2,3").unwrap_err(),
            DomainError::Validation("bbox must have four values".into())
        );
        assert_eq!(
            parse_bbox("2,2,1,1").unwrap_err(),
            DomainError::Validation("bbox min must be <= max".into())
        );
    }

    #[test]
    fn maps_domain_errors_to_the_documented_statuses() {
        assert_eq!(
            status_for(&DomainError::Validation("x".into())),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            status_for(&DomainError::NotFound("x".into())),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            status_for(&DomainError::Conflict("x".into())),
            StatusCode::CONFLICT
        );
        assert_eq!(
            status_for(&DomainError::Upstream("x".into())),
            StatusCode::BAD_GATEWAY
        );
    }
}
