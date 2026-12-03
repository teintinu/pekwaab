//! Route session: the main route plus the active leg, ordered stops and alternatives.
//!
//! The driver can detour to a stop without losing the main route. Recalculation targets the next
//! stop when off-route; the main route is refreshed on a slower cadence (see ADR 0006).

use serde::{Deserialize, Serialize};

use crate::{DomainError, Route};

pub const STOP_RECALC_INTERVAL_S: u64 = 180;
pub const MAIN_RECALC_INTERVAL_S: u64 = 3 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RouteStop {
    pub id: String,
    pub label: String,
    pub lat: f64,
    pub lon: f64,
}

impl RouteStop {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.id.trim().is_empty() {
            return Err(DomainError::Validation(
                "route stop id must not be empty".into(),
            ));
        }
        if !(-90.0..=90.0).contains(&self.lat) || !(-180.0..=180.0).contains(&self.lon) {
            return Err(DomainError::Validation(
                "route stop coordinates out of range".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RouteSession {
    /// Original origin → destination; never replaced by a detour.
    pub main_route: Route,
    /// Route followed by the HUD (main route or a detour leg).
    pub active_route: Route,
    pub stops: Vec<RouteStop>,
    pub alternatives: Vec<Route>,
    /// Index of the stop the active leg is heading to.
    pub next_stop_index: usize,
    pub detour: bool,
}

impl RouteSession {
    pub fn new(main_route: Route, stops: Vec<RouteStop>) -> Result<Self, DomainError> {
        for stop in &stops {
            stop.validate()?;
        }
        Ok(Self {
            active_route: main_route.clone(),
            main_route,
            stops,
            alternatives: Vec::new(),
            next_stop_index: 0,
            detour: false,
        })
    }

    pub fn next_stop(&self) -> Option<&RouteStop> {
        self.stops.get(self.next_stop_index)
    }

    pub fn add_stop(&mut self, stop: RouteStop) -> Result<(), DomainError> {
        stop.validate()?;
        let index = (self.next_stop_index + 1).min(self.stops.len());
        self.stops.insert(index, stop);
        Ok(())
    }

    pub fn remove_stop(&mut self, index: usize) -> Result<RouteStop, DomainError> {
        if index >= self.stops.len() {
            return Err(DomainError::Validation("stop index out of range".into()));
        }
        let removed = self.stops.remove(index);
        self.next_stop_index = self.next_stop_index.min(self.stops.len().saturating_sub(1));
        Ok(removed)
    }

    pub fn move_stop(&mut self, from: usize, to: usize) -> Result<(), DomainError> {
        if from >= self.stops.len() || to >= self.stops.len() {
            return Err(DomainError::Validation("stop index out of range".into()));
        }
        let stop = self.stops.remove(from);
        self.stops.insert(to, stop);
        Ok(())
    }

    /// Selects a detour leg to the next stop while keeping `main_route`.
    pub fn activate_detour(&mut self, leg: Route) {
        self.active_route = leg;
        self.detour = true;
    }

    pub fn restore_main(&mut self) {
        self.active_route = self.main_route.clone();
        self.detour = false;
        self.alternatives.clear();
    }

    pub fn set_alternatives(&mut self, alternatives: Vec<Route>) {
        self.alternatives = alternatives;
    }

    pub fn select_alternative(&mut self, index: usize) -> Result<(), DomainError> {
        let alternative = self
            .alternatives
            .get(index)
            .cloned()
            .ok_or_else(|| DomainError::Validation("alternative index out of range".into()))?;
        self.active_route = alternative;
        self.detour = true;
        Ok(())
    }

    /// The leg that should be recalculated: the next stop when off-route, the main route otherwise.
    pub fn recalc_target(&self, off_route: bool) -> RecalcTarget {
        if off_route && self.stops.is_empty() == false {
            RecalcTarget::NextStop(self.next_stop_index)
        } else {
            RecalcTarget::MainRoute
        }
    }

    /// Recalculation cadence: 3 minutes while the next stop is 10–30 minutes away, otherwise 3 hours
    /// for the main route.
    pub fn recalc_interval_s(&self, next_stop_eta_s: Option<u64>) -> u64 {
        match next_stop_eta_s {
            Some(eta) if (600..=1800).contains(&eta) => STOP_RECALC_INTERVAL_S,
            _ => MAIN_RECALC_INTERVAL_S,
        }
    }

    pub fn should_recalc(
        &self,
        last_recalc_ms: u64,
        now_ms: u64,
        next_stop_eta_s: Option<u64>,
    ) -> bool {
        let interval_ms = self.recalc_interval_s(next_stop_eta_s) * 1000;
        now_ms.saturating_sub(last_recalc_ms) >= interval_ms
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecalcTarget {
    MainRoute,
    NextStop(usize),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::GeoPoint;

    fn route(distance: f64) -> Route {
        Route {
            geometry: vec![
                GeoPoint {
                    lat: 0.0,
                    lon: 0.0,
                    altitude_m: None,
                    timestamp_ms: 0,
                },
                GeoPoint {
                    lat: 0.0,
                    lon: 0.1,
                    altitude_m: None,
                    timestamp_ms: 0,
                },
            ],
            distance_m: distance,
            duration_s: 600.0,
            steps: vec![],
        }
    }

    fn stop(id: &str) -> RouteStop {
        RouteStop {
            id: id.into(),
            label: id.into(),
            lat: 0.01,
            lon: 0.01,
        }
    }

    #[test]
    fn detour_keeps_the_main_route() {
        let mut session = RouteSession::new(route(1000.0), vec![stop("food")]).unwrap();
        session.activate_detour(route(200.0));
        assert!(session.detour);
        assert_eq!(session.active_route.distance_m, 200.0);
        assert_eq!(session.main_route.distance_m, 1000.0);
        session.restore_main();
        assert!(!session.detour);
        assert_eq!(session.active_route.distance_m, 1000.0);
    }

    #[test]
    fn reorders_and_removes_stops() {
        let mut session = RouteSession::new(route(1000.0), vec![stop("a"), stop("b")]).unwrap();
        session.move_stop(0, 1).unwrap();
        assert_eq!(session.stops[0].id, "b");
        session.remove_stop(1).unwrap();
        assert_eq!(session.stops.len(), 1);
        assert!(session.remove_stop(5).is_err());
    }

    #[test]
    fn recalculation_target_and_interval() {
        let session = RouteSession::new(route(1000.0), vec![stop("a")]).unwrap();
        assert_eq!(session.recalc_target(true), RecalcTarget::NextStop(0));
        assert_eq!(session.recalc_target(false), RecalcTarget::MainRoute);
        assert_eq!(session.recalc_interval_s(Some(900)), STOP_RECALC_INTERVAL_S);
        assert_eq!(session.recalc_interval_s(Some(60)), MAIN_RECALC_INTERVAL_S);
        assert!(!session.should_recalc(0, 1000, Some(900)));
        assert!(session.should_recalc(0, 180_000, Some(900)));
    }
}
