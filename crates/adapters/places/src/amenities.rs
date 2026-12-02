//! Amenity adapters for "next stops": a static demo list and an Overpass (OpenStreetMap) query.

use pekwaab_domain::entities::{PlaceCandidate, PlaceCategory};
use pekwaab_domain::ports::AmenityProvider;
use pekwaab_domain::DomainError;
use serde::Deserialize;

/// In-memory amenities used when no Overpass endpoint is configured or it fails.
#[derive(Debug, Clone, Default)]
pub struct StaticAmenities {
    places: Vec<PlaceCandidate>,
}

impl StaticAmenities {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_places(places: Vec<PlaceCandidate>) -> Self {
        Self { places }
    }

    /// Demo data around São Paulo, close to the straight-line demo route.
    pub fn demo() -> Self {
        let place =
            |id: &str, name: &str, category: PlaceCategory, lat: f64, lon: f64| PlaceCandidate {
                id: id.into(),
                name: name.into(),
                category,
                lat,
                lon,
            };
        Self::with_places(vec![
            place(
                "demo-fuel-1",
                "Posto Ipiranga",
                PlaceCategory::Fuel,
                -23.548,
                -46.62,
            ),
            place(
                "demo-fuel-2",
                "Shell Marginal",
                PlaceCategory::Fuel,
                -23.52,
                -46.58,
            ),
            place(
                "demo-charger-1",
                "Eletroposto Shopping",
                PlaceCategory::Charging,
                -23.545,
                -46.61,
            ),
            place(
                "demo-charger-2",
                "Recarga Centro",
                PlaceCategory::Charging,
                -23.51,
                -46.57,
            ),
            place(
                "demo-hotel-1",
                "Hotel Paulista",
                PlaceCategory::Lodging,
                -23.54,
                -46.60,
            ),
            place(
                "demo-hotel-2",
                "Pousada Bela Vista",
                PlaceCategory::Lodging,
                -23.50,
                -46.55,
            ),
            place(
                "demo-food-1",
                "Restaurante da Esquina",
                PlaceCategory::Food,
                -23.542,
                -46.605,
            ),
            place(
                "demo-food-2",
                "Café Central",
                PlaceCategory::Food,
                -23.53,
                -46.59,
            ),
            place(
                "demo-toilet-1",
                "Banheiro Posto Ipiranga",
                PlaceCategory::Restroom,
                -23.547,
                -46.618,
            ),
            place(
                "demo-toilet-2",
                "Banheiro Praça",
                PlaceCategory::Restroom,
                -23.51,
                -46.56,
            ),
        ])
    }
}

impl AmenityProvider for StaticAmenities {
    fn candidates(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<PlaceCandidate>, DomainError> {
        Ok(self
            .places
            .iter()
            .filter(|place| {
                place.lat >= min_lat
                    && place.lat <= max_lat
                    && place.lon >= min_lon
                    && place.lon <= max_lon
            })
            .cloned()
            .collect())
    }
}

/// OpenStreetMap amenities queried through Overpass.
pub struct OverpassAmenities {
    url: String,
    client: reqwest::blocking::Client,
}

const QUERY: &str = r#"
[out:json][timeout:25];
(
  node["amenity"~"^(fuel|charging_station|restaurant|cafe|fast_food|toilets|hotel|motel|guest_house|hostel)$"]({min_lat},{min_lon},{max_lat},{max_lon});
  way["amenity"~"^(fuel|charging_station|restaurant|cafe|fast_food|toilets|hotel|motel|guest_house|hostel)$"]({min_lat},{min_lon},{max_lat},{max_lon});
);
out center tags;
"#;

impl OverpassAmenities {
    pub fn new(url: impl Into<String>) -> Result<Self, DomainError> {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        Ok(Self {
            url: url.into(),
            client,
        })
    }
}

#[derive(Debug, Deserialize)]
struct OverpassResponse {
    #[serde(default)]
    elements: Vec<OverpassElement>,
}

#[derive(Debug, Deserialize)]
struct OverpassElement {
    #[serde(rename = "type")]
    kind: String,
    id: i64,
    #[serde(default)]
    lat: Option<f64>,
    #[serde(default)]
    lon: Option<f64>,
    #[serde(default)]
    center: Option<OverpassCenter>,
    #[serde(default)]
    tags: OverpassTags,
}

#[derive(Debug, Deserialize)]
struct OverpassCenter {
    lat: f64,
    lon: f64,
}

#[derive(Debug, Default, Deserialize)]
struct OverpassTags {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    amenity: Option<String>,
}

impl AmenityProvider for OverpassAmenities {
    fn candidates(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<PlaceCandidate>, DomainError> {
        let query = QUERY
            .replace("{min_lat}", &min_lat.to_string())
            .replace("{min_lon}", &min_lon.to_string())
            .replace("{max_lat}", &max_lat.to_string())
            .replace("{max_lon}", &max_lon.to_string());
        let response = self
            .client
            .post(&self.url)
            .form(&[("data", query.as_str())])
            .send()
            .and_then(reqwest::blocking::Response::error_for_status)
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        let body = response
            .text()
            .map_err(|error| DomainError::Upstream(error.to_string()))?;
        parse_overpass_json(&body)
    }
}

/// Parses an Overpass `out center tags` response, ignoring unsupported amenities.
pub fn parse_overpass_json(body: &str) -> Result<Vec<PlaceCandidate>, DomainError> {
    let parsed: OverpassResponse =
        serde_json::from_str(body).map_err(|error| DomainError::Upstream(error.to_string()))?;
    let mut places = Vec::new();
    for element in parsed.elements {
        let Some(category) = element.tags.amenity.as_deref().and_then(category_of) else {
            continue;
        };
        let Some((lat, lon)) = element
            .center
            .map(|center| (center.lat, center.lon))
            .or_else(|| element.lat.zip(element.lon))
        else {
            continue;
        };
        let name = element
            .tags
            .name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| category_name(category).to_string());
        places.push(PlaceCandidate {
            id: format!("{}/{}", element.kind, element.id),
            name,
            category,
            lat,
            lon,
        });
    }
    Ok(places)
}

fn category_of(amenity: &str) -> Option<PlaceCategory> {
    match amenity {
        "fuel" => Some(PlaceCategory::Fuel),
        "charging_station" => Some(PlaceCategory::Charging),
        "hotel" | "motel" | "guest_house" | "hostel" => Some(PlaceCategory::Lodging),
        "restaurant" | "cafe" | "fast_food" => Some(PlaceCategory::Food),
        "toilets" => Some(PlaceCategory::Restroom),
        _ => None,
    }
}

fn category_name(category: PlaceCategory) -> &'static str {
    match category {
        PlaceCategory::Fuel => "Fuel station",
        PlaceCategory::Charging => "Charging station",
        PlaceCategory::Lodging => "Lodging",
        PlaceCategory::Food => "Food",
        PlaceCategory::Restroom => "Restroom",
        PlaceCategory::PlannedStop => "Planned stop",
        PlaceCategory::Other => "Place",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nodes_and_ways_and_skips_unknown_amenities() {
        let body = r#"{
          "elements": [
            {"type":"node","id":1,"lat":-23.5,"lon":-46.6,
             "tags":{"amenity":"fuel","name":"Posto A"}},
            {"type":"way","id":2,"center":{"lat":-23.4,"lon":-46.5},
             "tags":{"amenity":"hotel","name":"Hotel B"}},
            {"type":"node","id":3,"lat":-23.3,"lon":-46.4,
             "tags":{"amenity":"bank","name":"Bank"}},
            {"type":"node","id":4,"lat":-23.2,"lon":-46.3,
             "tags":{"amenity":"toilets"}}
          ]
        }"#;
        let places = parse_overpass_json(body).unwrap();
        assert_eq!(places.len(), 3);
        assert_eq!(places[0].category, PlaceCategory::Fuel);
        assert_eq!(places[1].category, PlaceCategory::Lodging);
        assert_eq!(places[2].name, "Restroom");
    }

    #[test]
    fn static_amenities_filter_by_bbox() {
        let amenities = StaticAmenities::demo();
        let all = amenities.candidates(-90.0, -180.0, 90.0, 180.0).unwrap();
        assert!(!all.is_empty());
        let none = amenities.candidates(10.0, 10.0, 11.0, 11.0).unwrap();
        assert!(none.is_empty());
    }
}
