//! Chooses the geohash cell size of a peer swarm from the number of vehicles in it.
//!
//! Dense cities get smaller cells (fewer peers each) and empty highways keep large cells, so every
//! vehicle only maintains a handful of WebRTC connections while still covering the same road.

use crate::entities::{cell_at, GeohashCell, MAX_GEOHASH_PRECISION, MIN_GEOHASH_PRECISION};
use crate::DomainError;

/// Peers a cell aims to keep.
pub const TARGET_PEERS: u32 = 8;
/// At or above this count the cell splits into four children.
pub const SPLIT_AT: u32 = 16;
/// At or below this count the cell merges with its parent.
pub const MERGE_AT: u32 = 4;
/// Minimum time between two resizes, avoiding oscillation at a threshold.
pub const HYSTERESIS_MS: u64 = 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellAction {
    Keep,
    Split,
    Merge,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CellDecision {
    pub cell: GeohashCell,
    pub action: CellAction,
    pub peer_count: u32,
}

/// Pure density policy; the signaling service owns membership and calls this on joins.
#[derive(Debug, Default, Clone, Copy)]
pub struct AdaptiveSwarmRegion;

impl AdaptiveSwarmRegion {
    pub fn decide(
        &self,
        lat: f64,
        lon: f64,
        precision: u8,
        peer_count: u32,
        last_change_ms: u64,
        now_ms: u64,
    ) -> Result<CellDecision, DomainError> {
        if !(MIN_GEOHASH_PRECISION..=MAX_GEOHASH_PRECISION).contains(&precision) {
            return Err(DomainError::Validation(format!(
                "precision must be {MIN_GEOHASH_PRECISION}..={MAX_GEOHASH_PRECISION}"
            )));
        }
        let elapsed = now_ms.saturating_sub(last_change_ms);
        let ready = elapsed >= HYSTERESIS_MS;
        let action = if ready && peer_count >= SPLIT_AT && precision < MAX_GEOHASH_PRECISION {
            CellAction::Split
        } else if ready && peer_count <= MERGE_AT && precision > MIN_GEOHASH_PRECISION {
            CellAction::Merge
        } else {
            CellAction::Keep
        };
        let next_precision = match action {
            CellAction::Split => precision + 1,
            CellAction::Merge => precision - 1,
            CellAction::Keep => precision,
        };
        let cell = cell_at(lat, lon, next_precision)?;
        Ok(CellDecision {
            cell,
            action,
            peer_count,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decide(peers: u32, precision: u8, last: u64, now: u64) -> CellDecision {
        AdaptiveSwarmRegion
            .decide(-23.55, -46.63, precision, peers, last, now)
            .unwrap()
    }

    #[test]
    fn splits_a_dense_city_into_smaller_cells() {
        let decision = decide(SPLIT_AT, 5, 0, HYSTERESIS_MS);
        assert_eq!(decision.action, CellAction::Split);
        assert_eq!(decision.cell.precision, 6);
        assert_eq!(decision.cell.hash.len(), 6);
    }

    #[test]
    fn merges_an_empty_rural_cell() {
        let decision = decide(2, 5, 0, HYSTERESIS_MS);
        assert_eq!(decision.action, CellAction::Merge);
        assert_eq!(decision.cell.precision, 4);
    }

    #[test]
    fn keeps_a_cell_between_the_thresholds() {
        let decision = decide(TARGET_PEERS, 5, 0, HYSTERESIS_MS);
        assert_eq!(decision.action, CellAction::Keep);
        assert_eq!(decision.cell.precision, 5);
    }

    #[test]
    fn hysteresis_prevents_flapping() {
        let decision = decide(SPLIT_AT, 5, 10_000, HYSTERESIS_MS - 1);
        assert_eq!(decision.action, CellAction::Keep);
    }

    #[test]
    fn respects_the_precision_limits() {
        assert_eq!(
            decide(100, MAX_GEOHASH_PRECISION, 0, HYSTERESIS_MS).action,
            CellAction::Keep
        );
        assert_eq!(
            decide(0, MIN_GEOHASH_PRECISION, 0, HYSTERESIS_MS).action,
            CellAction::Keep
        );
    }

    #[test]
    fn rejects_out_of_range_precision() {
        assert!(AdaptiveSwarmRegion
            .decide(0.0, 0.0, 2, 10, 0, HYSTERESIS_MS)
            .is_err());
    }
}
