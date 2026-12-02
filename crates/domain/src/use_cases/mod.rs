//! Use cases: one struct per business operation.
//!
//! Every use case takes its collaborators through `&dyn` ports, which keeps it pure and testable.

mod apply_telemetry;
mod estimate_energy;
mod list_hazards;
mod plan_charging;
mod report_hazard;
mod vote_hazard;

pub use apply_telemetry::*;
pub use estimate_energy::*;
pub use list_hazards::*;
pub use plan_charging::*;
pub use report_hazard::*;
pub use vote_hazard::*;
