//! Native binary replay of actual original processes; Python/Node are not used.
use serde_json::Value;
use std::{fs, path::Path, process::Command};

#[test]
fn actual_switch_cli_argv_stdout_stderr_exit_backup_bytes_and_modes() {
    let source_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let profile = krds_host_profiles::select(source_root, std::env::consts::OS).unwrap();
    assert_eq!(profile.case_count, 27);
    assert_eq!(profile.error_cases, 1);
    let records = fs::read_to_string(source_root.join(profile.case_path)).unwrap();
    for line in records.lines() {
        let record: Value = serde_json::from_str(line).unwrap();
        let input = &record["args"][0];
        let root = native_support::port::switch::prepare_fixture(input).unwrap();
        for (index, args) in input["steps"].as_array().unwrap().iter().enumerate() {
            let launched = Command::new(env!("CARGO_BIN_EXE_krds-native-support"))
                .arg("--root")
                .arg(&root)
                .arg("switch-ai-mode")
                .args(args.as_array().unwrap().iter().map(|v| v.as_str().unwrap()))
                .output();
            if record.get("error").is_some() {
                assert_eq!(launched.unwrap_err().raw_os_error(), Some(7));
                assert!(!root.join(".env").exists());
                continue;
            }
            let output = launched.unwrap();
            let expected = &record["ok"][index];
            assert_eq!(
                output.status.code(),
                expected["status"].as_i64().map(|n| n as i32),
                "{} step {index} exit",
                input["id"]
            );
            assert_eq!(
                output.stdout,
                expected["stdout"].as_str().unwrap().as_bytes(),
                "{} step {index} stdout",
                input["id"]
            );
            assert_eq!(
                output.stderr,
                expected["stderr"].as_str().unwrap().as_bytes(),
                "{} step {index} stderr",
                input["id"]
            );
            let files = native_support::port::switch::env_snapshot(&root);
            assert_eq!(
                serde_json::to_string(&files).unwrap(),
                serde_json::to_string(&expected["files"]).unwrap(),
                "{} step {index} files",
                input["id"]
            );
            if input["id"] == "backup-directory" && index == 0 {
                // The original cp puts .env inside a directory destination.
                assert_eq!(
                    fs::read(root.join(".env.cloud-backup/.env")).unwrap(),
                    b"ANTHROPIC_API_KEY=dummy-current\n"
                );
            }
        }
    }
}

#[test]
fn actual_owl_cli_stdout_stderr_exit_and_written_files() {
    let records = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("reference/owl-processes.jsonl"),
    )
    .unwrap();
    for line in records.lines() {
        let record: Value = serde_json::from_str(line).unwrap();
        let root = Path::new(record["root"].as_str().unwrap());
        if root.exists() {
            fs::remove_dir_all(root).unwrap();
        }
        fs::create_dir_all(root.join("scripts")).unwrap();
        for name in [
            "jargon-dictionary.json",
            "agency-issues.json",
            "krds-ontology.owl",
            "ontology-report.json",
        ] {
            let _ = fs::remove_file(root.join(name));
        }
        let input = &record["input"];
        for (name, descriptor) in input["initial"].as_object().into_iter().flatten() {
            let target = root.join(name);
            if descriptor["type"] == "directory" {
                fs::create_dir_all(target).unwrap();
            } else if descriptor["type"] == "symlink" {
                std::os::unix::fs::symlink(descriptor["target"].as_str().unwrap(), target).unwrap();
            } else if descriptor["type"] == "file" {
                use base64::{Engine, engine::general_purpose::STANDARD};
                fs::write(
                    target,
                    STANDARD
                        .decode(descriptor["base64"].as_str().unwrap())
                        .unwrap(),
                )
                .unwrap();
            }
        }
        for (key, name) in [
            ("jargon", "jargon-dictionary.json"),
            ("issues", "agency-issues.json"),
        ] {
            let virtual_name = format!("/virtual/krds/{name}");
            if input["initial"].get(name).is_some() {
                continue;
            }
            if input["missing"]
                .as_array()
                .is_some_and(|a| a.contains(&Value::String(virtual_name)))
            {
                continue;
            }
            let text = input[format!("{key}Raw")]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| serde_json::to_string(&input[key]).unwrap());
            fs::write(root.join(name), text).unwrap();
        }
        let output = Command::new(env!("CARGO_BIN_EXE_krds-native-support"))
            .arg("--root")
            .arg(root)
            .arg("export-owl")
            .args(
                record["args"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap()),
            )
            .env(
                "PYTHONHASHSEED",
                input["seed_env"]
                    .as_str()
                    .map(str::to_string)
                    .unwrap_or_else(|| input["seed"].to_string()),
            )
            .env("KRDS_OWL_NOW", input["now"].as_str().unwrap())
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            record["status"].as_i64().map(|n| n as i32),
            "{} exit",
            input["id"]
        );
        assert_eq!(
            output.stdout,
            record["stdout"].as_str().unwrap().as_bytes(),
            "{} stdout",
            input["id"]
        );
        assert_eq!(
            output.stderr,
            record["stderr"].as_str().unwrap().as_bytes(),
            "{} stderr",
            input["id"]
        );
        for name in ["krds-ontology.owl", "ontology-report.json"] {
            let expected = record["files"].get(name);
            assert_eq!(
                root.join(name).is_file(),
                expected.is_some(),
                "{} {name} presence",
                input["id"]
            );
            if let Some(expected) = expected {
                assert_eq!(
                    fs::read(root.join(name)).unwrap(),
                    expected.as_str().unwrap().as_bytes(),
                    "{} {name}",
                    input["id"]
                );
            }
        }
    }
}
