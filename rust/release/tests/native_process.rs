use krds_release::{cli, process};
use std::{path::Path, time::Duration};

#[test]
fn packaged_verification_runner_itself_needs_no_interpreter_environment() {
    let cwd = tempfile::tempdir().unwrap();
    let output = process::native(
        Path::new(env!("CARGO_BIN_EXE_krds-release")),
        &["--version".into()],
        cwd.path(),
        &process::sanitized(cwd.path()),
        &[],
        Duration::from_secs(5),
    )
    .unwrap();
    assert_eq!(output.exit_code, Some(0));
    assert_eq!(output.stdout.decode().unwrap(), b"krds-release 0.1.0\n");
    assert_eq!(output.stderr.bytes, 0);
    assert!(!output.timed_out);
    assert!(cli::run(&["audit".into(), "--unknown".into()]).is_err());
}

#[test]
fn timeout_kills_and_reaps_only_the_owned_native_probe() {
    let cwd = tempfile::tempdir().unwrap();
    let output = process::native(
        &std::env::current_exe().unwrap(),
        &[
            "--exact".into(),
            "slow_native_probe".into(),
            "--ignored".into(),
            "--nocapture".into(),
        ],
        cwd.path(),
        &process::sanitized(cwd.path()),
        &[],
        Duration::from_millis(200),
    )
    .unwrap();
    assert!(output.timed_out);
    assert_ne!(output.exit_code, Some(0));
    assert!(
        output
            .stdout
            .utf8
            .unwrap()
            .contains("owned native timeout probe")
    );
}

#[test]
#[ignore = "only spawned by the bounded native-process test"]
fn slow_native_probe() {
    println!("owned native timeout probe");
    std::thread::sleep(Duration::from_secs(10));
}
