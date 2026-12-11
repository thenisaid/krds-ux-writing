use krds_pipeline::{files, stage};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "krds-upstream-staging-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let published = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let declaration = "rust/upstream-reference/fd64901/source-manifest.json";
        let raw = files::read(&published.join(declaration)).unwrap();
        files::copy(&published.join(declaration), &root.join(declaration)).unwrap();
        let manifest: Value = serde_json::from_slice(&raw).unwrap();
        for relative in manifest["all_upstream_tracked_files"]
            .as_object()
            .unwrap()
            .keys()
        {
            let path = format!("rust/upstream-reference/fd64901/source/{relative}");
            files::copy(&published.join(&path), &root.join(&path)).unwrap();
        }
        Self(root)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn the_complete_frozen_upstream_keeps_original_dist_inputs_as_exact_reference_sources() {
    let fixture = Fixture::new();
    let path = "rust/upstream-reference/fd64901/source/offline-app/dist/jargon-dictionary.js";
    let before = files::read(&fixture.0.join(path)).unwrap();
    let output = fixture.0.join("rust/build/private-output");
    let selected = stage::inputs(&fixture.0).unwrap();
    assert_eq!(selected[path]["sha256"], files::hash(&before));
    let report = stage::copy_inputs(&fixture.0, &output).unwrap();
    assert_eq!(files::read(&output.join(path)).unwrap(), before);
    assert_eq!(report["source_files"][path]["sha256"], files::hash(&before));
}

#[test]
fn a_missing_or_changed_original_and_an_extra_input_refuse_before_output_creation() {
    let fixture = Fixture::new();
    let path = "rust/upstream-reference/fd64901/source/api/generate.js";
    let original = files::read(&fixture.0.join(path)).unwrap();
    fs::remove_file(fixture.0.join(path)).unwrap();
    let missing = fixture.0.join("missing-output");
    assert!(
        stage::copy_inputs(&fixture.0, &missing)
            .unwrap_err()
            .contains(path)
    );
    assert!(!missing.exists());
    files::create(&fixture.0.join(path), &original).unwrap();
    fs::write(fixture.0.join(path), b"changed original bytes").unwrap();
    let changed = fixture.0.join("changed-output");
    assert!(
        stage::copy_inputs(&fixture.0, &changed)
            .unwrap_err()
            .contains("expected SHA-256")
    );
    assert!(!changed.exists());
    fs::write(fixture.0.join(path), &original).unwrap();
    fs::write(
        fixture
            .0
            .join("rust/upstream-reference/fd64901/source/.env"),
        b"new test marker",
    )
    .unwrap();
    let extra = fixture.0.join("extra-output");
    assert!(
        stage::copy_inputs(&fixture.0, &extra)
            .unwrap_err()
            .contains("unexpected file")
    );
    assert!(!extra.exists());
}
