use krds_desktop_diagnostic::{OsBytes, process};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

const CONTROLLER: &str = env!("CARGO_BIN_EXE_krds-desktop-diagnostic");
const FIXTURE: &str = env!("CARGO_BIN_EXE_krds-desktop-diagnostic-fixture");
static SERIAL: AtomicU64 = AtomicU64::new(0);

struct NativeDirectory {
    path: PathBuf,
}

impl NativeDirectory {
    fn new() -> Self {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/native-tests");
        fs::create_dir_all(&parent).unwrap();
        let path = parent.join(format!(
            "krds-native-diagnostic-test-{}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self { path }
    }

    fn executable(&self, name: &OsStr) -> PathBuf {
        let path = self.path.join(name);
        fs::copy(FIXTURE, &path).unwrap();
        path
    }
}

impl Drop for NativeDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn controller(directory: &NativeDirectory, binary: &Path) -> Output {
    Command::new(CONTROLLER)
        .arg("--binary")
        .arg(binary)
        .arg("--out")
        .arg(directory.path.join("evidence"))
        .arg("--cwd")
        .arg(&directory.path)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", directory.path.join("parent-home"))
        .env("TMPDIR", directory.path.join("parent-tmp"))
        .env("USER", "fixture-user")
        .env("LOGNAME", "fixture-logname")
        .env("__CF_USER_TEXT_ENCODING", "fixture-cf")
        .env(
            "KRDS_DIAGNOSTIC_TEST_SENTINEL",
            "synthetic-unrelated-test-value",
        )
        .output()
        .unwrap()
}

fn report(directory: &NativeDirectory) -> Value {
    serde_json::from_slice(&fs::read(directory.path.join("evidence/report.json")).unwrap()).unwrap()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn native_controller_isolates_fields_and_captures_exact_non_utf8_bytes() {
    let directory = NativeDirectory::new();
    let name = OsStr::new("capture-서울😀");
    let binary = directory.executable(name);
    let output = controller(&directory, &binary);
    assert!(output.status.success(), "{:?}", output.stderr);
    let report = report(&directory);
    assert_eq!(report["initial_passed"], true);
    assert_eq!(report["all_conditions_passed"], true);
    assert_eq!(report["conditions"].as_array().unwrap().len(), 8);
    let expected_stdout = [
        &[0, 255, 240, 159, 152, 128, b'\n'][..],
        b"{\"passed\":true}\nNative desktop smoke: passed\n",
    ]
    .concat();
    let expected_stderr = [255, 0, b'\n'];
    for (index, condition) in report["conditions"].as_array().unwrap().iter().enumerate() {
        let stem = format!("{:02}-{}", index + 1, condition["name"].as_str().unwrap());
        assert_eq!(
            fs::read(
                directory
                    .path
                    .join("evidence")
                    .join(&stem)
                    .join("stdout.bin")
            )
            .unwrap(),
            expected_stdout
        );
        assert_eq!(
            fs::read(
                directory
                    .path
                    .join("evidence")
                    .join(&stem)
                    .join("stderr.bin")
            )
            .unwrap(),
            expected_stderr
        );
        assert_eq!(
            condition["capture"]["stdout"]["sha256"],
            hex(&Sha256::digest(&expected_stdout))
        );
        assert_eq!(
            condition["capture"]["stderr"]["sha256"],
            hex(&Sha256::digest(expected_stderr))
        );
        assert_eq!(
            condition["binary_before"]["sha256"],
            report["binary"]["sha256"]
        );
        assert_eq!(
            condition["binary_after"]["sha256"],
            report["binary"]["sha256"]
        );
        assert_eq!(condition["binary_unchanged"], true);
        assert_eq!(condition["smoke_assertions_passed"], true);
        assert_eq!(
            condition["argv"][0]["hex"],
            OsBytes::new(binary.as_os_str()).hex
        );
        assert_eq!(
            condition["argv"][1]["hex"],
            OsBytes::new(OsStr::new("--smoke")).hex
        );
        assert_eq!(condition["capture"]["exit_code"], 0);
        assert_eq!(condition["capture"]["timed_out"], false);
    }
    let encoded = serde_json::to_vec(&report).unwrap();
    for private_value in [
        b"synthetic-unrelated-test-value".as_slice(),
        b"fixture-user",
        b"fixture-logname",
        b"fixture-cf",
    ] {
        assert!(
            !encoded
                .windows(private_value.len())
                .any(|window| window == private_value)
        );
    }
    assert_eq!(
        report["requested_binary"]["hex"],
        OsBytes::new(binary.as_os_str()).hex
    );
    assert_eq!(report["requested_binary"]["utf8"], binary.to_str().unwrap());
    let retry = controller(&directory, &binary);
    assert_eq!(
        retry.status.code(),
        Some(2),
        "an existing evidence directory must never be overwritten"
    );
    assert_eq!(
        fs::read(directory.path.join("evidence/01-cleared/stdout.bin")).unwrap(),
        expected_stdout
    );
}

#[test]
fn failing_initial_launch_remains_failed_when_preserved_home_passes() {
    let directory = NativeDirectory::new();
    let binary = directory.executable(OsStr::new("home-gated"));
    let output = controller(&directory, &binary);
    assert_eq!(output.status.code(), Some(1));
    let report = report(&directory);
    assert_eq!(report["completed"], true);
    assert_eq!(report["initial_passed"], false);
    assert_eq!(report["all_conditions_passed"], false);
    assert_eq!(report["conditions"][0]["passed"], false);
    assert_eq!(report["conditions"][0]["capture"]["exit_code"], 1);
    assert_eq!(report["conditions"][1]["passed"], true);
    assert_eq!(
        report["conditions"][1]["preserved_parent_fields"],
        serde_json::json!(["HOME"])
    );
    assert_eq!(
        fs::read(directory.path.join("evidence/01-cleared/stderr.bin")).unwrap(),
        b"fixture initial environment failed\n"
    );
}

#[test]
fn a_zero_exit_without_the_existing_smoke_assertions_cannot_pass() {
    let directory = NativeDirectory::new();
    let binary = directory.executable(OsStr::new("zero-without-assertions"));
    assert_eq!(controller(&directory, &binary).status.code(), Some(1));
    let report = report(&directory);
    assert_eq!(report["conditions"][0]["capture"]["exit_code"], 0);
    assert_eq!(
        report["conditions"][0]["smoke_assertions_passed"],
        Value::Null
    );
    assert_eq!(report["initial_passed"], false);
}

#[test]
fn native_hang_is_bounded_and_retains_the_pretermination_bytes() {
    let directory = NativeDirectory::new();
    warm_fixture(&directory);
    let capture_dir = directory.path.join("capture");
    fs::create_dir(&capture_dir).unwrap();
    let mut command = Command::new(FIXTURE);
    command.args(["--fixture-mode", "hang"]).env_clear();
    let started = Instant::now();
    let result = process::capture(&mut command, &capture_dir, Duration::from_millis(300)).unwrap();
    assert!(started.elapsed() < Duration::from_secs(3));
    assert!(result.timed_out);
    assert!(!result.passed());
    assert!(result.launch_error.is_none());
    assert!(result.cleanup_error.is_none());
    #[cfg(unix)]
    assert_eq!(result.signal, Some(libc::SIGKILL));
    assert_eq!(
        fs::read(capture_dir.join("stdout.bin")).unwrap(),
        b"fixture started\n"
    );
}

#[test]
fn native_exit_and_spawn_error_are_recorded_without_losing_streams() {
    let directory = NativeDirectory::new();
    let binary = directory.executable(OsStr::new("exit-seven"));
    let failure_dir = directory.path.join("failure");
    fs::create_dir(&failure_dir).unwrap();
    let mut command = Command::new(binary);
    command.arg("--smoke").env_clear();
    let failure = process::capture(&mut command, &failure_dir, Duration::from_secs(2)).unwrap();
    assert_eq!(failure.exit_code, Some(7));
    assert!(!failure.timed_out);
    assert_eq!(
        fs::read(failure_dir.join("stderr.bin")).unwrap(),
        b"fixture explicit failure\n"
    );
    let absent_dir = directory.path.join("absent");
    fs::create_dir(&absent_dir).unwrap();
    let mut command = Command::new(directory.path.join("absent-executable"));
    command.env_clear();
    let absent = process::capture(&mut command, &absent_dir, Duration::from_secs(2)).unwrap();
    assert!(absent.launch_error.is_some());
    assert_eq!(absent.exit_code, None);
    assert_eq!(absent.stdout.bytes, 0);
    assert_eq!(absent.stderr.bytes, 0);
    assert!(!absent.passed());
}

#[cfg(unix)]
#[test]
fn timeout_and_normal_exit_both_terminate_owned_descendants() {
    for name in ["tree-hang", "tree-exit"] {
        let directory = NativeDirectory::new();
        warm_fixture(&directory);
        let capture_dir = directory.path.join("capture");
        fs::create_dir(&capture_dir).unwrap();
        let mut command = Command::new(FIXTURE);
        command
            .args(["--fixture-mode", name])
            .arg(directory.path.join("descendant-survived"))
            .env_clear();
        let result =
            process::capture(&mut command, &capture_dir, Duration::from_millis(300)).unwrap();
        assert_eq!(result.timed_out, name == "tree-hang");
        assert!(result.cleanup_error.is_none());
        assert!(
            fs::read(capture_dir.join("stdout.bin"))
                .unwrap()
                .starts_with(b"descendant:")
        );
        std::thread::sleep(Duration::from_millis(750));
        assert!(
            !directory.path.join("descendant-survived").exists(),
            "owned descendant survived {name}"
        );
    }
}

fn warm_fixture(directory: &NativeDirectory) {
    let warmup_dir = directory.path.join("warmup");
    fs::create_dir(&warmup_dir).unwrap();
    let mut command = Command::new(FIXTURE);
    command.arg("--warmup").env_clear();
    let warmup = process::capture(&mut command, &warmup_dir, Duration::from_secs(3)).unwrap();
    assert!(warmup.passed(), "native fixture failed its bounded warm-up");
}

#[cfg(unix)]
#[test]
fn raw_path_uses_the_actual_filesystem_response_without_replacement_characters() {
    use std::os::unix::ffi::OsStrExt;
    let directory = NativeDirectory::new();
    let binary = directory.path.join(OsStr::from_bytes(b"capture-\xff"));
    let raw = OsBytes::new(binary.as_os_str());
    assert!(raw.utf8.is_none());
    assert!(raw.hex.ends_with("636170747572652dff"));
    match fs::copy(FIXTURE, &binary) {
        Ok(_) => {
            assert!(controller(&directory, &binary).status.success());
            assert_eq!(report(&directory)["requested_binary"]["hex"], raw.hex);
        }
        Err(_) => {
            let expected = fs::metadata(&binary).unwrap_err();
            let output = controller(&directory, &binary);
            assert_eq!(output.status.code(), Some(2));
            assert!(
                output
                    .stderr
                    .windows(expected.to_string().len())
                    .any(|window| window == expected.to_string().as_bytes())
            );
            assert!(!directory.path.join("evidence").exists());
        }
    }
    assert!(fs::read_dir(&directory.path).unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .as_encoded_bytes()
            .windows(3)
            .any(|bytes| bytes == [239, 191, 189])
    }));
}

#[cfg(unix)]
#[test]
fn non_utf8_os_identity_is_copied_unchanged_without_being_reported() {
    use std::os::unix::ffi::OsStrExt;
    let directory = NativeDirectory::new();
    let binary = directory.executable(OsStr::new("raw-user"));
    let output = Command::new(CONTROLLER)
        .arg("--binary")
        .arg(&binary)
        .arg("--out")
        .arg(directory.path.join("evidence"))
        .env_clear()
        .env("USER", OsStr::from_bytes(b"\xfffixture-native-user"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let report = report(&directory);
    assert_eq!(
        report["conditions"][0]["preserved_parent_fields"],
        serde_json::json!([])
    );
    assert_eq!(
        report["conditions"][3]["preserved_parent_fields"],
        serde_json::json!(["USER"])
    );
    assert_eq!(report["initial_passed"], true);
    let encoded_identity = b"ff666978747572652d6e61746976652d75736572";
    assert!(
        !serde_json::to_vec(&report)
            .unwrap()
            .windows(encoded_identity.len())
            .any(|window| window == encoded_identity)
    );
}
