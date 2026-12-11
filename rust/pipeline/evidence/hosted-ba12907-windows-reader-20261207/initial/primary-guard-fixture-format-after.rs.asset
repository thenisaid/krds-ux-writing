use krds_pipeline::{app, files, stage};
use std::fs;

#[test]
fn crate_owned_lift_module_and_bootstrap_stay_protected_in_a_private_source_copy() {
    let private = tempfile::tempdir().unwrap();
    let source = private.path().join("source");
    let view = private.path().join("staged");
    let inputs: [(&str, &[u8]); 3] = [
        (
            "rust/server-rs/src/shared.rs",
            include_bytes!("../../server-rs/src/shared.rs"),
        ),
        (
            "rust/server-rs/src/generation-data.json",
            include_bytes!("../../server-rs/src/generation-data.json"),
        ),
        (
            "rust/package/src/boot.asset",
            include_bytes!("../../package/src/boot.asset"),
        ),
    ];
    for (name, bytes) in inputs {
        files::create(&source.join(name), bytes).unwrap();
    }
    for (name, bytes) in [
        (
            "rust/app/Cargo.toml",
            b"// private app manifest\n".as_slice(),
        ),
        ("rust/app/Cargo.lock", b"// private app lock\n".as_slice()),
        (
            "rust/app/rust-anything.json",
            include_bytes!("fixtures/native-app-state.asset").as_slice(),
        ),
        (
            "rust/app/src/main.rs",
            b"// private app source\n".as_slice(),
        ),
        ("rust/DECISIONS.md", b"private decisions\n".as_slice()),
        ("rust/RULES.md", b"private rules\n".as_slice()),
        ("rust/MAP.md", b"private map\n".as_slice()),
    ] {
        files::create(&source.join(name), bytes).unwrap();
    }
    stage::copy_inputs(&source, &view).unwrap();
    stage::copy_app_inputs(&source, &view).unwrap();
    assert!(!view.join("rust/api-shared-rs").exists());
    assert!(!view.join("rust/web").exists());
    assert!(!view.join("rust/characterization").exists());
    let protected = app::protected_inputs(&view).unwrap();
    for (name, bytes) in inputs {
        assert_eq!(files::read(&view.join(name)).unwrap(), bytes);
        assert_eq!(protected[name]["sha256"], files::hash(bytes));
        fs::write(view.join(name), b"changed private source input\n").unwrap();
        assert!(
            app::verify_protected(&view, &protected)
                .unwrap_err()
                .contains(name)
        );
        fs::write(view.join(name), bytes).unwrap();
        app::verify_protected(&view, &protected).unwrap();
        fs::remove_file(view.join(name)).unwrap();
        assert!(
            app::verify_protected(&view, &protected)
                .unwrap_err()
                .contains(name)
        );
        fs::write(view.join(name), bytes).unwrap();
    }
    app::verify_protected(&view, &protected).unwrap();
    for (name, bytes) in inputs {
        assert_eq!(files::read(&source.join(name)).unwrap(), bytes);
    }
}
