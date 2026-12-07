use krds_pipeline::{app, files, proofs, stage};
use serde_json::{Value, json};
use std::{fs, path::Path};

// Exact source observations, kept under the pipeline's selected test inputs.
// The standard product view intentionally excludes the production app tree.
const STATE: &[u8] = include_bytes!("fixtures/native-app-state.asset");
const GLUE: &[u8] = include_bytes!("fixtures/native-host-unit.asset");
const HOST_LIB: &[u8] = include_bytes!("../../http-host/src/lib.rs");
const HOST_PORT: &[u8] = include_bytes!("../../http-host/src/port.rs");

fn model(source: &Path) {
    assert_eq!(
        files::hash(STATE),
        "36eb5eae6638e713562e396a896ea3ecd6c8d03ce79b7b4d121ca0b56adf2bf3"
    );
    assert_eq!(
        files::hash(GLUE),
        "ce09ec03fba5fe28f496d1f11b54d562cddfcf33d8ec9df1e055c77a285e27f8"
    );
    for (path, bytes) in [
        ("rust/app/rust-anything.json", STATE),
        ("rust/app/src/units/native_host.rs", GLUE),
        ("rust/http-host/src/lib.rs", HOST_LIB),
        ("rust/http-host/src/port.rs", HOST_PORT),
        ("rust/pipeline/tests/fixtures/native-app-state.asset", STATE),
        ("rust/pipeline/tests/fixtures/native-host-unit.asset", GLUE),
        (
            "rust/app/src/main.rs",
            b"// private main model; never executed\n",
        ),
        ("rust/app/Cargo.toml", b"// private manifest; never built\n"),
        ("rust/app/Cargo.lock", b"// private lock model\n"),
        (
            "rust/http-host/Cargo.toml",
            b"// private dependency model\n",
        ),
        (
            "rust/generation-core/Cargo.toml",
            b"// private dependency model\n",
        ),
        ("rust/package/Cargo.toml", b"// private dependency model\n"),
        (
            "rust/generation-core/src/lib.rs",
            b"// private native source model\n",
        ),
        (
            "rust/package/src/lib.rs",
            b"// private native source model\n",
        ),
        ("rust/DECISIONS.md", b"private decision model\n"),
        ("rust/RULES.md", b"private rule model\n"),
        ("rust/MAP.md", b"private source map\n"),
    ] {
        files::create(&source.join(path), bytes).unwrap();
    }
}

fn lifted_state(before: &Value) -> Value {
    let mut state = before["state"].clone();
    state["lifted"] = json!(true);
    state["units"][1].as_object_mut().unwrap().remove("routes");
    state
}

fn native_report() -> Value {
    let checklist = ["server-rs", "krds-http-host", "generation-core", "package"]
        .iter().flat_map(|prefix| {
            ["fmt","clippy","cargo test","unsafe"].iter().map(move |check| {
                json!({"name":format!("{prefix}: {check}"),"mark":"pass","detail":"private result-contract model only"})
            })
        }).collect::<Vec<_>>();
    json!({"units":["server-rs","krds-http-host"],"checklist":checklist})
}

#[test]
fn actual_staging_and_explicit_app_copy_keep_both_host_files_and_native_unit_source_sealed() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    model(&source);
    let selected = stage::inputs(&source).unwrap();
    assert!(!selected.contains_key("rust/app/rust-anything.json"));
    assert_eq!(
        selected["rust/pipeline/tests/fixtures/native-app-state.asset"]["sha256"],
        files::hash(STATE)
    );
    assert_eq!(
        selected["rust/pipeline/tests/fixtures/native-host-unit.asset"]["sha256"],
        files::hash(GLUE)
    );
    assert_eq!(
        selected["rust/http-host/src/lib.rs"]["sha256"],
        files::hash(HOST_LIB)
    );
    assert_eq!(
        selected["rust/http-host/src/port.rs"]["sha256"],
        files::hash(HOST_PORT)
    );
    let view = tmp.path().join("staged");
    stage::copy_inputs(&source, &view).unwrap();
    assert!(!view.join("rust/app").exists());
    stage::copy_app_inputs(&source, &view).unwrap();
    let before = app::native_lift_inputs(&view).unwrap();
    let protected = app::protected_inputs(&view).unwrap();
    for (path, expected) in [
        ("rust/app/src/units/native_host.rs", GLUE),
        ("rust/http-host/src/lib.rs", HOST_LIB),
        ("rust/http-host/src/port.rs", HOST_PORT),
    ] {
        assert_eq!(protected[path]["sha256"], files::hash(expected));
        assert_eq!(before["inputs"][path]["sha256"], files::hash(expected));
        fs::write(view.join(path), b"changed private source control\n").unwrap();
        assert!(
            app::verify_protected(&view, &protected)
                .unwrap_err()
                .contains(path)
        );
        fs::write(view.join(path), expected).unwrap();
    }
    app::verify_protected(&view, &protected).unwrap();
    fs::write(
        view.join("rust/app/rust-anything.json"),
        serde_json::to_vec_pretty(&lifted_state(&before)).unwrap(),
    )
    .unwrap();
    let after = app::native_lift_inputs(&view).unwrap();
    app::validate_native_lift(&before, &after, &native_report()).unwrap();
    assert_ne!(
        before["inputs"]["rust/app/rust-anything.json"]["sha256"],
        after["inputs"]["rust/app/rust-anything.json"]["sha256"]
    );
    assert_eq!(
        fs::read(source.join("rust/app/rust-anything.json")).unwrap(),
        STATE
    );
    assert_eq!(proofs::UNITS, 33);
    assert_eq!(proofs::CASES, 6239);
}

#[test]
fn missing_native_source_units_or_dependency_checks_cannot_qualify_a_lift() {
    let tmp = tempfile::tempdir().unwrap();
    model(tmp.path());
    let before = app::native_lift_inputs(tmp.path()).unwrap();
    let mut after = before.clone();
    after["state"] = lifted_state(&before);
    let report = native_report();
    app::validate_native_lift(&before, &after, &report).unwrap();
    for kind in [
        "unit",
        "state",
        "source",
        "missing",
        "failed",
        "skipped",
        "duplicate",
    ] {
        let mut invalid_after = after.clone();
        let mut invalid_report = report.clone();
        match kind {
            "unit" => invalid_report["units"].as_array_mut().unwrap().pop(),
            "state" => {
                invalid_after["state"]["units"][1]["path"] = json!("../other-host");
                None
            }
            "source" => {
                invalid_after["inputs"]["rust/http-host/src/lib.rs"]["sha256"] =
                    json!("0".repeat(64));
                None
            }
            "missing" => {
                invalid_report["checklist"].as_array_mut().unwrap().pop();
                None
            }
            "failed" => {
                invalid_report["checklist"][4]["mark"] = json!("fail");
                None
            }
            "skipped" => {
                invalid_report["checklist"][4]["mark"] = json!("skip");
                None
            }
            _ => {
                let row = invalid_report["checklist"][4].clone();
                invalid_report["checklist"]
                    .as_array_mut()
                    .unwrap()
                    .push(row);
                None
            }
        };
        assert!(
            app::validate_native_lift(&before, &invalid_after, &invalid_report).is_err(),
            "accepted {kind}"
        );
    }
    let path = tmp.path().join("rust/http-host/src/lib.rs");
    fs::remove_file(path).unwrap();
    assert!(
        app::native_lift_inputs(tmp.path())
            .unwrap_err()
            .contains("rust/http-host/src/lib.rs")
    );
}

#[cfg(unix)]
#[test]
fn native_unit_source_aliases_are_refused_by_the_actual_input_selector() {
    let tmp = tempfile::tempdir().unwrap();
    model(tmp.path());
    let outside = tmp.path().join("outside-marker");
    files::create(&outside, b"unowned source marker\n").unwrap();
    let path = tmp.path().join("rust/http-host/src/lib.rs");
    fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink(&outside, path).unwrap();
    assert!(app::native_lift_inputs(tmp.path()).is_err());
    assert_eq!(files::read(&outside).unwrap(), b"unowned source marker\n");
}
