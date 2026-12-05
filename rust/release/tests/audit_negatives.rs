//! These small synthetic packages test the audit adversarially. They are never
//! process-comparison or product-conversion evidence; the release CLI separately
//! builds and verifies the actual integrated product.
use krds_release::{
    audit, build, cli,
    manifest::{self, Manifest},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

fn write(path: &Path, bytes: impl AsRef<[u8]>) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn leb(mut n: usize, out: &mut Vec<u8>) {
    loop {
        let byte = (n & 127) as u8;
        n >>= 7;
        out.push(byte | if n == 0 { 0 } else { 128 });
        if n == 0 {
            break;
        }
    }
}
fn section(kind: u8, bytes: &[u8], out: &mut Vec<u8>) {
    out.push(kind);
    leb(bytes.len(), out);
    out.extend_from_slice(bytes);
}
fn raw_wasm(names: &[&str]) -> Vec<u8> {
    let mut out = b"\0asm\x01\0\0\0".to_vec();
    section(1, &[1, 0x60, 0, 0], &mut out);
    let mut functions = vec![names.len() as u8];
    functions.extend(std::iter::repeat_n(0, names.len()));
    section(3, &functions, &mut out);
    section(5, &[1, 0, 1], &mut out);
    let mut exports = vec![(names.len() + 1) as u8];
    for (index, name) in names.iter().enumerate() {
        leb(name.len(), &mut exports);
        exports.extend_from_slice(name.as_bytes());
        exports.extend([0, index as u8]);
    }
    exports.extend([6]);
    exports.extend_from_slice(b"memory");
    exports.extend([2, 0]);
    section(7, &exports, &mut out);
    let mut code = vec![names.len() as u8];
    for _ in names {
        code.extend([2, 0, 0x0b]);
    }
    section(10, &code, &mut out);
    out
}

fn target() -> String {
    format!(
        "{}-{}",
        std::env::consts::ARCH,
        if cfg!(target_os = "macos") {
            "apple-darwin"
        } else if cfg!(target_os = "windows") {
            "pc-windows-msvc"
        } else {
            "unknown-linux-gnu"
        }
    )
}

fn baseline(root: &Path) {
    let source = tempfile::tempdir().unwrap();
    write(&source.path().join("_config.yml"), "exclude:\n");
    let html = "<!doctype html><html lang=\"ko\"><head><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'self'; script-src 'self'; connect-src https://api.example; style-src 'self' 'unsafe-inline';\"></head><body onclick=\"old()\"><p>공공기관 😀</p><script>oldBusinessLogic()</script></body></html>";
    write(&source.path().join("index.html"), html);
    write(&source.path().join("data.json"), "{\"기관\":\"서울 😀\"}\n");
    write(
        &source.path().join("offline-app/index.html"),
        "<!doctype html><html><head><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'self'; script-src 'self'; connect-src 'none';\"></head><body><p>오프라인 😀</p><script>legacy()</script></body></html>",
    );
    for (label, stem, package, names, offline) in [
        (
            "web",
            "krds_web",
            "site/wasm",
            &["start", "__wbindgen_start"][..],
            false,
        ),
        (
            "offline",
            "krds_web_product",
            "offline/dist",
            &["init"][..],
            true,
        ),
        (
            "extension",
            "krds_extension",
            "extension/pkg",
            &["init_content", "init_popup", "init_page_hook"][..],
            false,
        ),
    ] {
        let raw = root.join(format!("audit-inputs/{label}.wasm"));
        write(&raw, raw_wasm(names));
        let mut bindgen = wasm_bindgen_cli_support::Bindgen::new();
        bindgen
            .input_path(raw)
            .out_name(stem)
            .typescript(false)
            .omit_default_module_path(false);
        if offline {
            bindgen
                .no_modules(true)
                .unwrap()
                .no_modules_global("krdsOfflineWasm")
                .unwrap();
        } else {
            bindgen.web(true).unwrap();
        }
        let generated = source.path().join(format!("generated-{label}"));
        bindgen.generate(&generated).unwrap();
        if label == "web" {
            krds_package::build(source.path(), &generated, &root.join("site"), false).unwrap();
        } else if offline {
            let output = krds_product_tooling::run_tool(
                "build-offline-app",
                &[
                    "--wasm-pkg".into(),
                    generated.to_string_lossy().into_owned(),
                    "--output-dir".into(),
                    root.join("offline").to_string_lossy().into_owned(),
                ],
                source.path(),
            )
            .unwrap();
            assert_eq!(output.2, 0);
        } else {
            for name in [format!("{stem}.js"), format!("{stem}_bg.wasm")] {
                write(
                    &root.join(package).join(&name),
                    fs::read(generated.join(name)).unwrap(),
                );
            }
        }
    }
    for (path, bytes) in audit::host_adapters() {
        write(&root.join(path), bytes);
    }
    write(
        &root.join("extension/manifest.json"),
        include_bytes!("../../extension/manifest.json"),
    );
    write(
        &root.join("extension/popup.html"),
        "<html><head></head><body><p>한국어 😀</p><script type=\"module\" src=\"popup-loader.js\"></script></body></html>",
    );
    for path in ["extension/popup.css", "extension/content.css"] {
        write(&root.join(path), "p { color: blue; }\n");
    }
    for size in [16, 48, 128] {
        write(
            &root.join(format!("extension/icons/icon{size}.png")),
            krds_extension::icons::create_png(size).unwrap(),
        );
    }
    // Structural native-header fixture only; actual process behavior is checked
    // by the release verifier against shipped binaries, never by this fixture.
    let binary = fs::read(std::env::current_exe().unwrap()).unwrap()[..4096].to_vec();
    for name in manifest::NATIVE_NAMES {
        write(&root.join(name), &binary);
    }
    let mut inputs = BTreeMap::new();
    for (path, bytes) in [
        (
            "site/data.json",
            fs::read(root.join("site/data.json")).unwrap(),
        ),
        ("site/index.html", html.as_bytes().to_vec()),
    ] {
        inputs.insert(
            path.to_owned(),
            json!({"bytes":bytes.len(),"sha256":manifest::hash(bytes),"mode":420}),
        );
    }
    manifest::write_json(&root.join("build-info.json"), &json!({"schema":"krds/native-release-build@1","target":target(),"sources_before":{"index.html":inputs["site/index.html"]},"sources_after":{"index.html":inputs["site/index.html"]},"changed_inputs":[],"content_inputs":inputs,"original_csp":{"site/index.html":audit::inspect_html(html).unwrap().csp}})).unwrap();
    let tree = manifest::tree(root).unwrap();
    for name in tree.files.keys() {
        manifest::set_mode(
            &root.join(name),
            if manifest::NATIVE_NAMES.contains(&name.as_str()) {
                0o755
            } else {
                0o644
            },
        )
        .unwrap();
    }
    rewrite_manifest(root);
    let report = audit::run(root, None).unwrap();
    assert!(
        report.passed,
        "valid synthetic package must pass the audit: {:?}",
        report.violations
    );
}

fn rewrite_manifest(root: &Path) {
    manifest::write_json(
        &root.join(manifest::MANIFEST_NAME),
        &manifest::create(root, target()).unwrap(),
    )
    .unwrap();
}
fn rejected(root: &Path, fragment: &str) {
    let report = audit::run(root, None).unwrap();
    assert!(!report.passed);
    assert!(
        report.violations.iter().any(|e| e.contains(fragment)),
        "expected {fragment:?}, got {:?}",
        report.violations
    );
}

#[test]
fn altered_static_bytes_are_detected() {
    let root = tempfile::tempdir().unwrap();
    baseline(root.path());
    write(&root.path().join("site/data.json"), "{\"changed\":true}");
    rejected(root.path(), "bytes/hash/mode differ: site/data.json");
}
#[test]
fn extra_legacy_javascript_is_detected_even_with_spoofed_metadata() {
    let root = tempfile::tempdir().unwrap();
    baseline(root.path());
    write(
        &root.path().join("site/old-lint.js"),
        "const lint = text => text;\n",
    );
    rejected(root.path(), "unlisted extra/missing files");
    let mut declared: Manifest =
        serde_json::from_slice(&fs::read(root.path().join(manifest::MANIFEST_NAME)).unwrap())
            .unwrap();
    let state = manifest::tree(root.path()).unwrap().files["site/old-lint.js"].clone();
    declared.files.push(manifest::File {
        path: "site/old-lint.js".into(),
        bytes: state.bytes,
        sha256: state.sha256,
        mode: state.mode,
        role: manifest::Role::Content,
        reason: "Original content".into(),
    });
    manifest::write_json(&root.path().join(manifest::MANIFEST_NAME), &declared).unwrap();
    rejected(root.path(), "spoofed or unrecognized role/reason");
}
#[test]
fn extra_unlisted_static_file_is_detected() {
    let root = tempfile::tempdir().unwrap();
    baseline(root.path());
    write(&root.path().join("site/extra.json"), "{}");
    rejected(root.path(), "unlisted extra/missing files");
}
#[test]
fn changed_generated_javascript_cannot_be_relabelled_by_rehashing() {
    let root = tempfile::tempdir().unwrap();
    baseline(root.path());
    let path = root.path().join("extension/pkg/krds_extension.js");
    let mut bytes = fs::read(&path).unwrap();
    bytes.extend_from_slice(b"\nfunction legacyBusinessLogic() { return 42; }\n");
    write(&path, bytes);
    rewrite_manifest(root.path());
    rejected(
        root.path(),
        "differs from native wasm-bindgen 0.2.130 recomputation",
    );
}
#[test]
fn offline_byte_data_cannot_be_rehashed_to_hide_a_mismatch() {
    let root = tempfile::tempdir().unwrap();
    baseline(root.path());
    write(
        &root.path().join("offline/dist/offline-wasm-bytes.js"),
        "// Generated WebAssembly asset data; no authored product logic.\nconst KRDS_OFFLINE_WASM_BYTES = 'AGFzbQEAAAA=';\n",
    );
    rewrite_manifest(root.path());
    rejected(root.path(), "offline static byte data differs");
}
#[test]
fn metadata_path_traversal_and_duplicate_paths_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    baseline(root.path());
    let path = root.path().join(manifest::MANIFEST_NAME);
    let mut declared: Manifest = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    declared.files.push(declared.files[0].clone());
    declared.files[0].path = "../../outside.json".into();
    manifest::write_json(&path, &declared).unwrap();
    rejected(root.path(), "unsafe, forbidden, self-listed or duplicated");
}
#[test]
fn external_manifest_anchor_detects_metadata_changes() {
    let root = tempfile::tempdir().unwrap();
    baseline(root.path());
    let path = root.path().join(manifest::MANIFEST_NAME);
    let pin = manifest::hash(fs::read(&path).unwrap());
    let mut declared: Manifest = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    declared.manifest_hash_scope.push_str(" forged");
    manifest::write_json(&path, &declared).unwrap();
    let report = audit::run(root.path(), Some(&pin)).unwrap();
    assert!(!report.passed);
    assert!(
        report
            .violations
            .iter()
            .any(|e| e.contains("externally pinned SHA-256"))
    );
}
#[cfg(unix)]
#[test]
fn symlinks_and_forbidden_empty_directories_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    baseline(root.path());
    std::os::unix::fs::symlink("data.json", root.path().join("site/link.json")).unwrap();
    rejected(root.path(), "symlink in release");
    fs::remove_file(root.path().join("site/link.json")).unwrap();
    fs::create_dir(root.path().join("site/node_modules")).unwrap();
    rejected(root.path(), "forbidden release path");
}
#[test]
fn broad_eval_handlers_and_original_csp_changes_are_detected() {
    let root = tempfile::tempdir().unwrap();
    baseline(root.path());
    let path = root.path().join("site/index.html");
    let text = fs::read_to_string(&path)
        .unwrap()
        .replace("connect-src https://api.example", "connect-src *")
        .replace("'wasm-unsafe-eval'", "'unsafe-eval'")
        .replace("<p>", "<p onclick=\"old()\">");
    write(&path, text);
    rewrite_manifest(root.path());
    rejected(root.path(), "inline event handler");
    rejected(root.path(), "broad unsafe-eval");
    rejected(root.path(), "original network CSP directives were changed");
}
#[test]
fn existing_output_is_preserved_and_report_cannot_pollute_release() {
    let source = tempfile::tempdir().unwrap();
    let out = source.path().join("keep");
    fs::create_dir(&out).unwrap();
    write(&out.join("sentinel"), b"owned data");
    let error = build::run(&build::Options {
        source: source.path().into(),
        out: out.clone(),
        internal: false,
    })
    .unwrap_err();
    assert!(error.contains("refusing existing output"));
    assert_eq!(fs::read(out.join("sentinel")).unwrap(), b"owned data");
    let root = tempfile::tempdir().unwrap();
    baseline(root.path());
    let error = cli::run(&[
        "audit".into(),
        "--release".into(),
        root.path().to_string_lossy().into_owned(),
        "--report".into(),
        root.path()
            .join("audit.json")
            .to_string_lossy()
            .into_owned(),
    ])
    .unwrap_err();
    assert!(error.contains("report must be outside"));
    assert!(!root.path().join("audit.json").exists());
}
#[test]
fn metadata_role_and_missing_source_hashes_cannot_spoof_an_audit() {
    let root = tempfile::tempdir().unwrap();
    baseline(root.path());
    let path = root.path().join("build-info.json");
    let mut info: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    info["sources_before"] = json!({});
    info["sources_after"] = json!({});
    manifest::write_json(&path, &info).unwrap();
    rewrite_manifest(root.path());
    rejected(root.path(), "source/build provenance differs");
}

#[test]
fn interpreter_sources_and_case_spoofed_reference_directories_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    baseline(root.path());
    for path in ["site/old.py", "site/old.sh", "site/old.node"] {
        let file = root.path().join(path);
        write(&file, "legacy runtime\n");
        rejected(root.path(), "unlisted extra/missing files");
        assert!(manifest::classification(path).is_err());
        fs::remove_file(file).unwrap();
    }
    for name in [".ENV", ".GIT", "Tests", "Proof", "Fixtures", "Node_Modules"] {
        let directory = root.path().join("site").join(name);
        fs::create_dir(&directory).unwrap();
        rejected(root.path(), "forbidden release path");
        fs::remove_dir(directory).unwrap();
    }
}

#[test]
fn native_executable_mode_and_icon_provenance_are_verified() {
    let root = tempfile::tempdir().unwrap();
    baseline(root.path());
    let icon = root.path().join("extension/icons/icon16.png");
    write(&icon, b"not a procedural Rust PNG");
    rewrite_manifest(root.path());
    rejected(
        root.path(),
        "differs from actual Rust procedural icon computation",
    );
    let server = root.path().join("krds-server");
    write(&server, b"#!/usr/bin/python3\nprint('legacy')\n");
    rewrite_manifest(root.path());
    rejected(root.path(), "not a native executable");
    #[cfg(unix)]
    {
        manifest::set_mode(&root.path().join("krds-lint"), 0o644).unwrap();
        rewrite_manifest(root.path());
        rejected(root.path(), "invalid executable/permission mode");
    }
}
