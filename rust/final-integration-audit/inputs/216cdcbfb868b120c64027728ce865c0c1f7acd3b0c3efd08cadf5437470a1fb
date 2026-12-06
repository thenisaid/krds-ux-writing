//! Native release infrastructure. Product computation remains in the shared
//! Rust libraries; reference-language programs are never executed here.
#![forbid(unsafe_code)]

pub mod audit;
pub mod build;
pub mod cli;
pub mod manifest;
pub mod process;
pub mod verify;

pub const RUST_VERSION: &str = "1.99.1";
pub const BINDGEN_VERSION: &str = "0.2.130";
pub type Result<T> = std::result::Result<T, String>;
