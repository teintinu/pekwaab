//! Ports: what the domain needs from the outside world.
//!
//! Adapters implement these traits. The domain never imports an adapter.

mod amenity;
mod charging;
mod clock;
mod energy_price;
mod feature_flag;
mod fuel;
mod hazard;
mod kv;
mod offline;
mod place_search;
mod routing;
mod toll;
mod traffic;
mod traffic_signal;
mod vehicle;

pub use amenity::*;
pub use charging::*;
pub use clock::*;
pub use energy_price::*;
pub use feature_flag::*;
pub use fuel::*;
pub use hazard::*;
pub use kv::*;
pub use offline::*;
pub use place_search::*;
pub use routing::*;
pub use toll::*;
pub use traffic::*;
pub use traffic_signal::*;
pub use vehicle::*;
