//! Searches places by text.

use crate::entities::{GeoBox, Place};
use crate::ports::PlaceSearchProvider;
use crate::DomainError;

pub const MIN_QUERY_CHARS: usize = 2;
pub const MAX_QUERY_CHARS: usize = 120;
pub const MAX_RESULTS: usize = 20;

pub struct SearchPlaces<'a> {
    pub provider: &'a dyn PlaceSearchProvider,
}

impl SearchPlaces<'_> {
    /// Validates the query and limit, delegates to the provider and validates every result.
    pub fn execute(
        &self,
        query: &str,
        bbox: Option<GeoBox>,
        limit: usize,
    ) -> Result<Vec<Place>, DomainError> {
        let query = query.trim();
        let length = query.chars().count();
        if !(MIN_QUERY_CHARS..=MAX_QUERY_CHARS).contains(&length) {
            return Err(DomainError::Validation(format!(
                "query must be {MIN_QUERY_CHARS}..={MAX_QUERY_CHARS} characters"
            )));
        }
        if limit == 0 || limit > MAX_RESULTS {
            return Err(DomainError::Validation(format!(
                "limit must be in [1, {MAX_RESULTS}]"
            )));
        }
        if let Some(bbox) = bbox {
            bbox.validate()?;
        }
        let places = self.provider.search(query, bbox, limit)?;
        for place in &places {
            place.validate()?;
        }
        Ok(places.into_iter().take(limit).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::PlaceKind;

    struct Fake(Vec<Place>);

    impl PlaceSearchProvider for Fake {
        fn search(
            &self,
            _query: &str,
            _bbox: Option<GeoBox>,
            _limit: usize,
        ) -> Result<Vec<Place>, DomainError> {
            Ok(self.0.clone())
        }
    }

    fn place() -> Place {
        Place {
            id: "1".into(),
            name: "Posto Ipiranga".into(),
            kind: PlaceKind::Fuel,
            lat: -23.5,
            lon: -46.6,
            address: None,
        }
    }

    fn provider() -> Fake {
        Fake(vec![place()])
    }

    #[test]
    fn searches_and_validates_results() {
        let results = SearchPlaces {
            provider: &provider(),
        }
        .execute("posto", None, 5)
        .unwrap();
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn rejects_short_queries_and_bad_limits() {
        let provider = provider();
        let use_case = SearchPlaces {
            provider: &provider,
        };
        assert!(use_case.execute("a", None, 5).is_err());
        assert!(use_case.execute("posto", None, 0).is_err());
        assert!(use_case.execute("posto", None, 100).is_err());
    }

    #[test]
    fn rejects_invalid_boxes() {
        let provider = provider();
        let bbox = GeoBox {
            min_lat: 1.0,
            min_lon: 0.0,
            max_lat: -1.0,
            max_lon: 1.0,
        };
        assert!(SearchPlaces {
            provider: &provider
        }
        .execute("posto", Some(bbox), 5)
        .is_err());
    }
}
