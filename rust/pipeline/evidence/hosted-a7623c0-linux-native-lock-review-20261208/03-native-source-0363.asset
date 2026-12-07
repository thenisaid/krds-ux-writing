use krds_pipeline::{checks, files, runner::Runner, stage};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

fn private_namespace_source(tmp: &tempfile::TempDir) -> PathBuf {
    let source = tmp.path().join("namespace-source");
    fs::create_dir_all(source.join("rust/cli/fixtures/input")).unwrap();
    let source = fs::canonicalize(source).unwrap();
    files::json(
        &source.join("rust/cli/fixtures/cli-cases.json"),
        &json!({"cases":[
            {"cwd":source.join("rust/cli/fixtures/input")},
            {"cwd":source.join("rust/cli/fixtures/input")}
        ]}),
    )
    .unwrap();
    fs::create_dir_all(source.join("rust/characterization")).unwrap();
    fs::write(
        source.join("rust/characterization/source-root.txt"),
        source.to_str().unwrap(),
    )
    .unwrap();
    source
}

fn read_report(path: impl AsRef<std::path::Path>) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn namespace_preflights_keep_both_observations_before_any_cargo_process() {
    let tmp = tempfile::tempdir().unwrap();
    let source = private_namespace_source(&tmp);
    let recording = fs::read(source.join("rust/cli/fixtures/cli-cases.json")).unwrap();
    let root = fs::read(source.join("rust/characterization/source-root.txt")).unwrap();
    let mut runner = Runner::new(&tmp.path().join("reports"), None).unwrap();
    let error = checks::run_selected(
        &source,
        "core",
        Some("cli,domain,native-support"),
        &mut runner,
    )
    .unwrap_err();
    // Both preflights must complete before the deliberately absent manifest
    // is checked. No Cargo process or absolute original fixture is needed.
    assert!(
        error.starts_with("missing real manifest/committed lockfile:"),
        "{error}"
    );
    let cli = read_report(runner.out.join("fixture-namespace.json"));
    let original = read_report(runner.out.join("fixture-namespace-original-root.json"));
    for report in [&cli, &original] {
        assert_eq!(report["schema"], "krds/fixture-namespace@1");
        assert_eq!(report["passed"], true);
        assert_eq!(report["recorded_cli_cases"], 2);
        assert_eq!(report["cli_recording_sha256"], files::hash(&recording));
        assert_eq!(report["execution_source"], json!(source));
        assert_eq!(report["paths_and_assertions_unchanged"], true);
    }
    assert_eq!(cli["original_source_root_required"], false);
    assert_eq!(original["original_source_root_required"], true);
    assert!(runner.events.is_empty());
    assert!(!runner.out.join("commands.json").exists());
    assert_eq!(
        fs::read(source.join("rust/cli/fixtures/cli-cases.json")).unwrap(),
        recording
    );
    assert_eq!(
        fs::read(source.join("rust/characterization/source-root.txt")).unwrap(),
        root
    );
}

#[test]
fn namespace_original_root_rejection_retains_the_successful_cli_observation() {
    let tmp = tempfile::tempdir().unwrap();
    let source = private_namespace_source(&tmp);
    fs::write(
        source.join("rust/characterization/source-root.txt"),
        "outside-recorded-root\n",
    )
    .unwrap();
    let mut runner = Runner::new(&tmp.path().join("reports"), None).unwrap();
    let error = checks::run_selected(&source, "core", Some("cli,domain"), &mut runner).unwrap_err();
    assert!(
        error.contains("require the unchanged original root"),
        "{error}"
    );
    let cli = read_report(runner.out.join("fixture-namespace.json"));
    let original = read_report(runner.out.join("fixture-namespace-original-root.json"));
    assert_eq!(cli["passed"], true);
    assert_eq!(cli["original_source_root_required"], false);
    assert_eq!(original["passed"], false);
    assert_eq!(original["original_source_root_required"], true);
    assert_eq!(original["path_bound_test_processes_started"], 0);
    assert!(original["error"].as_str().unwrap().contains(&error));
    assert!(runner.events.is_empty());
}

#[test]
fn namespace_report_collisions_remain_errors_and_preserve_both_existing_bytes() {
    let tmp = tempfile::tempdir().unwrap();
    let source = private_namespace_source(&tmp);
    let mut runner = Runner::new(&tmp.path().join("reports"), None).unwrap();
    let error = checks::run_selected(&source, "core", Some("cli,domain"), &mut runner).unwrap_err();
    assert!(
        error.starts_with("missing real manifest/committed lockfile:"),
        "{error}"
    );
    let cli_path = runner.out.join("fixture-namespace.json");
    let original_path = runner.out.join("fixture-namespace-original-root.json");
    let cli_bytes = fs::read(&cli_path).unwrap();
    let original_bytes = fs::read(&original_path).unwrap();
    let error = checks::run_selected(&source, "core", Some("cli,domain"), &mut runner).unwrap_err();
    assert!(error.contains("refusing output collision"));
    assert_eq!(fs::read(&cli_path).unwrap(), cli_bytes);
    assert_eq!(fs::read(&original_path).unwrap(), original_bytes);
    assert!(runner.events.is_empty());

    let mut second = Runner::new(&tmp.path().join("second-report-collision"), None).unwrap();
    let existing = second.out.join("fixture-namespace-original-root.json");
    let captured = b"existing independent observation\n";
    files::create(&existing, captured).unwrap();
    let error = checks::run_selected(&source, "core", Some("cli,domain"), &mut second).unwrap_err();
    assert!(error.contains("refusing output collision"));
    assert!(error.contains("fixture-namespace-original-root.json"));
    assert_eq!(fs::read(existing).unwrap(), captured);
    assert_eq!(
        read_report(second.out.join("fixture-namespace.json"))["passed"],
        true
    );
    assert!(second.events.is_empty());
}

#[test]
fn native_git_clone_accepts_unicode_private_paths_and_preserves_source_index() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source-서울😀");
    fs::create_dir(&source).unwrap();
    let source = fs::canonicalize(source).unwrap();
    let filename = "guide-데이터😀.asset";
    let bytes = "서울😀\0private\n".as_bytes();
    fs::write(source.join(filename), bytes).unwrap();
    let mut setup = Runner::new(&tmp.path().join("setup"), None).unwrap();
    for (name, args) in [
        ("private Unicode Git init", vec!["init", "--quiet"]),
        ("private Unicode Git index", vec!["add", "--", filename]),
        (
            "private Unicode Git commit",
            vec![
                "-c",
                "user.name=Pipeline fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "--no-gpg-sign",
                "--quiet",
                "-m",
                "private Unicode fixture",
            ],
        ),
    ] {
        setup
            .run(
                name,
                "git",
                &args.into_iter().map(str::to_owned).collect::<Vec<_>>(),
                &source,
            )
            .unwrap();
    }
    let index = fs::read(source.join(".git/index")).unwrap();
    let requested = tmp.path().join("view-도구😀");
    let mut runner = Runner::new(&tmp.path().join("reports"), None).unwrap();
    let view = stage::prepare(&source, &mut runner, Some(&requested)).unwrap();
    assert_eq!(view.root, fs::canonicalize(&requested).unwrap());
    assert_eq!(fs::read(view.root.join(filename)).unwrap(), bytes);
    assert_eq!(fs::read(source.join(".git/index")).unwrap(), index);
    let clone = runner
        .events
        .iter()
        .find(|event| event["name"] == "private Git object copy without checkout or shared index")
        .unwrap();
    assert_eq!(clone["exit_code"], 0);
    assert_eq!(clone["timed_out"], false);
    let args = clone["args"].as_array().unwrap();
    assert!(
        args[args.len() - 2]
            .as_str()
            .unwrap()
            .ends_with("source-서울😀")
    );
    assert!(
        args[args.len() - 1]
            .as_str()
            .unwrap()
            .ends_with("view-도구😀")
    );
    #[cfg(windows)]
    {
        assert!(source.as_os_str().to_str().unwrap().starts_with(r"\\?\"));
        for arg in &args[args.len() - 2..] {
            assert!(!arg.as_str().unwrap().starts_with(r"\\?\"));
        }
        assert!(args.iter().any(|arg| arg == "core.longpaths=true"));
    }
    let retained = view.retain().unwrap();
    assert_eq!(retained, runner.out.join("workspace"));
    assert!(!requested.exists());
    assert_eq!(fs::read(retained.join(filename)).unwrap(), bytes);
    assert_eq!(fs::read(source.join(".git/index")).unwrap(), index);
}
