//! Standard base32 geohash cells used as swarm identifiers.
//!
//! Precision 4 is roughly 39 km × 19.5 km, 5 is 4.9 km × 4.9 km, 6 is 1.2 km × 0.6 km and 7 is
//! 153 m × 153 m. Peer swarms use a precision chosen from local density instead of a fixed radius.

use serde::{Deserialize, Serialize};

use crate::DomainError;

const BASE32: &[u8] = b"0123456789bcdefghjkmnpqrstuvwxyz";

/// Lowest precision used for rural swarms (about 39 km).
pub const MIN_GEOHASH_PRECISION: u8 = 4;
/// Highest precision used for dense urban swarms (about 150 m).
pub const MAX_GEOHASH_PRECISION: u8 = 7;

/// Encodes a coordinate into a geohash of `precision` characters.
pub fn encode(lat: f64, lon: f64, precision: u8) -> Result<String, DomainError> {
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return Err(DomainError::Validation(
            "geohash coordinates out of range".into(),
        ));
    }
    if !(1..=12).contains(&precision) {
        return Err(DomainError::Validation(
            "geohash precision must be 1..=12".into(),
        ));
    }
    let mut lat_range = (-90.0, 90.0);
    let mut lon_range = (-180.0, 180.0);
    let mut hash = String::with_capacity(precision as usize);
    let mut bits = 0u8;
    let mut value = 0u8;
    let mut even = true;
    while hash.len() < precision as usize {
        if even {
            let mid = (lon_range.0 + lon_range.1) / 2.0;
            if lon >= mid {
                value = value * 2 + 1;
                lon_range.0 = mid;
            } else {
                value *= 2;
                lon_range.1 = mid;
            }
        } else {
            let mid = (lat_range.0 + lat_range.1) / 2.0;
            if lat >= mid {
                value = value * 2 + 1;
                lat_range.0 = mid;
            } else {
                value *= 2;
                lat_range.1 = mid;
            }
        }
        even = !even;
        bits += 1;
        if bits == 5 {
            hash.push(BASE32[value as usize] as char);
            bits = 0;
            value = 0;
        }
    }
    Ok(hash)
}

/// Decodes a geohash into `(min_lat, min_lon, max_lat, max_lon)`.
pub fn bounds(hash: &str) -> Result<(f64, f64, f64, f64), DomainError> {
    if hash.is_empty() || hash.len() > 12 {
        return Err(DomainError::Validation(
            "geohash must be 1..=12 characters".into(),
        ));
    }
    let mut lat_range = (-90.0, 90.0);
    let mut lon_range = (-180.0, 180.0);
    let mut even = true;
    for character in hash.chars() {
        let index = BASE32
            .iter()
            .position(|candidate| *candidate as char == character.to_ascii_lowercase())
            .ok_or_else(|| {
                DomainError::Validation(format!("invalid geohash character {character}"))
            })?;
        for shift in (0..5).rev() {
            let bit = (index >> shift) & 1 == 1;
            if even {
                let mid = (lon_range.0 + lon_range.1) / 2.0;
                if bit {
                    lon_range.0 = mid;
                } else {
                    lon_range.1 = mid;
                }
            } else {
                let mid = (lat_range.0 + lat_range.1) / 2.0;
                if bit {
                    lat_range.0 = mid;
                } else {
                    lat_range.1 = mid;
                }
            }
            even = !even;
        }
    }
    Ok((lat_range.0, lon_range.0, lat_range.1, lon_range.1))
}

/// Human readable cell size used by the UI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeohashCell {
    pub hash: String,
    pub precision: u8,
    pub center_lat: f64,
    pub center_lon: f64,
}

pub fn cell_at(lat: f64, lon: f64, precision: u8) -> Result<GeohashCell, DomainError> {
    let hash = encode(lat, lon, precision)?;
    let (min_lat, min_lon, max_lat, max_lon) = bounds(&hash)?;
    Ok(GeohashCell {
        hash,
        precision,
        center_lat: (min_lat + max_lat) / 2.0,
        center_lon: (min_lon + max_lon) / 2.0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_known_prefixes() {
        assert_eq!(encode(0.0, 0.0, 1).unwrap(), "s");
        assert_eq!(encode(0.0, 0.0, 5).unwrap(), "s0000");
        let sao_paulo = encode(-23.5505, -46.6333, 6).unwrap();
        assert_eq!(sao_paulo.len(), 6);
        let (min_lat, min_lon, max_lat, max_lon) = bounds(&sao_paulo).unwrap();
        assert!((min_lat..=max_lat).contains(&-23.5505));
        assert!((min_lon..=max_lon).contains(&-46.6333));
    }

    #[test]
    fn finer_cells_nest_inside_coarser_ones() {
        let coarse = encode(-23.55, -46.63, 5).unwrap();
        let fine = encode(-23.55, -46.63, 7).unwrap();
        assert!(fine.starts_with(&coarse));
    }

    #[test]
    fn rejects_bad_inputs() {
        assert!(encode(91.0, 0.0, 5).is_err());
        assert!(encode(0.0, 0.0, 0).is_err());
        assert!(bounds("").is_err());
        assert!(bounds("a!").is_err());
    }
}
