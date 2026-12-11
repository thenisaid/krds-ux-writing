use serde_json::{Value, json};
#[test]
fn original_authored_workflow_records_replay_without_an_interpreter() {
    let mut count = 0;
    for line in include_str!("../../ci-shell-reference/original-cases.jsonl").lines() {
        let record: Value = serde_json::from_str(line).expect("record");
        let actual = krds_ci_core::workflow::scenario(record["input"].clone());
        if record["ok"] == true {
            let actual = actual.expect("original succeeded");
            assert_eq!(
                domain::port::json_stringify(&actual, false).expect("native JSON"),
                domain::port::json_stringify(&record["value"], false).expect("original JSON"),
                "input: {}",
                record["input"]
            );
        } else {
            assert_eq!(
                actual.err(),
                Some(format!(
                    "{}: {}",
                    record["name"].as_str().expect("error type"),
                    record["message"].as_str().expect("error message")
                ))
            );
        }
        count += 1;
    }
    assert_eq!(count, 58);
    assert_eq!(
        krds_ci_core::workflow::scenario(json!({"tool":"unknown"})).err(),
        Some("TypeError: unknown workflow tool".into())
    );
}

#[cfg(unix)]
#[test]
fn real_git_find_and_filesystem_effects_match_the_original_workflow_step() {
    use std::{collections::HashMap, path::Path, process::Command};
    fn write(root: &Path, name: &str, text: &str) {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("fixture directory");
        std::fs::write(path, text).expect("fixture bytes");
    }
    fn git(root: &Path, args: &[&str]) {
        let output = Command::new("git")
            .args(args)
            .current_dir(root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .expect("Git fixture command");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    fn setup(root: &Path, pr: bool) {
        if pr {
            git(root, &["init", "--quiet"]);
            for (name, value) in [
                ("user.name", "KRDS Fixture"),
                ("user.email", "fixture@example.invalid"),
                ("commit.gpgsign", "false"),
                ("core.hooksPath", "/dev/null"),
                ("core.quotepath", "true"),
            ] {
                git(root, &["config", name, value]);
            }
            write(root, "base.md", "안녕하세요.");
            git(root, &["add", "."]);
            git(root, &["commit", "--quiet", "-m", "base"]);
            git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        }
        for (name, text) in [
            ("a.md", "안내"),
            ("sub/b.txt", "한국어 😀"),
            ("한국어 😀.html", "<p>내용</p>"),
            ("TRD.md", "설계"),
            ("node_modules/n.md", "제외"),
            ("hidden/.git-data.md", "본문"),
            ("directory.html/inside.md", "본문"),
        ] {
            write(root, name, text);
        }
        if pr {
            git(root, &["add", "."]);
            git(root, &["commit", "--quiet", "-m", "head"]);
        }
    }
    for (event, base, target) in [
        ("pull_request", "main", ""),
        ("pull_request", "missing", ""),
        ("workflow_dispatch", "", ""),
        ("workflow_dispatch", "", "./TRD.md"),
        ("workflow_dispatch", "", "missing.html"),
        ("workflow_dispatch", "", "-n"),
    ] {
        let original = tempfile::tempdir().expect("original fixture");
        let native = tempfile::tempdir().expect("native fixture");
        setup(original.path(), event == "pull_request");
        setup(native.path(), event == "pull_request");
        write(
            original.path(),
            "workflow.sh",
            include_str!("../../ci-shell-reference/collect-step.sh"),
        );
        let values = |root: &Path| {
            HashMap::from([
                ("GITHUB_EVENT_NAME".into(), event.into()),
                ("GITHUB_BASE_REF".into(), base.into()),
                ("TARGET_FILE".into(), target.into()),
                (
                    "LINT_FILE_LIST".into(),
                    root.join("changed").to_string_lossy().into_owned(),
                ),
                (
                    "LINT_FILE_FILTERED".into(),
                    root.join("filtered").to_string_lossy().into_owned(),
                ),
                (
                    "GITHUB_OUTPUT".into(),
                    root.join("outputs").to_string_lossy().into_owned(),
                ),
                ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()),
                ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
                ("LC_ALL".into(), "C".into()),
            ])
        };
        let expected = Command::new("/bin/bash")
            .args([
                "--noprofile",
                "--norc",
                "-e",
                "-o",
                "pipefail",
                "workflow.sh",
            ])
            .current_dir(original.path())
            .envs(values(original.path()))
            .output()
            .expect("original workflow process");
        let actual = krds_ci_core::native::run_tool_with_env(
            "ci-changed-files",
            &[],
            native.path(),
            &values(native.path()),
            None,
        )
        .expect("native workflow");
        assert_eq!(
            actual.0.as_bytes(),
            expected.stdout,
            "{event}/{target} stdout"
        );
        assert_eq!(
            actual.1.as_bytes(),
            expected.stderr,
            "{event}/{target} stderr"
        );
        assert_eq!(actual.2, expected.status.code().expect("original status"));
        for file in ["changed", "outputs", "filtered"] {
            assert_eq!(
                std::fs::read(native.path().join(file)).ok(),
                std::fs::read(original.path().join(file)).ok(),
                "{event}/{target} {file}"
            );
        }
    }
}
