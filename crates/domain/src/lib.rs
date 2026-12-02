//! Pekwaab business model.
//!
//! This crate is the specification: entities describe what the business reasons about, use cases
//! describe the operations, and ports describe what the outside world must provide. There is no I/O,
//! no async runtime and no platform code here; every rule is testable with `cargo test -p
//! pekwaab-domain`.
//!
//! Changing behaviour starts here. See `pekwaab/AGENTS.md`.

pub mod entities;
pub mod ports;
pub mod use_cases;

pub use entities::*;
pub use ports::*;
pub use use_cases::*;

/// Errors a use case may return.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum DomainError {
    #[error("invalid input: {0}")]
    Validation(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("upstream failure: {0}")]
    Upstream(String),
}

pub type DomainResult<T> = Result<T, DomainError>;
