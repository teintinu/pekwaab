//! Search service (port 8086): text search over places.

use std::sync::Arc;

use axum::{
    extract::{Query, State as AxumState},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use pekwaab_domain::entities::GeoBox;
use pekwaab_domain::ports::PlaceSearchProvider;
use pekwaab_domain::use_cases::SearchPlaces;
use pekwaab_http::{health, parse_bbox, to_response};
use serde::Deserialize;

#[derive(Clone)]
pub struct State {
    pub places: Arc<dyn PlaceSearchProvider>,
}

impl State {
    pub fn new(places: Arc<dyn PlaceSearchProvider>) -> Self {
        Self { places }
    }
}

pub fn router(state: State) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/search", get(search))
        .with_state(state)
}

#[derive(Debug, Deserialize)]
struct SearchQuery {
    q: String,
    #[serde(default)]
    bbox: Option<String>,
    #[serde(default)]
    limit: Option<usize>,
}

async fn search(AxumState(state): AxumState<State>, Query(query): Query<SearchQuery>) -> Response {
    let bbox = match query.bbox.as_deref() {
        Some(raw) => match parse_bbox(raw) {
            Ok((min_lat, min_lon, max_lat, max_lon)) => Some(GeoBox {
                min_lat,
                min_lon,
                max_lat,
                max_lon,
            }),
            Err(error) => return to_response(error),
        },
        None => None,
    };
    let limit = query.limit.unwrap_or(10);
    let provider = state.places.clone();
    let text = query.q;
    let result = tokio::task::spawn_blocking(move || {
        SearchPlaces {
            provider: provider.as_ref(),
        }
        .execute(&text, bbox, limit)
    })
    .await;
    match result {
        Ok(Ok(places)) => Json(places).into_response(),
        Ok(Err(error)) => to_response(error),
        Err(join_error) => to_response(pekwaab_domain::DomainError::Upstream(
            join_error.to_string(),
        )),
    }
}
