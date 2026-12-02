//! Place search adapters.
//!
//! [`StaticPlaces`] keeps tests and demos offline; [`NominatimSearch`] talks to a Nominatim/Photon
//! compatible `/search` endpoint. Both implement the same domain port.

mod amenities;

pub use amenities::{parse_overpass_json, OverpassAmenities, StaticAmenities};

use pekwaab_domain::entities::{GeoBox, Place, PlaceKind};
use pekwaab_domain::ports::PlaceSearchProvider;
use pekwaab_domain::DomainError;
use serde::Deserialize;

/// A tiny in-memory place list around São Paulo.
#[derive(Debug, Clone)]
pub struct StaticPlaces {
    places: Vec<Place>,
}

impl Default for StaticPlaces {
    fn default() -> Self {
        Self::new()
    }
}

impl StaticPlaces {
    pub fn new() -> Self {
        let place = |id: &str, name: &str, kind: PlaceKind, lat: f64, lon: f64| Place {
            id: id.into(),
            name: name.into(),
            kind,
            lat,
            lon,
            address: None,
        };
        Self {
            places: vec![
                place("p1", "Posto Ipiranga", PlaceKind::Fuel, -23.5614, -46.6559),
                place(
                    "p2",
                    "Recarga Paulista",
                    PlaceKind::Charging,
                    -23.5876,
                    -46.6576,
                ),
                place("p3", "Padaria Real", PlaceKind::Food, -23.5505, -46.6333),
                place(
                    "p4",
                    "Shopping Eldorado",
                    PlaceKind::Shop,
                    -23.5720,
                    -46.6950,
                ),
            ],
        }
    }
}

impl PlaceSearchProvider for StaticPlaces {
    fn search(
        &self,
        query: &str,
        bbox: Option<GeoBox>,
        limit: usize,
    ) -> Result<Vec<Place>, DomainError> {
        let needle = query.to_lowercase();
        Ok(self
            .places
            .iter()
            .filter(|place| place.name.to_lowercase().contains(&needle))
            .filter(|place| {
                bbox.is_none_or(|area| area.contains(pekwab_point(place.lat, place.lon)))
            })
            .take(limit)
            .cloned()
            .collect())
    }
}

fn pekwab_point(lat: f64, lon: f64) -> pekwaab_domain::entities::GeoPoint {
    pekwaab_domain::entities::GeoPoint {
        lat,
        lon,
        altitude_m: None,
        timestamp_ms: 0,
    }
}

/// Nominatim client (blocking; call it from a blocking context).
pub struct NominatimSearch {
    base_url: String,
    client: reqwest::blocking::Client,
}

impl NominatimSearch {
    pub fn new(base_url: impl Into<String>) -> Result<Self, DomainError> {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            // Nominatim's usage policy requires an identifying user agent.
            .user_agent(concat!(
                "pekwaab/",
                env!("CARGO_PKG_VERSION"),
                " (https://example.org/pekwaab)"
            ))
            .build()
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        Ok(Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            client,
        })
    }
}

impl PlaceSearchProvider for NominatimSearch {
    fn search(
        &self,
        query: &str,
        bbox: Option<GeoBox>,
        limit: usize,
    ) -> Result<Vec<Place>, DomainError> {
        let mut params: Vec<(String, String)> = vec![
            ("q".into(), query.to_string()),
            ("format".into(), "jsonv2".into()),
            ("limit".into(), limit.to_string()),
        ];
        if let Some(area) = bbox {
            params.push((
                "viewbox".into(),
                format!(
                    "{},{},{},{}",
                    area.min_lon, area.max_lat, area.max_lon, area.min_lat
                ),
            ));
            params.push(("bounded".into(), "1".into()));
        }
        let request = self
            .client
            .get(format!("{}/search", self.base_url))
            .query(&params);
        let response = request
            .send()
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        let status = response.status();
        let body = response
            .text()
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        if !status.is_success() {
            return Err(DomainError::Upstream(format!(
                "Nominatim returned {status}"
            )));
        }
        parse_nominatim_json(&body)
    }
}

#[derive(Debug, Deserialize)]
struct NominatimPlace {
    place_id: u64,
    lat: String,
    lon: String,
    display_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    r#type: Option<String>,
}

/// Parses a Nominatim `jsonv2` answer.
pub fn parse_nominatim_json(body: &str) -> Result<Vec<Place>, DomainError> {
    let rows: Vec<NominatimPlace> = serde_json::from_str(body)
        .map_err(|error| DomainError::Upstream(format!("invalid Nominatim answer: {error}")))?;
    let mut places = Vec::with_capacity(rows.len());
    for row in rows {
        let lat = row
            .lat
            .parse::<f64>()
            .map_err(|_| DomainError::Upstream("invalid latitude".into()))?;
        let lon = row
            .lon
            .parse::<f64>()
            .map_err(|_| DomainError::Upstream("invalid longitude".into()))?;
        let name = row
            .name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| {
                row.display_name
                    .split(',')
                    .next()
                    .unwrap_or("Unnamed")
                    .trim()
                    .to_string()
            });
        let category = row.category.unwrap_or_default().to_lowercase();
        let kind = match category.as_str() {
            "fuel" => PlaceKind::Fuel,
            "amenity" if row.r#type.as_deref() == Some("charging_station") => PlaceKind::Charging,
            "amenity" if row.r#type.as_deref() == Some("parking") => PlaceKind::Parking,
            "amenity" if row.r#type.as_deref() == Some("restaurant") => PlaceKind::Food,
            "tourism" => PlaceKind::Attraction,
            "shop" => PlaceKind::Shop,
            _ => PlaceKind::Other,
        };
        let place = Place {
            id: row.place_id.to_string(),
            name,
            kind,
            lat,
            lon,
            address: Some(row.display_name),
        };
        place.validate()?;
        places.push(place);
    }
    Ok(places)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_search_filters_by_text_and_box() {
        let provider = StaticPlaces::new();
        let results = provider.search("posto", None, 10).unwrap();
        assert_eq!(results.len(), 1);
        let bbox = GeoBox {
            min_lat: -24.0,
            min_lon: -47.0,
            max_lat: -23.0,
            max_lon: -46.0,
        };
        assert_eq!(provider.search("pa", Some(bbox), 10).unwrap().len(), 2);
    }

    #[test]
    fn parses_nominatim_rows() {
        let body = r#"[
      {"place_id": 1, "lat": "-23.5", "lon": "-46.6", "display_name": "Posto X, São Paulo",
       "name": "Posto X", "category": "fuel", "type": "fuel"},
      {"place_id": 2, "lat": "-23.4", "lon": "-46.5", "display_name": "Café Y, Centro",
       "category": "amenity", "type": "restaurant"}
    ]"#;
        let places = parse_nominatim_json(body).unwrap();
        assert_eq!(places.len(), 2);
        assert_eq!(places[0].kind, PlaceKind::Fuel);
        assert_eq!(places[1].name, "Café Y");
        assert_eq!(places[1].kind, PlaceKind::Food);
    }

    #[test]
    fn rejects_broken_rows() {
        assert!(parse_nominatim_json("{}").is_err());
        assert!(
            parse_nominatim_json(r#"[{"place_id":1,"lat":"x","lon":"0","display_name":"a"}]"#)
                .is_err()
        );
    }
}
