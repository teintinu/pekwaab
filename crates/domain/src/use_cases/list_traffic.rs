//! Lists traffic incidents visible in a bounding box.

use crate::entities::TrafficIncident;
use crate::ports::{Clock, TrafficProvider};
use crate::DomainError;

pub struct ListTraffic<'a> {
    pub provider: &'a dyn TrafficProvider,
    pub clock: &'a dyn Clock,
}

impl ListTraffic<'_> {
    pub fn execute(
        &self,
        min_lat: f64,
        min_lon: f64,
        max_lat: f64,
        max_lon: f64,
    ) -> Result<Vec<TrafficIncident>, DomainError> {
        if min_lat > max_lat || min_lon > max_lon {
            return Err(DomainError::Validation("bbox min must be <= max".into()));
        }
        let now = self.clock.now_ms();
        let mut incidents = self
            .provider
            .incidents_bbox(min_lat, min_lon, max_lat, max_lon)?;
        incidents.retain(|incident| incident.is_visible(now));
        incidents.sort_by_key(|incident| std::cmp::Reverse(incident.severity));
        Ok(incidents)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::TrafficKind;

    struct FixedClock(u64);
    impl Clock for FixedClock {
        fn now_ms(&self) -> u64 {
            self.0
        }
    }

    struct Provider(Vec<TrafficIncident>);
    impl TrafficProvider for Provider {
        fn incidents_bbox(
            &self,
            _min_lat: f64,
            _min_lon: f64,
            _max_lat: f64,
            _max_lon: f64,
        ) -> Result<Vec<TrafficIncident>, DomainError> {
            Ok(self.0.clone())
        }
    }

    fn incident(kind: TrafficKind, severity: u8, expires_at_ms: u64) -> TrafficIncident {
        TrafficIncident {
            id: format!("{kind:?}-{severity}"),
            kind,
            lat: 0.0,
            lon: 0.0,
            severity,
            delay_s: None,
            reported_at_ms: 0,
            expires_at_ms,
            source: "test".into(),
        }
    }

    #[test]
    fn hides_expired_and_sorts_by_severity() {
        let provider = Provider(vec![
            incident(TrafficKind::Jam, 1, 10_000),
            incident(TrafficKind::Accident, 3, 10_000),
            incident(TrafficKind::Construction, 2, 500),
        ]);
        let clock = FixedClock(1_000);
        let result = ListTraffic {
            provider: &provider,
            clock: &clock,
        }
        .execute(-1.0, -1.0, 1.0, 1.0)
        .unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].severity, 3);
    }

    #[test]
    fn rejects_inverted_bbox() {
        let provider = Provider(vec![]);
        let clock = FixedClock(0);
        assert!(ListTraffic {
            provider: &provider,
            clock: &clock
        }
        .execute(1.0, 1.0, -1.0, -1.0)
        .is_err());
    }
}
