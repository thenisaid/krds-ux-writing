#![forbid(unsafe_code)]
pub mod callback_probe;
pub mod npm_verify;
pub mod packaging;
pub mod reference_config;

pub type Result<T> = std::result::Result<T, String>;
