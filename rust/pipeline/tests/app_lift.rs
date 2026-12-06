use base64::{Engine, engine::general_purpose::STANDARD};
use krds_pipeline::{app, files, runner::Runner, stage};
use serde_json::{Value, json};
use std::{fs, io::Read, path::Path};

fn app_source(root: &Path) {
    for (relative, bytes) in [
        (
            "rust/app/Cargo.toml",
            "[package]\nname = 'krds-server'\nversion = '0.1.0'\n",
        ),
        ("rust/app/Cargo.lock", "# original locked bytes\n"),
        (
            "rust/app/src/main.rs",
            "fn main() { println!(\"서울😀\"); }\n",
        ),
        (
            "rust/app/src/original.rs",
            "// unused reference, never invoked by these tests\n",
        ),
        (
            "rust/app/rust-anything.json",
            "{ \"schema\" : \"rust-anything/front-door@1\", \"units\" : [] }\n",
        ),
        ("rust/DECISIONS.md", "targets and decisions\n"),
        ("rust/RULES.md", "unchanged behavior\n"),
        ("rust/MAP.md", "current source map\n"),
    ] {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
}

#[test]
fn app_copy_is_explicit_byte_exact_and_does_not_change_product_staging() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    app_source(&source);
    for path in [
        "rust/app/target/build.wasm",
        "rust/app/node_modules/runtime.js",
        "rust/app/.env",
    ] {
        let path = source.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "excluded bytes").unwrap();
    }
    fs::create_dir_all(source.join("rust/app/empty")).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(
            source.join("rust/app/empty"),
            fs::Permissions::from_mode(0o750),
        )
        .unwrap();
        fs::set_permissions(
            source.join("rust/DECISIONS.md"),
            fs::Permissions::from_mode(0o444),
        )
        .unwrap();
    }
    assert!(
        stage::inputs(&source)
            .unwrap()
            .values()
            .all(|v| v["kind"] == "directory")
    );
    let before = stage::app_inputs(&source).unwrap();
    assert!(before.contains_key("rust/app/Cargo.lock"));
    assert!(!before.contains_key("rust/app/target/build.wasm"));
    assert!(!before.contains_key("rust/app/.env"));
    let output = tmp.path().join("view");
    fs::create_dir(&output).unwrap();
    let result = stage::copy_app_inputs(&source, &output).unwrap();
    assert_eq!(result["metadata_rewritten"], false);
    assert_eq!(before, stage::app_inputs(&output).unwrap());
    assert_eq!(before, stage::app_inputs(&source).unwrap());
    assert!(
        stage::inputs(&output)
            .unwrap()
            .values()
            .all(|v| v["kind"] == "directory")
    );
    assert_eq!(
        fs::read(output.join("rust/app/rust-anything.json")).unwrap(),
        fs::read(source.join("rust/app/rust-anything.json")).unwrap()
    );
    assert!(stage::copy_app_inputs(&source, &output).is_err());
}

#[test]
fn app_copy_preflights_collisions_and_parent_links_before_writes() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    app_source(&source);
    let output = tmp.path().join("collision");
    fs::create_dir_all(output.join("rust")).unwrap();
    fs::write(output.join("rust/MAP.md"), "retained collision").unwrap();
    assert!(stage::copy_app_inputs(&source, &output).is_err());
    assert!(!output.join("rust/app").exists());
    assert!(!output.join("rust/DECISIONS.md").exists());
    assert_eq!(
        fs::read(output.join("rust/MAP.md")).unwrap(),
        b"retained collision"
    );
    #[cfg(unix)]
    {
        let outside = tmp.path().join("outside");
        fs::create_dir(&outside).unwrap();
        let linked = tmp.path().join("linked-output");
        fs::create_dir(&linked).unwrap();
        std::os::unix::fs::symlink(&outside, linked.join("rust")).unwrap();
        assert!(stage::copy_app_inputs(&source, &linked).is_err());
        assert!(fs::read_dir(&outside).unwrap().next().is_none());
        let app_path = source.join("rust/app");
        fs::rename(&app_path, source.join("old-app")).unwrap();
        std::os::unix::fs::symlink(source.join("old-app"), app_path).unwrap();
        assert!(stage::app_inputs(&source).is_err());
    }
}

#[test]
fn immutable_cases_ports_and_original_assertions_are_checked_after_lift() {
    let tmp = tempfile::tempdir().unwrap();
    app_source(tmp.path());
    let recording = tmp.path().join("rust/proof/cases.jsonl");
    fs::create_dir_all(recording.parent().unwrap()).unwrap();
    fs::write(&recording, "{\"args\":[\"서울😀\"],\"expected\":false}\n").unwrap();
    for (relative, bytes) in [
        (
            "rust/app-cases/http/error.body",
            "{\"error\":\"unchanged\"}",
        ),
        ("rust/cli/fixtures/seed.json", "{\"entries\":[]}"),
        (
            "rust/proof/src/port.rs",
            "#[test]\nfn original_case() { assert_eq!(1, 1); }\n",
        ),
        (
            "tests/original.test.js",
            "assert.equal(actual, expected);\n",
        ),
    ] {
        let path = tmp.path().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    let expected = app::protected_inputs(tmp.path()).unwrap();
    app::verify_protected(tmp.path(), &expected).unwrap();
    fs::write(
        tmp.path().join("rust/app/Cargo.toml"),
        "legitimate private lift manifest change",
    )
    .unwrap();
    app::verify_protected(tmp.path(), &expected).unwrap();
    for relative in [
        "rust/proof/cases.jsonl",
        "rust/cli/fixtures/seed.json",
        "rust/proof/src/port.rs",
        "tests/original.test.js",
        "rust/app-cases/http/error.body",
    ] {
        let path = tmp.path().join(relative);
        let original = fs::read(&path).unwrap();
        fs::write(&path, "weakened bytes").unwrap();
        assert!(
            app::verify_protected(tmp.path(), &expected)
                .unwrap_err()
                .contains(relative)
        );
        fs::write(path, original).unwrap();
    }
    fs::remove_file(&recording).unwrap();
    assert!(app::verify_protected(tmp.path(), &expected).is_err());
}

#[test]
fn authored_lift_blockers_and_incomplete_replay_cannot_be_reported_as_success() {
    let mut report = json!({"lifted":true,"blockers":[],"checklist":[{"check":"native replay"}],"units":["server-rs"],"removed":[],"binary":"owned/krds-server",
        "replay":{"passed":41,"total":41,"skipped":0,"failures":[],"fallback":null}});
    app::qualify(&report, 41).unwrap();
    assert!(app::qualify(&json!({"lifted":true}), 41).is_err());
    report["blockers"] = json!(["server-rs: gate fails (behavior)"]);
    assert!(app::qualify(&report, 41).is_err());
    report["blockers"] = json!([]);
    for field in ["passed", "total", "skipped"] {
        let original = report["replay"][field].clone();
        report["replay"][field] = json!(1);
        assert!(app::qualify(&report, 41).is_err());
        report["replay"][field] = original;
    }
    report["replay"]["failures"] = json!([{"case":"original-error"}]);
    assert!(app::qualify(&report, 41).is_err());
    report["replay"]["failures"] = json!([]);
    assert!(app::qualify(&report, 0).is_err());
    report["checklist"] = json!([]);
    assert!(app::qualify(&report, 41).is_err());
}

#[test]
fn app_lift_refuses_noncanonical_or_live_views_without_any_process() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    app_source(&source);
    let output = tmp.path().join("reports");
    let wrong_view = tmp.path().join("wrong-source-path");
    let mut runner = Runner::new(&output, None).unwrap();
    assert!(app::run(&source, &wrong_view, &mut runner).is_err());
    assert!(runner.events.is_empty());
    assert!(!wrong_view.exists());
    let report: Value =
        serde_json::from_slice(&fs::read(output.join("app-lift.json")).unwrap()).unwrap();
    assert_eq!(report["passed"], false);
    assert_eq!(report["complete"], false);
    assert_eq!(report["processes_started"], 0);
    assert!(!output.join("workspace").exists());
    assert!(!output.join("commands.json").exists());
    if let Ok(live) = fs::canonicalize(krds_pipeline::ORIGINAL_WORKSPACE) {
        assert!(app::validate_view(&live, Path::new(krds_pipeline::ORIGINAL_WORKSPACE)).is_err());
    }
}

#[test]
fn complete_lift_inventory_includes_cache_bytes_and_never_follows_links() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("view");
    fs::create_dir_all(root.join("target")).unwrap();
    fs::write(root.join("source.rs"), "서울😀").unwrap();
    fs::write(root.join("안내😀.rs"), b"Unicode filename bytes").unwrap();
    fs::write(root.join("target/cache"), b"actual cache bytes").unwrap();
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStringExt;
        fs::write(
            root.join(std::ffi::OsString::from_vec(b"raw-\xff".to_vec())),
            b"raw-name bytes",
        )
        .unwrap();
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(".", root.join("cycle")).unwrap();
    let report = app::inventory(&root).unwrap();
    let rows = report["files"].as_array().unwrap();
    let cache_path = Path::new("target").join("cache");
    let cache = rows
        .iter()
        .find(|row| row["path_utf8"] == cache_path.to_str().unwrap())
        .unwrap();
    assert_eq!(cache["sha256"], files::hash(b"actual cache bytes"));
    fs::write(root.join("target/cache"), b"changed cache bytes").unwrap();
    assert_ne!(app::inventory(&root).unwrap(), report);
    #[cfg(unix)]
    {
        let cycle = rows.iter().find(|row| row["path_utf8"] == "cycle").unwrap();
        assert_eq!(cycle["kind"], "symlink");
        assert_eq!(cycle["sha256"], files::hash(b"."));
    }
    assert!(rows.iter().any(|row| {
        STANDARD
            .decode(row["path_base64"].as_str().unwrap())
            .unwrap()
            == "안내😀.rs".as_bytes()
    }));
    #[cfg(target_os = "linux")]
    assert!(rows.iter().any(|row| {
        STANDARD
            .decode(row["path_base64"].as_str().unwrap())
            .unwrap()
            == b"raw-\xff"
    }));
}

#[test]
fn lift_source_archive_preserves_reference_bytes_links_and_modes_with_explicit_cache_exclusions() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("view");
    fs::create_dir_all(root.join("target")).unwrap();
    fs::create_dir_all(root.join("rust/cli/fixtures/input/node_modules")).unwrap();
    fs::write(root.join("target/compiler-cache"), b"excluded cache").unwrap();
    fs::write(
        root.join("rust/cli/fixtures/input/node_modules/original.js"),
        b"original seed bytes",
    )
    .unwrap();
    fs::write(root.join("source.rs"), "서울😀").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(root.join("source.rs"), fs::Permissions::from_mode(0o751)).unwrap();
        std::os::unix::fs::symlink(".", root.join("cycle")).unwrap();
    }
    let output = tmp.path().join("lift-source.tar.gz");
    let report = app::archive_copy(&root, &output).unwrap();
    assert_eq!(report["sha256"], files::hash(&fs::read(&output).unwrap()));
    assert!(!report["excluded"].as_array().unwrap().is_empty());
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(
        fs::File::open(&output).unwrap(),
    ));
    let mut source_seen = false;
    let mut seed_seen = false;
    for entry in tar.entries().unwrap() {
        let mut entry = entry.unwrap();
        let path = entry.path().unwrap().into_owned();
        assert!(!path.starts_with("target"));
        if path == Path::new("source.rs") {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).unwrap();
            assert_eq!(bytes, "서울😀".as_bytes());
            #[cfg(unix)]
            assert_eq!(entry.header().mode().unwrap(), 0o751);
            source_seen = true;
        }
        if path == Path::new("rust/cli/fixtures/input/node_modules/original.js") {
            seed_seen = true;
        }
        #[cfg(unix)]
        if path == Path::new("cycle") {
            assert!(entry.header().entry_type().is_symlink());
            assert_eq!(entry.link_name().unwrap().unwrap(), Path::new("."));
        }
    }
    assert!(source_seen && seed_seen);
    assert!(app::archive_copy(&root, &output).is_err());
    assert!(app::archive_copy(&root, &root.join("inside.tar.gz")).is_err());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("../outside", root.join("escape")).unwrap();
        assert!(app::archive_copy(&root, &tmp.path().join("escape.tar.gz")).is_err());
    }
}
