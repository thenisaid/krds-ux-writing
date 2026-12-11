//! Pure Rust domain logic. Temporary recording bindings are compiled only by
//! the proof crate; every production dependency disables the default feature.
#![forbid(unsafe_code)]
pub mod js;
pub mod port;
pub mod utf16;

#[cfg(feature = "proof-bindings")]
mod proof_bindings;
#[cfg(feature = "proof-bindings")]
pub mod wire;
#[cfg(feature = "proof-bindings")]
pub use proof_bindings::*;
