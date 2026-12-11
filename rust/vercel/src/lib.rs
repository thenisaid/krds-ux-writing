//! Function-only routing: public files belong to Vercel's static output.
#![forbid(unsafe_code)]
use axum::{
    extract::{Request, State},
    response::Response,
    routing::any,
};
use krds_generation_core::port::{Config, Platform, Runtime};
use std::sync::Arc;

/// The packaged function must never invoke the native file-server fallback.
/// Vercel may forward either the client path or the selected function path.
pub fn router(mut config: Config) -> Result<axum::Router, String> {
    config.platform = Platform::Vercel;
    let runtime = Arc::new(Runtime::new(config)?);
    Ok(axum::Router::new()
        .route("/api/generate", any(generate))
        .route("/krds-ux-writing/api/generate", any(generate))
        .route("/api/generate.rs", any(generate))
        .with_state(runtime))
}

async fn generate(State(runtime): State<Arc<Runtime>>, mut request: Request) -> Response {
    if request.uri().path() == "/api/generate.rs" {
        let mut parts = request.uri().clone().into_parts();
        let query = request
            .uri()
            .query()
            .map(|q| format!("?{q}"))
            .unwrap_or_default();
        if let Ok(path) = format!("/api/generate{query}").parse() {
            parts.path_and_query = Some(path);
            if let Ok(uri) = axum::http::Uri::from_parts(parts) {
                *request.uri_mut() = uri;
            }
        }
    }
    krds_http_host::handle(request, &runtime).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use tower::ServiceExt;

    fn configuration() -> Config {
        let mut config = Config::from_env(Platform::Vercel);
        config.api_key.clear();
        config.kv_url.clear();
        config.kv_token.clear();
        config
    }

    #[tokio::test]
    async fn selected_function_uri_and_original_client_uris_have_identical_errors() {
        for uri in [
            "/api/generate?q=서울",
            "/krds-ux-writing/api/generate",
            "/api/generate.rs?x=1",
        ] {
            // HTTP paths use ASCII percent escapes on the wire.
            let uri = uri.replace("서울", "%EC%84%9C%EC%9A%B8");
            let response = router(configuration())
                .unwrap()
                .oneshot(
                    Request::builder()
                        .uri(uri)
                        .method("POST")
                        .header("origin", "http://localhost:8300")
                        .body(Body::from("{\"agencyName\":\"서울😀시\"}"))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), 400);
            assert_eq!(
                to_bytes(response.into_body(), 1024).await.unwrap(),
                "{\"error\":\"올바른 기관 유형을 선택해 주세요.\"}".as_bytes()
            );
        }
    }

    #[tokio::test]
    async fn method_and_options_behavior_comes_from_the_shared_engine() {
        let app = router(configuration()).unwrap();
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/generate.rs")
                    .method("OPTIONS")
                    .header("origin", "http://localhost:8300")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), 204);
        assert_eq!(
            response.headers()["access-control-allow-methods"],
            "POST, OPTIONS"
        );
        assert!(
            to_bytes(response.into_body(), 1024)
                .await
                .unwrap()
                .is_empty()
        );
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/generate")
                    .method("GET")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), 405);
        assert_eq!(
            to_bytes(response.into_body(), 1024).await.unwrap(),
            "{\"error\":\"허용되지 않는 메서드입니다.\"}".as_bytes()
        );
    }

    #[tokio::test]
    async fn readable_native_assets_cannot_be_exposed_by_the_function() {
        let config = configuration();
        for uri in [
            "/",
            "/index.html",
            "/generator",
            "/generator/",
            "/krds-ux-writing/",
            "/server.js",
            "/.env",
        ] {
            let response = router(config.clone())
                .unwrap()
                .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), 404, "{uri}");
            assert!(
                to_bytes(response.into_body(), 1024)
                    .await
                    .unwrap()
                    .is_empty()
            );
        }
    }
}
