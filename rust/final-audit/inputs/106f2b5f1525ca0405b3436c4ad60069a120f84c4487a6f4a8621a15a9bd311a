use std::{env, error::Error, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-env-changed=KRDS_DESKTOP_ASSETS_DIR");
    if env::var_os("CARGO_FEATURE_SHELL").is_none() {
        return Ok(());
    }
    let root = env::var_os("KRDS_DESKTOP_ASSETS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../web-product/offline-dist"))
        .canonicalize()
        .map_err(|e| format!("Rust offline assets are missing; build them first or set KRDS_DESKTOP_ASSETS_DIR: {e}"))?;
    for asset in [
        "index.html",
        "dist/offline-loader.js",
        "dist/offline-wasm-bytes.js",
        "dist/krds_web_product.js",
        "dist/krds_web_product_bg.wasm",
    ] {
        let path = root.join(asset);
        if !path.is_file() {
            return Err(format!("Missing Rust offline asset: {}", path.display()).into());
        }
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let root = root
        .to_str()
        .ok_or("Offline asset directory is not valid Unicode")?;
    println!("cargo:rustc-env=KRDS_DESKTOP_EMBEDDED_ASSETS={root}");
    Ok(())
}
