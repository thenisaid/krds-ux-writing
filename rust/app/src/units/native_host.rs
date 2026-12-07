//! Native transport is an app unit so the isolated lift retains its dependency tree.
pub async fn serve() -> Result<(), Box<dyn std::error::Error>> {
    krds_http_host::serve_from_environment().await
}
