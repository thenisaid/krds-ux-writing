//! Reuse the actual gated Rust implementation while excluding proof bindings.
#![forbid(unsafe_code)]
#[path = "../../server-rs/src/js.rs"]
pub mod js;
#[path = "../../server-rs/src/port.rs"]
pub mod port;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod method_admission_tests;
