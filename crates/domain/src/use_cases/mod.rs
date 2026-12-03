//! Use cases: one struct per business operation.
//!
//! Every use case takes its collaborators through `&dyn` ports, which keeps it pure and testable.

mod adaptive_swarm_region;
mod apply_telemetry;
mod decide_p2p;
mod estimate_energy;
mod estimate_tolls;
mod evaluate_flags;
mod evaluate_hazard_alerts;
mod find_upcoming_places;
mod forecast_trip;
mod insert_next_stop;
mod kv;
mod list_hazards;
mod list_traffic;
mod next_traffic_signals;
mod offline_coverage;
mod plan_charging;
mod plan_fuel;
mod plan_offline_removal;
mod plan_route;
mod plan_route_pack;
mod report_hazard;
mod search_places;
mod sync_offline;
mod vote_hazard;

pub use adaptive_swarm_region::*;
pub use apply_telemetry::*;
pub use decide_p2p::*;
pub use estimate_energy::*;
pub use estimate_tolls::*;
pub use evaluate_flags::*;
pub use evaluate_hazard_alerts::*;
pub use find_upcoming_places::*;
pub use forecast_trip::*;
pub use insert_next_stop::*;
pub use kv::*;
pub use list_hazards::*;
pub use list_traffic::*;
pub use next_traffic_signals::*;
pub use offline_coverage::*;
pub use plan_charging::*;
pub use plan_fuel::*;
pub use plan_offline_removal::*;
pub use plan_route::*;
pub use plan_route_pack::*;
pub use report_hazard::*;
pub use search_places::*;
pub use sync_offline::*;
pub use vote_hazard::*;
