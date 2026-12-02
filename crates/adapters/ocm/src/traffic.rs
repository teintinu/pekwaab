//! Static traffic incidents for demos and tests.
//!
//! The real adapter (TomTom/HERE/self-hosted) will implement the same
//! [`pekwaab_domain::ports::TrafficProvider`] port; the domain never learns the provider.

use pekwaab_domain::entities::{TrafficIncident, TrafficKind};
use pekwaab_domain::ports::TrafficProvider;
use pekwaab_domain::DomainError;

pub struct StaticTraffic {
    incidents: Vec<TrafficIncident>,
}

impl StaticTraffic {
    /// Builds demo incidents valid from `now_ms`.
    pub fn new(now_ms: u64) -> Self {
        let incident =
            |id: &str, kind: TrafficKind, lat: f64, lon: f64, severity: u8, delay_s: u32| {
                TrafficIncident {
                    id: id.into(),
                    kind,
                    lat,
                    lon,
                    severity,
                    delay_s: Some(delay_s),
                    reported_at_ms: now_ms,
                    expires_at_ms: now_ms + kind.ttl_ms(),
                    source: "static-demo".into(),
                }
            };
        Self {
            incidents: vec![
                incident("t-sp-1", TrafficKind::Jam, -23.5614, -46.6559, 2, 360),
                incident("t-sp-2", TrafficKind::Accident, -23.5876, -46.6576, 3, 900),
                incident(
                    "t-sp-3",
                    TrafficKind::Construction,
                    -23.5200,
                    -46.7000,
                    1,
                    120,
                ),
                incident("t-rj-1", TrafficKind::Jam, -22.9068, -43.1729, 1, 240),
            ],
        }
    }
}

impl Default for StaticTraffic {
    fn default() -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or_default();
        Self::new(now)
    }
}

impl TrafficProvider for StaticTraffic {
    fn incidents_bbox(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<TrafficIncident>, DomainError> {
        Ok(self
            .incidents
            .iter()
            .filter(|incident| {
                (min_lat..=max_lat).contains(&incident.lat)
                    && (min_lon..=max_lon).contains(&incident.lon)
            })
            .cloned()
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_by_bbox() {
        let provider = StaticTraffic::new(1_000);
        let sao_paulo = provider.incidents_bbox(-24.0, -47.2, -22.5, -46.0).unwrap();
        assert_eq!(sao_paulo.len(), 3);
        assert!(provider
            .incidents_bbox(0.0, 0.0, 1.0, 1.0)
            .unwrap()
            .is_empty());
    }
}
