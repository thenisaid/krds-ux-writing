use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "krds-site-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        for name in ["source/generator", "binding"] {
            fs::create_dir_all(root.join(name)).unwrap();
        }
        fs::write(root.join("source/_config.yml"), "exclude: []\n").unwrap();
        let original = "<html><head></head><body><button onclick='legacy()'>한국어 😀</button><script>legacy()</script><script type='application/json'>{\"data\":42}</script></body></html>";
        fs::write(root.join("source/index.html"), original).unwrap();
        fs::write(root.join("source/generator/index.html"), original).unwrap();
        fs::write(
            root.join("binding/krds_web.js"),
            "export default async function init() {}\n",
        )
        .unwrap();
        fs::write(root.join("binding/krds_web_bg.wasm"), b"\0asm\x01\0\0\0").unwrap();
        krds_package::build(
            &root.join("source"),
            &root.join("binding"),
            &root.join("site"),
            false,
        )
        .unwrap();
        Self(root)
    }
    fn site(&self) -> PathBuf {
        self.0.join("site")
    }
    fn manifest(&self, change: impl FnOnce(&mut Value)) {
        let path = self.site().join("rust-assets.json");
        let mut value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        change(&mut value);
        fs::write(path, serde_json::to_vec(&value).unwrap()).unwrap();
    }
    fn replace(&self, path: &str, bytes: &[u8]) {
        fs::write(self.site().join(path), bytes).unwrap();
        self.manifest(|manifest| {
            let asset = manifest["assets"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|asset| asset["path"] == path)
                .unwrap();
            asset["bytes"] = json!(bytes.len());
            asset["sha256"] = json!(format!("{:x}", Sha256::digest(bytes)));
        });
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn emitted_nested_pages_and_inert_data_are_accepted_but_original_tree_is_rejected() {
    let f = Fixture::new();
    krds_package::verify_site(&f.site()).unwrap();
    let nested = fs::read_to_string(f.site().join("generator/index.html")).unwrap();
    assert!(nested.contains("../wasm/boot.js"));
    assert!(nested.contains("{\"data\":42}"));
    assert!(
        krds_package::verify_site(&f.0.join("source"))
            .unwrap_err()
            .contains("manifest")
    );
}

#[test]
fn changed_bytes_and_unlisted_files_are_rejected() {
    let f = Fixture::new();
    let original = fs::read(f.site().join("index.html")).unwrap();
    fs::write(f.site().join("index.html"), "changed").unwrap();
    assert!(
        krds_package::verify_site(&f.site())
            .unwrap_err()
            .contains("hash or length")
    );
    fs::write(f.site().join("index.html"), original).unwrap();
    fs::write(f.site().join("app.js"), "legacy()").unwrap();
    assert!(
        krds_package::verify_site(&f.site())
            .unwrap_err()
            .contains("file list")
    );
}

#[test]
fn self_consistent_manifest_cannot_declare_original_javascript() {
    let f = Fixture::new();
    let bytes = b"legacy()";
    fs::write(f.site().join("app.js"), bytes).unwrap();
    f.manifest(|manifest| {
        manifest["assets"].as_array_mut().unwrap().push(json!({
            "path":"app.js", "bytes":bytes.len(), "sha256":format!("{:x}", Sha256::digest(bytes))
        }))
    });
    assert!(
        krds_package::verify_site(&f.site())
            .unwrap_err()
            .contains("Original executable source")
    );
}

#[test]
fn self_consistent_manifest_cannot_restore_inline_or_external_browser_logic() {
    for markup in [
        "<html><head><script src='app.js'></script></head></html>",
        "<html><head><script>legacy()</script></head></html>",
        "<html><head><script type='module' src='wasm/boot.js' data-krds-wasm blocking='render'></script></head><body onclick='legacy()'></body></html>",
        "<html><head><script type='module' src='wasm/boot.js' data-krds-wasm blocking='render'></script></head><body><iframe srcdoc='legacy'></iframe></body></html>",
    ] {
        let f = Fixture::new();
        f.replace("index.html", markup.as_bytes());
        assert!(krds_package::verify_site(&f.site()).is_err(), "{markup}");
    }
}

#[test]
fn manifest_runtime_claims_and_bootstrap_bytes_are_checked() {
    for (field, value) in [
        ("schema", json!("unrecognized")),
        ("original_runtime_fallbacks", json!(1)),
        ("authored_product_javascript", json!(1)),
        ("generated_javascript", json!(["app.js"])),
        ("host_glue", json!(["app.js"])),
        ("pages", json!(1)),
    ] {
        let f = Fixture::new();
        f.manifest(|manifest| manifest[field] = value);
        assert!(krds_package::verify_site(&f.site()).is_err(), "{field}");
    }
    let f = Fixture::new();
    f.replace("wasm/boot.js", b"legacy()");
    assert!(
        krds_package::verify_site(&f.site())
            .unwrap_err()
            .contains("bootstrap bytes")
    );
}

#[test]
fn manifest_traversal_duplicates_and_missing_runtime_assets_are_rejected() {
    for path in [
        "../outside",
        "/outside",
        "a\\b",
        "a/../b",
        "a//b",
        "C:outside",
    ] {
        let f = Fixture::new();
        f.manifest(|manifest| manifest["assets"][0]["path"] = json!(path));
        assert!(
            krds_package::verify_site(&f.site())
                .unwrap_err()
                .contains("asset path")
        );
    }
    let f = Fixture::new();
    f.manifest(|manifest| {
        let duplicate = manifest["assets"][0].clone();
        manifest["assets"].as_array_mut().unwrap().push(duplicate);
    });
    assert!(
        krds_package::verify_site(&f.site())
            .unwrap_err()
            .contains("duplicate")
    );
    let f = Fixture::new();
    fs::remove_file(f.site().join("wasm/krds_web.js")).unwrap();
    assert!(
        krds_package::verify_site(&f.site())
            .unwrap_err()
            .contains("Missing site asset")
    );
}

#[test]
fn only_the_empty_inert_pages_marker_is_accepted() {
    let f = Fixture::new();
    fs::write(f.site().join(".nojekyll"), "legacy").unwrap();
    assert!(
        krds_package::verify_site(&f.site())
            .unwrap_err()
            .contains("must be empty")
    );
}

#[cfg(unix)]
#[test]
fn symlinked_payload_and_manifest_are_rejected_before_reading_the_target() {
    let f = Fixture::new();
    std::os::unix::fs::symlink(
        std::path::Path::new("/does/not/exist"),
        f.site().join("extra.js"),
    )
    .unwrap();
    assert!(
        krds_package::verify_site(&f.site())
            .unwrap_err()
            .contains("regular file")
    );
    let f = Fixture::new();
    fs::remove_file(f.site().join("rust-assets.json")).unwrap();
    std::os::unix::fs::symlink(
        std::path::Path::new("/does/not/exist"),
        f.site().join("rust-assets.json"),
    )
    .unwrap();
    assert!(
        krds_package::verify_site(&f.site())
            .unwrap_err()
            .contains("manifest")
    );
}
