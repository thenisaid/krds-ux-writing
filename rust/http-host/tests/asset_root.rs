//! The native server and preview share this production selection boundary.
use std::{collections::HashMap, fs};

#[test]
fn asset_override_requires_the_verified_rust_site_before_startup() {
    let root = std::env::temp_dir().join(format!("krds-host-assets-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let source = root.join("source");
    let bindings = root.join("bindings");
    fs::create_dir(&source).unwrap();
    fs::create_dir(&bindings).unwrap();
    fs::write(source.join("_config.yml"), "exclude: []\n").unwrap();
    fs::write(
        source.join("index.html"),
        "<html><head><script src='app.js'></script></head><body>한국어 😀</body></html>",
    )
    .unwrap();
    fs::write(source.join("app.js"), "legacy()").unwrap();
    let values = |path: &std::path::Path| {
        HashMap::from([("KRDS_ASSET_ROOT".into(), path.to_str().unwrap().into())])
    };
    assert!(
        krds_http_host::asset_root(&values(&source))
            .unwrap_err()
            .contains("manifest")
    );
    fs::write(
        bindings.join("krds_web.js"),
        "export default async function init() {}\n",
    )
    .unwrap();
    fs::write(bindings.join("krds_web_bg.wasm"), b"\0asm\x01\0\0\0").unwrap();
    let site = root.join("site");
    krds_package::build(&source, &bindings, &site, false).unwrap();
    assert_eq!(
        krds_http_host::asset_root(&values(&site)).unwrap(),
        site.canonicalize().unwrap()
    );
    fs::write(site.join("app.js"), "legacy()").unwrap();
    assert!(
        krds_http_host::asset_root(&values(&site))
            .unwrap_err()
            .contains("file list")
    );
    fs::remove_dir_all(root).unwrap();
}
