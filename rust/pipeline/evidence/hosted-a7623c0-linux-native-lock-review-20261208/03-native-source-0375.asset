use krds_pipeline::{
    checks, cli, files, fixtures, platform, products, reference,
    runner::{Runner, require_complete},
    stage,
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, io::Read, path::Path};

fn tar_bytes(name: &str, data: &[u8]) -> Vec<u8> {
    let mut tar = tar::Builder::new(Vec::new());
    let mut header = tar::Header::new_gnu();
    header.set_size(data.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    tar.append_data(&mut header, name, data).unwrap();
    tar.into_inner().unwrap()
}

#[test]
fn archive_preserves_actual_bytes_and_modes_and_refuses_overlap_or_collision() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("payload");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("krds-server"), b"native executable bytes").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(
            source.join("krds-server"),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }
    fs::write(source.join("data.json"), "{\"name\":\"서울😀\"}").unwrap();
    assert!(files::archive(&source, &source.join("inside.tar.gz")).is_err());
    assert!(files::archive(&source, &source.join("new/sub/archive.tar.gz")).is_err());
    assert!(!source.join("new").exists());
    let output = tmp.path().join("payload.tar.gz");
    let report = files::archive(&source, &output).unwrap();
    assert_eq!(report["sha256"], files::hash(&fs::read(&output).unwrap()));
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(
        fs::File::open(&output).unwrap(),
    ));
    let mut found = 0;
    for entry in tar.entries().unwrap() {
        let mut entry = entry.unwrap();
        let path = entry.path().unwrap().into_owned();
        let relative = path.strip_prefix("payload").unwrap();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, fs::read(source.join(relative)).unwrap());
        assert_eq!(entry.header().mtime().unwrap(), 0);
        #[cfg(unix)]
        assert_eq!(
            entry.header().mode().unwrap(),
            files::mode(&source.join(relative)).unwrap()
        );
        found += 1;
    }
    assert_eq!(found, 2);
    assert!(files::archive(&source, &output).is_err());
}

#[test]
fn external_anchor_rejects_altered_digest_or_metadata_spoof() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path().join("anchor");
    let bytes = b"original manifest";
    let digest = files::hash(bytes);
    fs::write(&p, format!("{digest}\n")).unwrap();
    assert_eq!(files::anchor(&p).unwrap(), digest);
    for bad in [
        format!("{digest}\n\n"),
        "a".repeat(63),
        "Z".repeat(64),
        format!("{digest}  manifest.json"),
    ] {
        fs::write(&p, bad).unwrap();
        assert!(files::anchor(&p).is_err());
    }
    let input = tmp.path().join("manifest.json");
    fs::write(&input, bytes).unwrap();
    let args = vec![
        "verify-hash".into(),
        "--input".into(),
        input.to_str().unwrap().into(),
        "--sha256".into(),
        digest,
    ];
    assert!(cli::run(&args).is_ok());
    fs::write(&input, b"changed manifest").unwrap();
    assert!(cli::run(&args).is_err());
}

#[test]
fn exact_git_blob_verification_rejects_extra_changed_and_unsafe_inputs() {
    assert_eq!(
        reference::git_blob(b""),
        "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"
    );
    let data = "서울시😀\n".as_bytes();
    let mut expected = BTreeMap::new();
    expected.insert("안내.txt".into(), (0o644, reference::git_blob(data)));
    let tmp = tempfile::tempdir().unwrap();
    let v = reference::unpack(
        &tar_bytes("안내.txt", data),
        &expected,
        &tmp.path().join("good"),
    )
    .unwrap();
    assert_eq!(v["안내.txt"]["bytes"], data.len());
    assert!(
        reference::unpack(
            &tar_bytes("안내.txt", b"normalized"),
            &expected,
            &tmp.path().join("bad")
        )
        .is_err()
    );
    assert!(
        reference::unpack(
            &tar_bytes("extra.js", data),
            &expected,
            &tmp.path().join("extra")
        )
        .is_err()
    );
    for name in ["../escape", "/absolute", ".env", "nested/.git/config"] {
        let record = format!("100644 blob {}\t{name}\0", reference::git_blob(data));
        assert!(reference::tracked(record.as_bytes()).is_err());
    }
    let record = format!("120000 blob {}\tlink\0", reference::git_blob(data));
    assert!(reference::tracked(record.as_bytes()).is_err());
}

#[test]
fn interpreter_absence_is_computed_from_files_and_installed_packages() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("usr/bin")).unwrap();
    assert!(products::interpreter_inventory(tmp.path()).is_ok());
    fs::write(tmp.path().join("usr/bin/python3.14"), b"x").unwrap();
    assert!(products::interpreter_inventory(tmp.path()).is_err());
    fs::remove_file(tmp.path().join("usr/bin/python3.14")).unwrap();
    fs::write(tmp.path().join("usr/bin/node"), b"x").unwrap();
    assert!(products::interpreter_inventory(tmp.path()).is_err());
    fs::remove_file(tmp.path().join("usr/bin/node")).unwrap();
    fs::create_dir_all(tmp.path().join("var/lib/dpkg")).unwrap();
    fs::write(
        tmp.path().join("var/lib/dpkg/status"),
        "Package: libpython3.14-stdlib\nStatus: install ok installed\nVersion: 3.14.0\n\n",
    )
    .unwrap();
    assert!(products::interpreter_inventory(tmp.path()).is_err());
    fs::write(
        tmp.path().join("var/lib/dpkg/status"),
        "Package: python3\nStatus: deinstall ok config-files\nVersion: 3.14.0\n\n",
    )
    .unwrap();
    assert!(products::interpreter_inventory(tmp.path()).is_ok());
}

#[test]
fn a_true_flag_cannot_substitute_for_complete_runtime_results() {
    for report in [
        json!({"passed":true}),
        json!({"passed":true,"complete":false}),
        json!({"passed":true,"failures":["한국😀"]}),
    ] {
        assert!(products::native_report(&report).is_err());
    }
    assert!(require_complete(&json!({"passed":true,"differences":[{}]}), "test").is_err());
    assert!(
        platform::qualify(
            &json!({"passed":true,"cases":[],"routes":[],"skipped":[]}),
            "vercel"
        )
        .is_err()
    );
}

#[test]
fn source_guards_detect_changed_records_assertions_and_locks() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("rust/proof")).unwrap();
    let case = tmp.path().join("rust/proof/cases.jsonl");
    fs::write(&case, "{\"input\":\"한😀\"}\n").unwrap();
    fs::write(tmp.path().join("rust/proof/Cargo.lock"), "lock").unwrap();
    fs::write(
        tmp.path().join("rust/proof/check.rs"),
        "assert_eq!(actual, expected);",
    )
    .unwrap();
    let before = stage::guarded(tmp.path()).unwrap();
    fs::write(&case, "{}\n").unwrap();
    assert_ne!(before, stage::guarded(tmp.path()).unwrap());
    fs::create_dir_all(tmp.path().join("rust/proof/target")).unwrap();
    fs::write(tmp.path().join("rust/proof/target/cache"), "generated").unwrap();
    assert!(
        !stage::inputs(tmp.path())
            .unwrap()
            .contains_key("rust/proof/target/cache")
    );
    fs::write(tmp.path().join(".env"), "private").unwrap();
    assert!(!stage::inputs(tmp.path()).unwrap().contains_key(".env"));
}

#[test]
fn staged_sources_retain_real_test_inputs_and_exclude_browser_state_and_downloads() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("source");
    let kept = [
        "rust/web-common/characterization/browser/original/radar-color-cases.json",
        "rust/characterization/generation-data.json",
        "rust/characterization/source-root.txt",
        "rust/characterization/body-order-original.json",
        "rust/web-common/src/lib.rs",
        "rust/proof/cases.jsonl",
        "rust/proof/Cargo.lock",
    ];
    let excluded = [
        "rust/browser-state/cookies.sqlite",
        "rust/research/zig-aarch64-macos-0.15.2/zig",
        "rust/research/zig-x86_64-linux-0.15.2.tar.xz",
        "rust/final-audit/inputs/payload",
        "rust/final-integration-audit/run-lint.py",
        "rust/verification/browser-final/current.js",
        "rust/web-common/characterization/browser/original/session.json",
        "rust/web-common/characterization/browser/live.log",
        "rust/pipeline/target/previous/workspace/loop.rs",
        "rust/native-support/reference/playwright-env/driver",
        "rust/proof/node_modules/runtime.js",
        ".env.local",
        ".npmrc",
        ".netrc",
        "rust/app/src/original.rs",
    ];
    for path in kept.iter().chain(excluded.iter()) {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "{\"fixture\":\"서울😀\"}").unwrap();
    }
    let before = stage::inputs(&root).unwrap();
    assert_eq!(
        before.values().filter(|v| v["kind"] != "directory").count(),
        kept.len()
    );
    for path in kept {
        assert!(before.contains_key(path), "required input omitted: {path}");
    }
    for path in excluded {
        assert!(
            !before.contains_key(path),
            "output staged as source: {path}"
        );
    }
    let copied = tmp.path().join("copy");
    stage::copy_inputs(&root, &copied).unwrap();
    assert_eq!(before, stage::inputs(&copied).unwrap());
    assert!(!copied.join("rust/browser-state").exists());
}

#[test]
fn staging_preserves_empty_fixture_directories_and_their_modes() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    let directory = source.join("rust/proof/read-fixtures/empty");
    fs::create_dir_all(&directory).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o750)).unwrap();
    }
    let destination = tmp.path().join("copy");
    let report = stage::copy_inputs(&source, &destination).unwrap();
    let copied = destination.join("rust/proof/read-fixtures/empty");
    assert!(copied.is_dir());
    assert_eq!(
        files::mode(&directory).unwrap(),
        files::mode(&copied).unwrap()
    );
    assert!(report["source_directories"]["rust/proof/read-fixtures/empty"].is_object());
    assert_eq!(
        stage::inputs(&source).unwrap(),
        stage::inputs(&destination).unwrap()
    );
}

#[cfg(unix)]
#[test]
fn stage_copies_relative_reference_links_without_reading_their_targets() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    fs::create_dir_all(source.join("rust/proof/fixtures")).unwrap();
    std::os::unix::fs::symlink("missing", source.join("rust/proof/fixtures/broken")).unwrap();
    std::os::unix::fs::symlink(".", source.join("rust/proof/fixtures/cycle")).unwrap();
    let output = tmp.path().join("copy");
    stage::copy_inputs(&source, &output).unwrap();
    assert_eq!(
        stage::inputs(&source).unwrap(),
        stage::inputs(&output).unwrap()
    );
    assert_eq!(
        fs::read_link(output.join("rust/proof/fixtures/broken")).unwrap(),
        Path::new("missing")
    );
    std::os::unix::fs::symlink("/outside", source.join("rust/proof/fixtures/absolute")).unwrap();
    assert!(stage::inputs(&source).is_err());
    fs::remove_file(source.join("rust/proof/fixtures/absolute")).unwrap();
    std::os::unix::fs::symlink("rust/proof", source.join("unexpected-link")).unwrap();
    assert!(stage::inputs(&source).is_err());
}

#[test]
fn process_environment_and_tool_paths_are_explicit_and_output_collisions_fail() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("logs");
    let bin = tmp.path().join("bin");
    fs::create_dir(&bin).unwrap();
    let runner = Runner::new(&out, Some(bin.clone())).unwrap();
    let command = runner.command("cargo", &[], tmp.path()).unwrap();
    let env: BTreeMap<_, _> = command
        .get_envs()
        .filter_map(|(k, v)| {
            v.map(|v| {
                (
                    k.to_string_lossy().into_owned(),
                    v.to_string_lossy().into_owned(),
                )
            })
        })
        .collect();
    assert_eq!(env["RUSTUP_TOOLCHAIN"], "1.99.1");
    assert!(env["PATH"].starts_with(fs::canonicalize(&bin).unwrap().to_str().unwrap()));
    assert_eq!(
        env["HOME"],
        fs::canonicalize(&out)
            .unwrap()
            .join("home")
            .to_str()
            .unwrap()
    );
    for key in env.keys() {
        assert!(
            !key.contains("TOKEN")
                && !key.contains("ANTHROPIC")
                && !key.contains("KV_REST")
                && !key.contains("SMTP")
        );
    }
    assert!(Runner::new(&out, None).is_err());
}

#[test]
fn explicit_check_subsets_cannot_silently_omit_or_duplicate_registered_members() {
    let all = checks::selected_crates("core", None).unwrap();
    assert!(all.contains(&"quality-core"));
    assert_eq!(
        checks::selected_crates("core", Some("http-host,cli")).unwrap(),
        ["http-host", "cli"]
    );
    for selection in ["", "http-host,http-host", "server-fake", "cli,"] {
        assert!(checks::selected_crates("core", Some(selection)).is_err());
    }
    assert!(checks::selected_crates("platform", Some("cli")).is_err());
}

#[test]
fn path_bound_tests_refuse_an_outside_recorded_cwd_before_any_cargo_process() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("private-source");
    let fixtures = source.join("rust/cli/fixtures/input");
    fs::create_dir_all(&fixtures).unwrap();
    let source = fs::canonicalize(source).unwrap();
    let fixtures = source.join("rust/cli/fixtures/input");
    let recording = source.join("rust/cli/fixtures/cli-cases.json");
    let outside = tmp.path().join("live-source/rust/cli/fixtures/input");
    files::json(&recording, &json!({"cases":[{"cwd":outside}]})).unwrap();
    let out = tmp.path().join("reports");
    let mut runner = Runner::new(&out, None).unwrap();
    let error = checks::run_selected(&source, "core", Some("cli"), &mut runner).unwrap_err();
    assert!(error.contains("refusing to seed"));
    assert!(!outside.exists());
    let report: Value =
        serde_json::from_slice(&fs::read(out.join("fixture-namespace.json")).unwrap()).unwrap();
    assert_eq!(report["passed"], false);
    assert_eq!(report["path_bound_test_processes_started"], 0);
    assert!(!out.join("001.stdout").exists());
    for name in ["domain", "native-support"] {
        let mut bound = Runner::new(&tmp.path().join(name), None).unwrap();
        assert!(checks::run_selected(&source, "core", Some(name), &mut bound).is_err());
        assert!(!bound.out.join("commands.json").exists());
        assert!(!outside.exists());
    }

    fs::write(
        &recording,
        serde_json::to_vec(&json!({"cases":[{"cwd":fixtures}]})).unwrap(),
    )
    .unwrap();
    assert!(checks::fixture_namespace(&source, false).is_ok());
    fs::create_dir_all(source.join("rust/characterization")).unwrap();
    fs::write(
        source.join("rust/characterization/source-root.txt"),
        "other-root\n",
    )
    .unwrap();
    assert!(checks::fixture_namespace(&source, true).is_err());
    fs::write(
        source.join("rust/characterization/source-root.txt"),
        source.to_str().unwrap(),
    )
    .unwrap();
    assert!(checks::fixture_namespace(&source, true).is_ok());
    fs::write(
        &recording,
        serde_json::to_vec(&json!({"cases":[{"cwd":fixtures},{"cwd":outside}]})).unwrap(),
    )
    .unwrap();
    assert!(checks::fixture_namespace(&source, false).is_err());
}

#[test]
fn successful_gate_cache_cleanup_cannot_remove_other_inputs_or_follow_links() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join("proof-targets");
    let target = base.join("0123456789abcdef");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("compiled-output"), "generated").unwrap();
    let outside = tmp.path().join("original-source");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("source.rs"), "unchanged 서울😀").unwrap();
    assert!(checks::clear_proof_cache(&base, &outside).is_err());
    assert!(checks::clear_proof_cache(&base, &base.join("other")).is_err());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&outside, target.join("outside-link")).unwrap();
    }
    checks::clear_proof_cache(&base, &target).unwrap();
    assert!(!target.exists());
    assert_eq!(
        fs::read_to_string(outside.join("source.rs")).unwrap(),
        "unchanged 서울😀"
    );
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&outside, &target).unwrap();
        assert!(checks::clear_proof_cache(&base, &target).is_err());
        assert!(target.is_symlink());
    }
}

#[test]
fn exclusively_owned_source_view_keeps_git_bytes_and_retains_only_its_created_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    fs::create_dir(&source).unwrap();
    let bytes = "서울😀\n".as_bytes();
    fs::write(source.join("guide.txt"), bytes).unwrap();
    let mut setup = Runner::new(&tmp.path().join("setup"), None).unwrap();
    setup
        .run(
            "private fixture Git init",
            "git",
            &["init".into(), "--quiet".into()],
            &source,
        )
        .unwrap();
    setup
        .run(
            "private fixture Git index",
            "git",
            &["add".into(), "--".into(), "guide.txt".into()],
            &source,
        )
        .unwrap();
    setup
        .run(
            "private fixture Git commit",
            "git",
            &[
                "-c".into(),
                "user.name=Pipeline fixture".into(),
                "-c".into(),
                "user.email=fixture@example.invalid".into(),
                "commit".into(),
                "--no-gpg-sign".into(),
                "--quiet".into(),
                "-m".into(),
                "fixture".into(),
            ],
            &source,
        )
        .unwrap();
    let index = fs::read(source.join(".git/index")).unwrap();
    let view_path = tmp.path().join("recorded-source-path");
    let mut runner = Runner::new(&tmp.path().join("stage"), None).unwrap();
    let view = stage::prepare(&source, &mut runner, Some(&view_path)).unwrap();
    assert_eq!(view.root, fs::canonicalize(&view_path).unwrap());
    assert_eq!(fs::read(view.root.join("guide.txt")).unwrap(), bytes);
    assert_eq!(fs::read(source.join(".git/index")).unwrap(), index);
    let retained = view.retain().unwrap();
    assert_eq!(retained, runner.out.join("workspace"));
    assert!(!view_path.exists());
    assert_eq!(fs::read(retained.join("guide.txt")).unwrap(), bytes);

    fs::create_dir(&view_path).unwrap();
    fs::write(view_path.join("existing.txt"), bytes).unwrap();
    let mut refused = Runner::new(&tmp.path().join("refused"), None).unwrap();
    assert!(stage::prepare(&source, &mut refused, Some(&view_path)).is_err());
    assert_eq!(fs::read(view_path.join("existing.txt")).unwrap(), bytes);
    assert!(!refused.out.join("workspace").exists());
    assert!(stage::prepare(&source, &mut refused, Some(&source.join("nested"))).is_err());
    assert!(!source.join("nested").exists());

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("missing", source.join("bad-source-link")).unwrap();
        let failed_path = tmp.path().join("failed-view");
        let mut failed = Runner::new(&tmp.path().join("failed"), None).unwrap();
        assert!(stage::prepare(&source, &mut failed, Some(&failed_path)).is_err());
        assert!(!failed_path.exists());
        assert!(failed.out.join("workspace/.git").is_dir());
        assert_eq!(fs::read(source.join(".git/index")).unwrap(), index);
    }
}

#[test]
fn arguments_and_seed_paths_cannot_reach_unowned_files() {
    let tmp_defaults = tempfile::tempdir().unwrap();
    let first = cli::fresh_reference_output(tmp_defaults.path()).unwrap();
    let second = cli::fresh_reference_output(tmp_defaults.path()).unwrap();
    assert_ne!(first, second);
    assert!(
        first.starts_with(
            tmp_defaults
                .path()
                .join("rust/pipeline/target/reference-tests")
        )
    );
    for args in [
        vec!["checks", "--profile", "core", "--profile", "platform"],
        vec!["checks", "--out"],
        vec!["checks", "--surprise", "x"],
    ] {
        assert!(cli::run(&args.into_iter().map(str::to_owned).collect::<Vec<_>>()).is_err());
    }
    for p in ["../a", "/root", "", "a/../b"] {
        assert!(!files::safe_relative(Path::new(p)));
    }
    let tmp = tempfile::tempdir().unwrap();
    assert!(
        fixtures::restore(
            &json!([["../escape", "file", "eA=="]]),
            &tmp.path().join("fixture")
        )
        .is_err()
    );
    assert!(!tmp.path().join("escape").exists());
}

#[test]
fn fixture_seed_parent_conflicts_fail_before_any_materialization() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tmp.path().join("outside");
    fs::create_dir(&outside).unwrap();
    for (name, seed) in [
        (
            "link-first",
            json!([
                ["parent", "symlink", "../outside"],
                ["parent/escape", "file", "eA=="]
            ]),
        ),
        (
            "link-last",
            json!([
                ["parent/escape", "file", "eA=="],
                ["parent", "symlink", "../outside"]
            ]),
        ),
        (
            "file-parent",
            json!([
                ["parent", "file", "eA=="],
                ["parent/escape", "file", "eA=="]
            ]),
        ),
        (
            "duplicate",
            json!([["name", "file", "eA=="], ["name", "file", "eQ=="]]),
        ),
    ] {
        let root = tmp.path().join(name);
        assert!(fixtures::restore(&seed, &root).is_err());
        assert!(!root.exists());
        assert!(!outside.join("escape").exists());
    }
}

#[cfg(unix)]
#[test]
fn public_cli_seed_reconstruction_keeps_links_and_every_recorded_file_exact() {
    let seed: Value = serde_json::from_slice(
        &fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/fixtures/seed.json")).unwrap(),
    )
    .unwrap();
    let records: Value = serde_json::from_slice(
        &fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/fixtures/cli-cases.json"))
            .unwrap(),
    )
    .unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("fixture");
    fixtures::restore(&seed, &root).unwrap();
    assert_eq!(
        fixtures::ordered_snapshot(&root, &records["filesBefore"]).unwrap(),
        records["filesBefore"]
    );
    assert!(files::tree(&root).is_err());
    assert!(fixtures::restore(&seed, &root).is_err());
    std::os::unix::fs::symlink("missing", root.join("broken")).unwrap();
    std::os::unix::fs::symlink(".", root.join("cycle")).unwrap();
    assert!(fixtures::ordered_snapshot(&root, &records["filesBefore"]).is_err());
    let links = fixtures::snapshot(&root).unwrap();
    assert!(
        links
            .as_array()
            .unwrap()
            .contains(&json!(["broken", "symlink", "missing"]))
    );
    assert!(
        links
            .as_array()
            .unwrap()
            .contains(&json!(["cycle", "symlink", "."]))
    );
}
