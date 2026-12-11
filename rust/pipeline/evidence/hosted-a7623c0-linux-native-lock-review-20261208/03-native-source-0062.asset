use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn paths(root: &Path, current: &Path, output: &mut HashSet<String>) {
    for entry in fs::read_dir(current)
        .unwrap_or_else(|e| panic!("fixture directory unreadable: {e}"))
        .map(|e| e.unwrap_or_else(|e| panic!("fixture entry unreadable: {e}")))
    {
        let file = entry.path();
        output.insert(
            file.strip_prefix(root)
                .unwrap_or_else(|e| panic!("fixture path: {e}"))
                .to_string_lossy()
                .into_owned(),
        );
        if entry
            .file_type()
            .unwrap_or_else(|e| panic!("fixture type: {e}"))
            .is_dir()
        {
            paths(root, &file, output);
        }
    }
}
fn unchanged(root: &Path, expected: &Value) {
    let rows = expected
        .as_array()
        .unwrap_or_else(|| panic!("snapshot array missing"));
    let mut names = HashSet::new();
    paths(root, root, &mut names);
    let expected_names: HashSet<String> = rows
        .iter()
        .map(|row| row[0].as_str().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(
        names, expected_names,
        "CLI must leave the same set of fixture files"
    );
    for row in rows {
        let file = root.join(row[0].as_str().unwrap_or_default());
        let metadata =
            fs::symlink_metadata(&file).unwrap_or_else(|e| panic!("fixture metadata: {e}"));
        match row[1].as_str() {
            Some("directory") => assert!(metadata.is_dir()),
            Some("symlink") => {
                assert!(metadata.is_symlink());
                assert_eq!(
                    fs::read_link(&file)
                        .unwrap_or_else(|e| panic!("fixture link: {e}"))
                        .to_string_lossy(),
                    row[2].as_str().unwrap_or_default()
                );
            }
            Some("file") => {
                assert!(metadata.is_file());
                let contents = fs::read(&file).unwrap_or_else(|e| panic!("fixture file: {e}"));
                assert_eq!(
                    format!("{:x}", Sha256::digest(contents)),
                    row[2].as_str().unwrap_or_default()
                );
            }
            _ => panic!("unknown snapshot type"),
        }
    }
}

#[test]
fn actual_native_cli_matches_original_stdout_stderr_exit_and_files() {
    let recording: Value = serde_json::from_str(include_str!("../fixtures/cli-cases.json"))
        .unwrap_or_else(|e| panic!("untouched CLI recording: {e}"));
    let cases = recording["cases"]
        .as_array()
        .unwrap_or_else(|| panic!("no CLI cases"));
    assert!(
        cases.len() >= 42,
        "require full CLI process characterization"
    );
    let cwd = Path::new(cases[0]["cwd"].as_str().unwrap_or_default());
    // Git cannot retain empty directories or nested .git metadata, so the
    // native test restores the exact recorded fixture bytes from a JSON asset.
    let seed: Value =
        serde_json::from_str(include_str!("../fixtures/seed.json")).expect("recorded fixture seed");
    fs::create_dir_all(cwd).expect("owned fixture directory");
    for row in seed.as_array().expect("seed rows") {
        let file = cwd.join(row[0].as_str().expect("fixture name"));
        fs::create_dir_all(file.parent().expect("fixture parent"))
            .expect("fixture parent directory");
        match row[1].as_str() {
            Some("directory") => fs::create_dir_all(file).expect("recorded directory"),
            Some("file") => fs::write(
                file,
                STANDARD
                    .decode(row[2].as_str().expect("fixture base64"))
                    .expect("decoded fixture bytes"),
            )
            .expect("recorded file"),
            Some("symlink") => {
                if fs::symlink_metadata(&file).is_err() {
                    std::os::unix::fs::symlink(row[2].as_str().expect("link target"), file)
                        .expect("recorded symlink");
                }
            }
            _ => panic!("unknown fixture type"),
        }
    }
    unchanged(cwd, &recording["filesBefore"]);
    let mut failures = Vec::new();
    for case in cases {
        let args = case["args"]
            .as_array()
            .unwrap_or_else(|| panic!("argv missing"));
        let input = STANDARD
            .decode(case["stdinBase64"].as_str().unwrap_or_default())
            .unwrap_or_else(|e| panic!("stdin bytes: {e}"));
        let mut child = Command::new(env!("CARGO_BIN_EXE_krds-lint"))
            .args(args.iter().map(|a| a.as_str().unwrap_or_default()))
            .current_dir(case["cwd"].as_str().unwrap_or_default())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("native CLI start: {e}"));
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(&input)
                .unwrap_or_else(|e| panic!("native stdin: {e}"));
        }
        let output = child
            .wait_with_output()
            .unwrap_or_else(|e| panic!("native CLI exit: {e}"));
        if output.status.code() != case["exitCode"].as_i64().map(|n| n as i32)
            || output.stdout != case["stdout"].as_str().unwrap_or_default().as_bytes()
            || output.stderr != case["stderr"].as_str().unwrap_or_default().as_bytes()
        {
            failures.push(format!(
                "{}: exit {:?}; stdout {}; stderr {}",
                case["name"],
                output.status.code(),
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ));
        }
    }
    unchanged(cwd, &recording["filesAfter"]);
    assert!(
        failures.is_empty(),
        "{} / {} CLI differences:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}
