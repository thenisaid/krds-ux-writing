//! HTTP front door uses the same gated native transport as release binaries.
use axum::extract::Request;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use krds_generation_core::port::Runtime;
use std::collections::HashMap;
use std::sync::OnceLock;

static RUNTIME: OnceLock<Result<Runtime, String>> = OnceLock::new();

fn runtime() -> &'static Result<Runtime, String> {
    RUNTIME.get_or_init(|| Runtime::new(krds_http_host::native_configuration()?))
}

pub async fn handle(_route: &str, _params: HashMap<String, String>, req: Request) -> Response {
    match runtime() {
        Ok(runtime) => krds_http_host::handle(req, runtime).await,
        Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}
