use serde_json::{Value, json};
use std::{collections::HashMap, path::Path, process::Command};

#[test]
fn unchanged_original_workflow_operations_replay_exactly() {
    let mut count = 0;
    for (index, line) in include_str!("../../ci-ops-reference/original-cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).expect("original process recording");
        let actual = krds_ci_core::ops::scenario(case["input"].clone());
        if case["ok"] == true {
            let actual = domain::port::json_stringify(&actual.expect("recorded success"), false)
                .expect("native ordered output");
            let expected = domain::port::json_stringify(&case["value"], false)
                .expect("original ordered output");
            assert_eq!(actual, expected, "original operation {index}");
        } else {
            assert_eq!(
                actual.err(),
                Some(format!(
                    "{}: {}",
                    case["name"].as_str().expect("error class"),
                    case["message"].as_str().expect("error message")
                )),
                "original operation {index}"
            );
        }
        count += 1;
    }
    assert_eq!(count, 51);
}

fn git(root: &Path, args: &[&str], env: &HashMap<String, String>) -> String {
    let result = Command::new("git")
        .args(args)
        .envs(env)
        .current_dir(root)
        .output()
        .expect("local Git infrastructure");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).expect("Git fixture UTF-8")
}

#[test]
fn native_sync_commits_only_the_original_paths_and_pushes_only_to_a_local_sink() {
    let temp = tempfile::tempdir().expect("owned Git fixture");
    let root = temp.path().join("repo");
    let remote = temp.path().join("remote.git");
    let empty_config = temp.path().join("empty-git-config");
    std::fs::write(&empty_config, "").expect("isolated global configuration");
    std::fs::create_dir(&root).expect("fixture repository");
    let env = HashMap::from([
        ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
        (
            "GIT_CONFIG_GLOBAL".into(),
            empty_config.to_string_lossy().into(),
        ),
        ("GIT_AUTHOR_DATE".into(), "2026-12-05T00:00:00Z".into()),
        ("GIT_COMMITTER_DATE".into(), "2026-12-05T00:00:00Z".into()),
    ]);
    git(
        temp.path(),
        &["init", "--bare", remote.to_str().expect("temporary path")],
        &env,
    );
    git(&root, &["init", "-b", "main"], &env);
    git(&root, &["config", "user.name", "fixture"], &env);
    git(
        &root,
        &["config", "user.email", "fixture@example.test"],
        &env,
    );
    let paths = [
        "principles/no-translation/index.html",
        "principles/core-info/index.html",
        "principles/safety-net/index.html",
    ];
    for name in paths {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().expect("HTML parent")).expect("fixture directory");
        std::fs::write(path, "original 한국어 😀\n").expect("fixture content");
    }
    std::fs::write(root.join("unrelated.md"), "initial\n").expect("other tracked content");
    git(&root, &["add", "."], &env);
    git(&root, &["commit", "-m", "baseline"], &env);
    git(
        &root,
        &[
            "remote",
            "add",
            "origin",
            remote.to_str().expect("local remote"),
        ],
        &env,
    );
    git(&root, &["push", "-u", "origin", "main"], &env);
    let unchanged = krds_ci_core::ops::run_tool_with_env("ci-sync-commit", &root, &env)
        .expect("native unchanged workflow");
    assert_eq!(unchanged, (String::new(), String::new(), 0));
    assert_eq!(
        git(&root, &["config", "user.name"], &env),
        "github-actions[bot]\n"
    );
    assert_eq!(git(&root, &["rev-list", "--count", "HEAD"], &env), "1\n");
    for name in paths {
        std::fs::write(root.join(name), "updated 한국어 😀\n").expect("fixture update");
    }
    std::fs::write(root.join("unrelated.md"), "remain unstaged\n").expect("other update");
    let changed = krds_ci_core::ops::run_tool_with_env("ci-sync-commit", &root, &env)
        .expect("native local sink workflow");
    assert_eq!(changed.2, 0, "{}", changed.1);
    assert_eq!(
        git(&root, &["log", "-1", "--format=%s"], &env),
        "chore: sync prompt snippets from prompt-library.html [skip ci]\n"
    );
    assert_eq!(git(&root, &["diff", "--name-only"], &env), "unrelated.md\n");
    assert_eq!(
        git(&root, &["rev-parse", "HEAD"], &env),
        git(
            temp.path(),
            &[
                "--git-dir",
                remote.to_str().expect("local remote"),
                "rev-parse",
                "refs/heads/main"
            ],
            &env
        )
    );
    let no_selected_change = krds_ci_core::ops::run_tool_with_env("ci-sync-commit", &root, &env)
        .expect("original failure branch");
    assert_eq!(no_selected_change.2, 1);
    assert_eq!(git(&root, &["rev-list", "--count", "HEAD"], &env), "2\n");
}

#[test]
fn native_deployment_summary_appends_the_original_bytes() {
    let temp = tempfile::tempdir().expect("owned summary fixture");
    std::fs::write(temp.path().join("summary"), "prefix\n").expect("existing summary");
    let env = HashMap::from([
        ("GITHUB_STEP_SUMMARY".into(), "summary".into()),
        ("KRDS_REF_NAME".into(), "한글😀".into()),
        ("KRDS_SHA".into(), "abcdef".into()),
        (
            "KRDS_DEPLOY_URL".into(),
            "https://krds.example.test/a?b=1&c=2".into(),
        ),
    ]);
    let expected = krds_ci_core::ops::scenario(json!({"tool":"deploy-summary","env":env}))
        .expect("recorded summary rules");
    let actual = krds_ci_core::ops::run_tool_with_env("ci-deploy-summary", temp.path(), &env)
        .expect("native summary write");
    assert_eq!(actual, (String::new(), String::new(), 0));
    assert_eq!(
        std::fs::read_to_string(temp.path().join("summary")).expect("written summary"),
        format!(
            "prefix\n{}",
            expected["writes"]["summary"]
                .as_str()
                .expect("original summary")
        )
    );
}
