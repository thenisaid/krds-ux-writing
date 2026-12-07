#![cfg(unix)]
use base64::{Engine, engine::general_purpose::STANDARD};
use krds_fixture_assets::{
    Archive, Entry, Kind, Manifest, Object, SCHEMA, Selection, capture, sha256,
};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    os::unix::{
        ffi::OsStringExt,
        fs::{PermissionsExt, symlink},
    },
    path::Path,
    process::{Command, Output},
};
use tempfile::{TempDir, tempdir};

fn native(command: &str, root: Option<&Path>) -> Output {
    let mut process = Command::new(env!("CARGO_BIN_EXE_krds-fixture-assets"));
    process.env_clear().env("PATH", "").arg(command);
    if let Some(root) = root {
        process.args([std::ffi::OsStr::new("--root"), root.as_os_str()]);
    }
    process.output().expect("standalone native materializer")
}

fn captured() -> (TempDir, TempDir) {
    let source = tempdir().expect("source view");
    let bundle = tempdir().expect("bundle parent");
    fs::create_dir(source.path().join("fixture")).expect("fixture directory");
    let raw_name = OsString::from("한글😀.txt");
    fs::write(
        source.path().join("fixture").join(raw_name),
        [0, 255, 13, 10],
    )
    .expect("raw-byte file");
    fs::write(source.path().join("fixture/program"), b"deterministic\r\n")
        .expect("executable fixture");
    fs::set_permissions(
        source.path().join("fixture/program"),
        fs::Permissions::from_mode(0o751),
    )
    .expect("executable bits");
    fs::create_dir(source.path().join("fixture/empty")).expect("empty directory");
    fs::set_permissions(
        source.path().join("fixture/empty"),
        fs::Permissions::from_mode(0o711),
    )
    .expect("directory bits");
    symlink("self", source.path().join("fixture/self")).expect("loop fixture");
    symlink(
        "missing-parent/file",
        source.path().join("fixture/dangling"),
    )
    .expect("dangling fixture");
    let selection = Selection {
        files: vec![],
        trees: vec!["fixture".into()],
    };
    capture(source.path(), &bundle.path().join("one"), &selection)
        .expect("lossless native capture");
    (source, bundle)
}

fn with_archive<T>(bundle: &Path, action: impl FnOnce(&Archive<'_>) -> T) -> T {
    let bytes = fs::read(bundle.join("manifest.json")).expect("manifest");
    let manifest: Manifest = serde_json::from_slice(&bytes).expect("typed manifest");
    let objects: Vec<_> = manifest
        .objects
        .keys()
        .map(|hash| {
            (
                hash.clone(),
                fs::read(bundle.join("objects").join(format!("{hash}.gz"))).expect("gzip bytes"),
            )
        })
        .collect();
    let borrowed: Vec<_> = objects
        .iter()
        .map(|(hash, data)| (hash.as_str(), data.as_slice()))
        .collect();
    let archive = Archive::new(&bytes, &sha256(&bytes), &borrowed).expect("sealed archive");
    action(&archive)
}

#[test]
fn real_embedded_inputs_materialize_and_verify_with_no_original_runtime() {
    let root = tempdir().expect("private validation view");
    let materialized = native("materialize", Some(root.path()));
    assert!(
        materialized.status.success(),
        "{}",
        String::from_utf8_lossy(&materialized.stderr)
    );
    let report: Value = serde_json::from_slice(&materialized.stdout).expect("native report");
    assert_eq!(report["exact_bytes_and_paths"], true);
    assert_eq!(report["exact_file_directory_modes"], true);
    assert_eq!(report["entries"], 58);
    assert_eq!(
        report["manifest_sha256"],
        "6c79a2fc50c7af2e824e062c7d4460e26b4da1cce8f1ccf96db62406adcf56b8"
    );
    assert_eq!(report["supplemental"]["files"], 19);
    assert_eq!(report["supplemental"]["exact_bytes_and_paths"], true);
    assert_eq!(report["integration_audit"]["files"], 2);
    assert_eq!(report["integration_audit"]["exact_bytes_and_paths"], true);
    assert_eq!(report["lint_base"]["files"], 9);
    assert_eq!(report["lint_base"]["exact_file_directory_modes"], true);
    assert!(
        report["files"].as_u64().unwrap_or(0) >= 30,
        "nonempty real archive"
    );
    let principles = fs::read(
        root.path()
            .join("rust/domain-reference/extract/source/principles.md"),
    )
    .expect("original reference path");
    assert_eq!(
        sha256(&principles),
        "cf6d39036ceff8c80f15dcc6a1a2fe39c1e9e7cb8e0eeb977a6aa5565b09f707"
    );
    let detail = fs::read(
        root.path()
            .join("rust/tools-core/fixtures/real/root/detail.md"),
    )
    .expect("NUL-bearing error fixture");
    assert_eq!(
        sha256(&detail),
        "ec625670e1af99a312d2001d99061df7da269dcfd163b5128d884fef69802dfe"
    );
    assert!(detail.contains(&0));
    let included = fs::read(
        root.path()
            .join("rust/tools/tests/fixtures/raw-env-summary.md"),
    )
    .expect("unchanged compile-time include path");
    assert_eq!(
        sha256(&included),
        "5853d54cbe768b770e4f286147d368586a80cb00b0be5f0b9607b2299792014b"
    );
    let escalation = fs::read(
        root.path()
            .join("rust/final-integration-audit/lint-gate-escalation.txt"),
    )
    .expect("unchanged integration audit capture");
    assert_eq!(
        sha256(&escalation),
        "b9868720aa5ea6b2d28be1c37d929dd7c66bca15e9728434387947721538f39d"
    );
    let base = root
        .path()
        .join("rust/final-integration-audit/lint-output/prospective-003-base.md");
    assert_eq!(
        sha256(&fs::read(&base).expect("unchanged base comparison bytes")),
        "978f72d6ab74fce146e6cc08490894d0279d418892a9f434a0c7073c9ade0d5f"
    );
    assert_eq!(
        fs::metadata(base)
            .expect("comparison file mode")
            .permissions()
            .mode()
            & 0o7777,
        0o444
    );
    let verified = native("verify", Some(root.path()));
    assert!(
        verified.status.success(),
        "{}",
        String::from_utf8_lossy(&verified.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&verified.stdout).expect("verify report"),
        report
    );
    assert!(
        !native("materialize", Some(root.path())).status.success(),
        "even identical file collisions must fail"
    );
}

#[test]
fn supplemental_collision_prevents_writes_from_either_archive() {
    let root = tempdir().expect("private view");
    let included = root
        .path()
        .join("rust/tools/tests/fixtures/raw-env-summary.md");
    fs::create_dir_all(included.parent().expect("fixture parent"))
        .expect("existing source directories");
    fs::write(&included, b"collision bytes").expect("supplemental collision");
    let result = native("materialize", Some(root.path()));
    assert!(!result.status.success());
    assert_eq!(
        fs::read(included).expect("collision preserved"),
        b"collision bytes"
    );
    assert!(
        !root
            .path()
            .join("rust/domain-reference/extract/source/principles.md")
            .exists()
    );
    assert!(!root.path().join("rust/cli/fixtures/input").exists());
}

#[test]
fn later_archive_collisions_prevent_writes_from_all_archives() {
    for path in [
        "rust/final-integration-audit/lint-gate-escalation.txt",
        "rust/final-integration-audit/lint-output/prospective-003-base.md",
    ] {
        let root = tempdir().expect("private view");
        let collision = root.path().join(path);
        fs::create_dir_all(collision.parent().expect("fixture parent"))
            .expect("existing source directories");
        fs::write(&collision, b"collision bytes").expect("late archive collision");
        assert!(!native("materialize", Some(root.path())).status.success());
        assert_eq!(
            fs::read(collision).expect("collision preserved"),
            b"collision bytes"
        );
        assert!(!root.path().join("rust/cli/fixtures/input").exists());
        assert!(
            !root
                .path()
                .join("rust/tools/tests/fixtures/raw-env-summary.md")
                .exists()
        );
    }
}

#[test]
fn an_archive_cannot_add_comparison_inputs_to_another_closed_fixture_tree() {
    let (source, bundle) = captured();
    fs::write(
        source.path().join("fixture/extra"),
        b"unexpected comparison input",
    )
    .expect("extra input");
    capture(
        source.path(),
        &bundle.path().join("overlay"),
        &Selection {
            trees: vec![],
            files: vec!["fixture/extra".into()],
        },
    )
    .expect("independently valid overlay");
    with_archive(&bundle.path().join("one"), |original| {
        with_archive(&bundle.path().join("overlay"), |overlay| {
            let root = tempdir().expect("private output");
            assert!(
                original
                    .combine(overlay)
                    .and_then(|archive| archive.materialize(root.path()))
                    .is_err()
            );
            assert!(
                fs::read_dir(root.path())
                    .expect("output directory")
                    .next()
                    .is_none()
            );
        });
    });
}

#[test]
fn raw_names_links_empty_directories_modes_and_capture_are_lossless() {
    let (source, bundle) = captured();
    let selection = Selection {
        files: vec![],
        trees: vec!["fixture".into()],
    };
    capture(source.path(), &bundle.path().join("two"), &selection).expect("repeat native capture");
    assert_eq!(
        fs::read(bundle.path().join("one/manifest.json")).expect("first"),
        fs::read(bundle.path().join("two/manifest.json")).expect("second")
    );
    for item in fs::read_dir(bundle.path().join("one/objects")).expect("objects") {
        let item = item.expect("object");
        assert_eq!(
            fs::read(item.path()).expect("one bytes"),
            fs::read(bundle.path().join("two/objects").join(item.file_name())).expect("two bytes")
        );
    }
    let destination = tempdir().expect("private view");
    with_archive(&bundle.path().join("one"), |archive| {
        let report = archive
            .materialize(destination.path())
            .expect("materialize raw fixtures");
        assert!(
            report.exact_bytes_and_paths
                && report.exact_file_directory_modes
                && report.exact_symlink_modes
        );
        let raw = OsString::from("한글😀.txt");
        assert_eq!(
            fs::read(destination.path().join("fixture").join(raw)).expect("same raw name"),
            [0, 255, 13, 10]
        );
        assert_eq!(
            fs::read_link(destination.path().join("fixture/self")).expect("same self link"),
            Path::new("self")
        );
        assert_eq!(
            fs::read_link(destination.path().join("fixture/dangling")).expect("same dangling link"),
            Path::new("missing-parent/file")
        );
        assert_eq!(
            fs::metadata(destination.path().join("fixture/program"))
                .expect("file bits")
                .permissions()
                .mode()
                & 0o7777,
            0o751
        );
        assert_eq!(
            fs::metadata(destination.path().join("fixture/empty"))
                .expect("dir bits")
                .permissions()
                .mode()
                & 0o7777,
            0o711
        );
        fs::write(destination.path().join("fixture/unrecorded"), b"extra")
            .expect("unexpected entry");
        assert!(
            archive.verify(destination.path()).is_err(),
            "closed-tree path set must match"
        );
    });
}

#[test]
fn preflight_rejects_file_directory_and_symlink_parent_collisions_without_writes() {
    let (_source, bundle) = captured();
    with_archive(&bundle.path().join("one"), |archive| {
        let destination = tempdir().expect("private view");
        let outside = tempdir().expect("outside sentinel");
        fs::write(outside.path().join("sentinel"), b"untouched").expect("outside contents");
        symlink(outside.path(), destination.path().join("fixture")).expect("malicious parent");
        assert!(archive.materialize(destination.path()).is_err());
        assert_eq!(
            fs::read(outside.path().join("sentinel")).expect("sentinel"),
            b"untouched"
        );
        assert_eq!(
            fs::read_dir(outside.path()).expect("outside list").count(),
            1
        );
        fs::remove_file(destination.path().join("fixture")).expect("remove owned link");
        fs::create_dir(destination.path().join("fixture")).expect("existing merge directory");
        fs::write(destination.path().join("fixture/program"), b"collision").expect("collision");
        assert!(archive.materialize(destination.path()).is_err());
        assert_eq!(
            fs::read_dir(destination.path().join("fixture"))
                .expect("entry set")
                .count(),
            1
        );
        assert_eq!(
            fs::read(destination.path().join("fixture/program")).expect("collision untouched"),
            b"collision"
        );
        fs::remove_file(destination.path().join("fixture/program"))
            .expect("remove owned collision");
        fs::set_permissions(
            destination.path().join("fixture"),
            fs::Permissions::from_mode(0o700),
        )
        .expect("mismatching directory mode");
        assert!(archive.materialize(destination.path()).is_err());
        assert_eq!(
            fs::read_dir(destination.path().join("fixture"))
                .expect("empty unchanged")
                .count(),
            0
        );
    });
}

#[test]
fn root_links_and_invalid_cli_flags_fail_before_mutation() {
    let parent = tempdir().expect("parent");
    let destination = tempdir().expect("destination");
    symlink(destination.path(), parent.path().join("root")).expect("root link");
    assert!(
        !native("materialize", Some(&parent.path().join("root")))
            .status
            .success()
    );
    let invalid = Command::new(env!("CARGO_BIN_EXE_krds-fixture-assets"))
        .env_clear()
        .env("PATH", "")
        .args(["materialize", "--root"])
        .arg(destination.path())
        .args(["--output", "unused"])
        .output()
        .expect("invalid command");
    assert!(!invalid.status.success());
    assert_eq!(
        fs::read_dir(destination.path())
            .expect("no mutation")
            .count(),
        0
    );
}

fn invalid_entry(path: &[u8], kind: Kind) -> Entry {
    Entry {
        path_base64: STANDARD.encode(path),
        path_utf8: String::from_utf8(path.to_vec()).ok(),
        kind,
        mode: 0o755,
        bytes: None,
        sha256: None,
        target_base64: None,
    }
}

#[test]
fn malformed_filename_bytes_remain_exact_or_return_the_original_os_error() {
    use flate2::{Compression, GzBuilder};
    use std::io::Write;
    let destination = tempdir().expect("private view");
    let original = tempdir().expect("original filesystem probe");
    fs::create_dir(original.path().join("fixture")).expect("original parent");
    let name = OsString::from_vec(vec![b'n', 0xff, b'.', b't', b'x', b't']);
    let payload = [0, 255, 13, 10];
    let mut encoder = GzBuilder::new()
        .mtime(0)
        .operating_system(255)
        .write(Vec::new(), Compression::new(9));
    encoder.write_all(&payload).expect("native encoding");
    let compressed = encoder.finish().expect("native gzip");
    let digest = sha256(&payload);
    let mut file = invalid_entry(b"fixture/n\xff.txt", Kind::File);
    file.path_utf8 = None;
    file.mode = 0o644;
    file.bytes = Some(payload.len() as u64);
    file.sha256 = Some(digest.clone());
    let manifest = Manifest {
        schema: SCHEMA.into(),
        origin_platform: std::env::consts::OS.into(),
        entries: vec![invalid_entry(b"fixture", Kind::Directory), file],
        closed_trees: vec![STANDARD.encode(b"fixture")],
        objects: BTreeMap::from([(
            digest.clone(),
            Object {
                bytes: payload.len() as u64,
                gzip_bytes: compressed.len() as u64,
                gzip_sha256: sha256(&compressed),
            },
        )]),
    };
    let bytes = serde_json::to_vec(&manifest).expect("raw path manifest");
    let objects = [(digest.as_str(), compressed.as_slice())];
    let archive =
        Archive::new(&bytes, &sha256(&bytes), &objects).expect("exact raw path representation");
    match fs::write(original.path().join("fixture").join(&name), payload) {
        Ok(()) => {
            let report = archive
                .materialize(destination.path())
                .expect("supported raw-byte filename");
            assert!(report.exact_bytes_and_paths);
            assert_eq!(
                fs::read(destination.path().join("fixture").join(name)).expect("same OS bytes"),
                payload
            );
        }
        Err(original_error) => {
            let error = archive
                .materialize(destination.path())
                .expect_err("unsupported filesystem must fail closed");
            assert!(
                error.ends_with(&original_error.to_string()),
                "{error} must retain {original_error}"
            );
            assert_eq!(
                fs::read_dir(destination.path().join("fixture"))
                    .expect("no lossy alias")
                    .count(),
                0
            );
        }
    }
}

#[test]
fn manifest_rejects_traversal_duplicates_and_escaping_links() {
    let empty = || Manifest {
        schema: SCHEMA.into(),
        origin_platform: "test".into(),
        entries: vec![],
        closed_trees: vec![],
        objects: BTreeMap::<String, Object>::new(),
    };
    for path in [
        b"../outside".as_slice(),
        b"/absolute",
        b"safe/../../outside",
        b"safe//alias",
        b"safe/./alias",
        b"nul\0name",
    ] {
        let mut manifest = empty();
        manifest.entries.push(invalid_entry(path, Kind::Directory));
        assert!(manifest.validate().is_err(), "invalid archive path");
    }
    let mut manifest = empty();
    manifest.entries = vec![
        invalid_entry(b"same", Kind::Directory),
        invalid_entry(b"same", Kind::Directory),
    ];
    assert!(manifest.validate().is_err(), "duplicate path");
    let target = b"../../outside";
    let mut link = invalid_entry(b"fixture/link", Kind::Symlink);
    link.bytes = Some(target.len() as u64);
    link.sha256 = Some(sha256(target));
    link.target_base64 = Some(STANDARD.encode(target));
    manifest.entries = vec![invalid_entry(b"fixture", Kind::Directory), link];
    assert!(manifest.validate().is_err(), "escaping link");
}

#[test]
fn sealed_and_decoded_corruption_fails_before_any_output() {
    let (_source, bundle) = captured();
    let path = bundle.path().join("one");
    let bytes = fs::read(path.join("manifest.json")).expect("manifest");
    assert!(
        Archive::new(&bytes, &"0".repeat(64), &[]).is_err(),
        "manifest tampering"
    );
    let mut manifest: Manifest = serde_json::from_slice(&bytes).expect("manifest data");
    let mut objects: Vec<_> = manifest
        .objects
        .keys()
        .map(|hash| {
            (
                hash.clone(),
                fs::read(path.join("objects").join(format!("{hash}.gz"))).expect("object data"),
            )
        })
        .collect();
    objects[0].1[10] ^= 1;
    let borrowed: Vec<_> = objects
        .iter()
        .map(|(hash, data)| (hash.as_str(), data.as_slice()))
        .collect();
    assert!(
        Archive::new(&bytes, &sha256(&bytes), &borrowed).is_err(),
        "compressed tampering"
    );
    let descriptor = manifest.objects.get_mut(&objects[0].0).expect("descriptor");
    descriptor.gzip_sha256 = sha256(&objects[0].1);
    let altered = serde_json::to_vec(&manifest).expect("new descriptor");
    assert!(
        Archive::new(&altered, &sha256(&altered), &borrowed).is_err(),
        "decoded tampering cannot be resealed as original bytes"
    );
}
