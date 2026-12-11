//! Native process regressions from twice-repeated original Node/Bash probes.
#![cfg(unix)]
use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::Path, process::Command};

const RAW: &[&[u8]] = &[
    b"\xff",
    b"\xc0\xaf",
    b"\xe2\x82",
    b"\xed\xa0\x80",
    b"\xf0\x80\x80\x80",
];

#[test]
fn ignored_node_byte_arguments_keep_the_immutable_original_outputs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    for raw in RAW {
        let result = Command::new(env!("CARGO_BIN_EXE_krds-tools"))
            .current_dir(root)
            .args(["extract-jargon", "--dry-run"])
            .arg(OsString::from_vec(raw.to_vec()))
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(0), "raw {raw:?}");
        assert_eq!(
            result.stdout,
            include_bytes!("fixtures/raw-extractor.stdout")
        );
        assert_eq!(
            result.stderr,
            include_bytes!("fixtures/raw-extractor.stderr")
        );
    }
}

#[test]
fn shell_byte_modes_create_the_original_empty_env_before_usage_rejection() {
    for raw in RAW {
        let root = tempfile::tempdir().unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_krds-tools"))
            .arg("--root")
            .arg(root.path())
            .arg("switch-ai-mode")
            .arg(OsString::from_vec(raw.to_vec()))
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1), "raw {raw:?}");
        assert_eq!(
            result.stdout,
            format!(
                "Usage: {} [local|cloud]\n",
                root.path().join("scripts/switch-ai-mode.sh").display()
            )
            .as_bytes()
        );
        assert!(result.stderr.is_empty());
        assert_eq!(std::fs::read(root.path().join(".env")).unwrap(), b"");
    }
}

#[test]
fn unused_byte_environment_entries_preserve_the_original_ci_summary() {
    let root = tempfile::tempdir().unwrap();
    let summary = root.path().join("summary");
    let mut command = Command::new(env!("CARGO_BIN_EXE_krds-tools"));
    command
        .env_clear()
        .env("GITHUB_STEP_SUMMARY", &summary)
        .env("KRDS_AUDIT_UNUSED", OsString::from_vec(vec![0xff]))
        .env(OsString::from_vec(b"KRDS_UNUSED_\xff".to_vec()), "unused")
        .arg("--root")
        .arg(root.path())
        .arg("ci-summary");
    for key in [
        "OUT_changed_files_file_count",
        "OUT_lint_new_errors",
        "OUT_lint_existing_errors",
        "OUT_lint_total_warnings",
        "OUT_lint_fail_count",
    ] {
        // This immutable original recording has empty counter inputs.
        // Explicit zero inputs have their own original recording below.
        command.env(key, "");
    }
    let result = command.output().unwrap();
    assert_eq!(result.status.code(), Some(0));
    assert!(result.stdout.is_empty());
    assert!(result.stderr.is_empty());
    assert_eq!(
        std::fs::read(summary).unwrap(),
        include_bytes!("fixtures/raw-env-summary.md")
    );
}

#[test]
fn explicit_zero_counters_preserve_the_original_summary_with_unused_byte_environment() {
    let root = tempfile::tempdir().unwrap();
    let summary = root.path().join("summary");
    let mut command = Command::new(env!("CARGO_BIN_EXE_krds-tools"));
    command
        .env_clear()
        .env("GITHUB_STEP_SUMMARY", &summary)
        .env("KRDS_AUDIT_UNUSED", OsString::from_vec(vec![0xff]))
        .env(OsString::from_vec(b"KRDS_UNUSED_\xff".to_vec()), "unused")
        .arg("--root")
        .arg(root.path())
        .arg("ci-summary");
    for key in [
        "OUT_changed_files_file_count",
        "OUT_lint_new_errors",
        "OUT_lint_existing_errors",
        "OUT_lint_total_warnings",
        "OUT_lint_fail_count",
    ] {
        command.env(key, "0");
    }
    let result = command.output().unwrap();
    assert_eq!(result.status.code(), Some(0));
    assert!(result.stdout.is_empty());
    assert!(result.stderr.is_empty());
    assert_eq!(
        std::fs::read(summary).unwrap(),
        include_bytes!("fixtures/raw-env-summary-zero.asset")
    );
}
