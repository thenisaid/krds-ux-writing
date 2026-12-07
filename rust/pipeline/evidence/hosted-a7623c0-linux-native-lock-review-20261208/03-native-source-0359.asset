use krds_pipeline::{bootstrap, files, runner::Runner, stage};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const PREPARATION: &[&str] = &[
    "private pinned Rust toolchain",
    "actual WASM and Linux Rust targets",
    "wasm-bindgen-cli",
    "cargo-zigbuild",
    "verify every installed pinned tool",
    "existing production Rust Vercel producer",
];

fn source_model(root: &Path) -> Value {
    let published = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let manifest: Value =
        serde_json::from_slice(&files::read(&published.join(bootstrap::MANIFEST)).unwrap())
            .unwrap();
    let paths = manifest["inputs"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .chain([bootstrap::MANIFEST, bootstrap::BINARY]);
    for relative in paths {
        let source = published.join(relative);
        let target = root.join(relative);
        files::copy(&source, &target).unwrap();
        fs::set_permissions(target, fs::metadata(source).unwrap().permissions()).unwrap();
    }
    bootstrap::bundle(root).unwrap()
}

// Journal/output models only. These fake payload bytes are never called a
// site, executed, compared to Original or passed to production qualification.
fn reports_model(root: &Path) -> (PathBuf, Value, Value, Value) {
    let manifest = source_model(root);
    let setup = root.join(bootstrap::SETUP);
    let input = json!({"schema":"krds/vercel-private-tools@1","bundle":manifest,
        "isolated":true,"initial_tools":null,"initial_tools_error":"private missing-tool model","account_calls":0});
    files::json(&setup.join("bootstrap-input.json"), &input).unwrap();
    let mut commands = Vec::new();
    for (index, label) in PREPARATION.iter().enumerate() {
        let stdout = b"private journal model\n";
        files::create(&setup.join(format!("{index:03}.stdout")), stdout).unwrap();
        files::create(&setup.join(format!("{index:03}.stderr")), b"").unwrap();
        commands.push(
            json!({"label":label,"program":setup.join("cargo/bin/cargo"),
            "argv":["private validation model"],"exit":0,"launch_error":null,
            "stdout_sha256":files::hash(stdout),"stderr_sha256":files::hash(b"")}),
        );
    }
    let commands = json!(commands);
    files::json(&setup.join("commands.json"), &commands).unwrap();
    let payload = root.join("rust/default-build/.vercel/output");
    let mut result = json!({"schema":"krds/vercel-bootstrap-result@1","completed":true,
        "account_calls":0,"setup_directory":setup,"payload_directory":payload,
        "bundle_manifest_sha256":bootstrap::MANIFEST_SHA256});
    for (path, field) in [
        ("static/public/rust-assets.json", "site_manifest_sha256"),
        (
            "functions/api/generate.func/executable",
            "executable_sha256",
        ),
        ("config.json", "routing_config_sha256"),
    ] {
        let bytes = format!("private output anchor model {path}\n").into_bytes();
        files::create(&payload.join(path), &bytes).unwrap();
        result[field] = json!(files::hash(&bytes));
    }
    files::json(&setup.join("result.json"), &result).unwrap();
    (setup, input, commands, result)
}

fn replace(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

#[test]
fn actual_staged_bootstrap_keeps_all_sealed_source_inputs_and_excludes_credentials() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    let expected = source_model(&source);
    for path in [
        "rust/default-build/.env",
        "rust/default-build/evidence/extra.json",
        "rust/.npmrc",
    ] {
        files::create(&source.join(path), b"excluded marker\n").unwrap();
    }
    let output = tmp.path().join("staged");
    let report = stage::copy_inputs(&source, &output).unwrap();
    assert_eq!(bootstrap::bundle(&output).unwrap(), expected);
    assert_eq!(
        report["source_files"][bootstrap::BINARY]["sha256"],
        bootstrap::BINARY_SHA256
    );
    assert_eq!(
        report["source_files"][bootstrap::MANIFEST]["sha256"],
        bootstrap::MANIFEST_SHA256
    );
    #[cfg(unix)]
    assert_eq!(files::mode(&output.join(bootstrap::BINARY)).unwrap(), 0o755);
    for path in [
        "rust/default-build/.env",
        "rust/default-build/evidence/extra.json",
        "rust/.npmrc",
    ] {
        assert!(!output.join(path).exists());
    }
    assert!(stage::copy_inputs(&source, &output).is_err());
    assert_eq!(bootstrap::bundle(&output).unwrap(), expected);
}

#[test]
fn bootstrap_missing_or_changed_entry_inputs_fail_with_exact_byte_custody() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    let original = source_model(&source);
    for (path, seal) in original["inputs"].as_object().unwrap() {
        let input = source.join(path);
        let bytes = files::read(&input).unwrap();
        fs::remove_file(&input).unwrap();
        assert!(bootstrap::bundle(&source).unwrap_err().contains(path));
        files::create(&input, b"altered private entry model\n").unwrap();
        let error = bootstrap::bundle(&source).unwrap_err();
        assert!(error.contains(path));
        assert!(error.contains(seal["sha256"].as_str().unwrap()));
        assert!(error.contains(&files::hash(b"altered private entry model\n")));
        fs::write(input, bytes).unwrap();
    }
    let path = source.join(bootstrap::MANIFEST);
    let bytes = files::read(&path).unwrap();
    fs::write(&path, b"altered manifest model\n").unwrap();
    let error = bootstrap::bundle(&source).unwrap_err();
    assert!(error.contains(bootstrap::MANIFEST_SHA256));
    assert!(error.contains(&files::hash(b"altered manifest model\n")));
    fs::write(path, bytes).unwrap();
    let path = source.join(bootstrap::BINARY);
    let bytes = files::read(&path).unwrap();
    fs::write(&path, b"altered binary model\n").unwrap();
    assert!(
        bootstrap::bundle(&source)
            .unwrap_err()
            .contains(bootstrap::BINARY_SHA256)
    );
    fs::write(path, bytes).unwrap();
    assert_eq!(bootstrap::bundle(&source).unwrap(), original);
}

#[test]
fn preparation_and_result_reject_nonisolated_incomplete_or_unanchored_reports() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    let (setup, input, _, result) = reports_model(&source);
    let baseline = bootstrap::validate_reports(&source, &setup).unwrap();
    assert_eq!(baseline["full_runtime_qualification_still_required"], true);
    assert_eq!(
        baseline["independent_output_anchors"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    for field in [
        "isolated",
        "initial_tools",
        "initial_tools_error",
        "account_calls",
        "bundle",
    ] {
        let mut invalid = input.clone();
        invalid[field] = match field {
            "isolated" => json!(false),
            "initial_tools" => json!({}),
            "initial_tools_error" => json!(""),
            "account_calls" => json!(1),
            _ => json!({}),
        };
        replace(&setup.join("bootstrap-input.json"), &invalid);
        assert!(
            bootstrap::validate_reports(&source, &setup).is_err(),
            "accepted {field}"
        );
    }
    replace(&setup.join("bootstrap-input.json"), &input);
    for field in [
        "completed",
        "account_calls",
        "setup_directory",
        "payload_directory",
        "bundle_manifest_sha256",
        "site_manifest_sha256",
        "executable_sha256",
        "routing_config_sha256",
    ] {
        let mut invalid = result.clone();
        invalid[field] = match field {
            "completed" => json!(false),
            "account_calls" => json!(1),
            _ => json!("different private model"),
        };
        replace(&setup.join("result.json"), &invalid);
        assert!(
            bootstrap::validate_reports(&source, &setup).is_err(),
            "accepted {field}"
        );
    }
    replace(&setup.join("result.json"), &result);
    let executable =
        source.join("rust/default-build/.vercel/output/functions/api/generate.func/executable");
    let original = files::read(&executable).unwrap();
    fs::write(&executable, b"changed output anchor model\n").unwrap();
    assert!(
        bootstrap::validate_reports(&source, &setup)
            .unwrap_err()
            .contains("output seal differs")
    );
    fs::write(executable, original).unwrap();
    assert_eq!(
        bootstrap::validate_reports(&source, &setup).unwrap(),
        baseline
    );
}

#[test]
fn preparation_requires_every_successful_step_and_each_exact_paired_stream() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    let (setup, _, commands, _) = reports_model(&source);
    for field in [
        "exit",
        "launch_error",
        "argv",
        "required_step",
        "stdout_sha256",
    ] {
        let mut invalid = commands.clone();
        match field {
            "exit" => invalid[0]["exit"] = json!(1),
            "launch_error" => invalid[0]["launch_error"] = json!("private model spawn failure"),
            "argv" => invalid[0]["argv"] = Value::Null,
            "required_step" => invalid[0]["label"] = json!("unrelated private step"),
            _ => invalid[0]["stdout_sha256"] = json!("0".repeat(64)),
        }
        replace(&setup.join("commands.json"), &invalid);
        assert!(
            bootstrap::validate_reports(&source, &setup).is_err(),
            "accepted {field}"
        );
    }
    replace(&setup.join("commands.json"), &commands);
    fs::remove_file(setup.join("000.stderr")).unwrap();
    assert!(bootstrap::validate_reports(&source, &setup).is_err());
    files::create(&setup.join("000.stderr"), b"").unwrap();
    fs::write(setup.join("000.stdout"), b"changed retained stream model\n").unwrap();
    assert!(
        bootstrap::validate_reports(&source, &setup)
            .unwrap_err()
            .contains("stream seal differs")
    );
}

#[test]
fn failed_preparation_retains_all_attempt_streams_without_copying_tools_or_credentials() {
    let tmp = tempfile::tempdir().unwrap();
    let setup = tmp.path().join("setup");
    for (name, bytes) in [
        (
            "bootstrap-input.json",
            b"private failed input model\n".as_slice(),
        ),
        (
            "commands.json",
            b"[{\"exit\":null,\"launch_error\":\"model\"}]\n".as_slice(),
        ),
        ("000.stdout", b"".as_slice()),
        ("000.stderr", b"private spawn error model\n".as_slice()),
        (".env", b"excluded marker\n".as_slice()),
        ("cargo/bin/cargo", b"excluded compiler model\n".as_slice()),
    ] {
        files::create(&setup.join(name), bytes).unwrap();
    }
    let output = files::reserve(&tmp.path().join("output")).unwrap();
    let report = bootstrap::retain_preparation(&setup, &output).unwrap();
    assert_eq!(report["setup_created"], true);
    assert_eq!(report["files"].as_array().unwrap().len(), 4);
    for name in [
        "bootstrap-input.json",
        "commands.json",
        "000.stdout",
        "000.stderr",
    ] {
        assert_eq!(
            files::read(&output.join("bootstrap-tools-evidence").join(name)).unwrap(),
            files::read(&setup.join(name)).unwrap()
        );
    }
    assert!(!output.join("bootstrap-tools-evidence/result.json").exists());
    assert!(!output.join("bootstrap-tools-evidence/.env").exists());
    assert!(!output.join("bootstrap-tools-evidence/cargo").exists());
    assert!(bootstrap::retain_preparation(&setup, &output).is_err());
    assert_eq!(
        files::read(&setup.join(".env")).unwrap(),
        b"excluded marker\n"
    );
}

#[test]
fn isolated_command_preserves_absolute_unicode_paths_and_system_only_initial_environment() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("유니코드 source");
    let node = tmp.path().join("pinned node");
    let setup = source.join(bootstrap::SETUP);
    let runner = Runner::new(&tmp.path().join("output"), None).unwrap();
    let command = bootstrap::isolated_command(&source, &node, &setup, &runner).unwrap();
    assert_eq!(command.get_program(), node.as_os_str());
    assert_eq!(command.get_current_dir(), Some(source.as_path()));
    let argv = command.get_args().map(|v| v.to_owned()).collect::<Vec<_>>();
    assert_eq!(
        argv,
        [
            source.join(bootstrap::LOADER).into_os_string(),
            source.as_os_str().to_owned(),
            "--isolated".into(),
            "--out".into(),
            setup.into_os_string()
        ]
    );
    let env = command.get_envs().collect::<BTreeMap<_, _>>();
    assert_eq!(
        env[std::ffi::OsStr::new("PATH")],
        Some(std::ffi::OsStr::new(bootstrap::SYSTEM_PATH))
    );
    for key in [
        "RUSTUP_HOME",
        "CARGO_HOME",
        "CARGO_TARGET_DIR",
        "RUSTUP_TOOLCHAIN",
        "CC",
        "CXX",
        "AR",
    ] {
        assert!(
            env.get(std::ffi::OsStr::new(key))
                .copied()
                .flatten()
                .is_none()
        );
    }
    for key in ["GITHUB_TOKEN", "OPENAI_API_KEY", "VERCEL_TOKEN"] {
        assert!(!env.contains_key(std::ffi::OsStr::new(key)));
    }
    assert!(
        bootstrap::isolated_command(
            &source,
            Path::new("node"),
            &source.join(bootstrap::SETUP),
            &runner
        )
        .is_err()
    );
    assert!(
        bootstrap::isolated_command(&source, &node, &tmp.path().join("outside"), &runner).is_err()
    );
    assert!(!source.exists());
    assert!(runner.events.is_empty());
}

#[test]
fn unavailable_host_or_missing_bundle_refuses_before_launching_any_provider_program() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("absent-source");
    let mut runner = Runner::new(&tmp.path().join("output"), None).unwrap();
    let error = bootstrap::run(&source, &tmp.path().join("absent-node"), &mut runner).unwrap_err();
    if std::env::consts::OS == "linux" && std::env::consts::ARCH == "x86_64" {
        assert!(error.contains("ordinary directory"));
    } else {
        assert!(error.contains("requires actual Linux x86-64"));
    }
    assert!(runner.events.is_empty());
    assert!(!source.exists());
    assert!(!runner.out.join("isolated-bootstrap.json").exists());
}
