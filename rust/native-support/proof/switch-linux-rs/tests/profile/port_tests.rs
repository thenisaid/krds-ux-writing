#[cfg(target_os = "linux")]
#[test]
fn every_original_process_record_including_launcher_error_matches() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap();
    let profile = krds_host_profiles::select(root, std::env::consts::OS).unwrap();
    assert_eq!(profile.proof, krds_host_profiles::LINUX_PROOF);
    let records = include_str!("../../cases.jsonl");
    assert!(!records.is_empty());
    for (index, line) in records.lines().enumerate() {
        let record: serde_json::Value = serde_json::from_str(line).unwrap();
        let actual = super::switch_ai(record["args"][0].clone());
        if let Some(error) = record["error"].as_str() {
            assert_eq!(actual.unwrap_err(), error, "case {index}");
        } else {
            assert_eq!(
                actual.unwrap().to_string(),
                record["ok"].to_string(),
                "case {index}"
            );
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn kernel_per_string_limit_retains_the_general_exec_error() {
    let ordinary = serde_json::json!({"id":"budget-control","steps":[["cloud"]]});
    assert!(!super::exceeds_argv_budget(&ordinary).unwrap());
    // SAFETY: sysconf takes no pointers; conversion checks its sentinel.
    let pages = usize::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).unwrap();
    let oversized = serde_json::json!({"id":"budget-control","steps":[["x".repeat(pages * 32)]]});
    assert_eq!(
        super::switch_ai(oversized).unwrap_err(),
        "spawnSync bash E2BIG"
    );
}

#[cfg(not(target_os = "linux"))]
#[test]
fn another_host_refuses_before_accessing_a_fixture() {
    assert_eq!(
        super::switch_ai(serde_json::Value::Null).unwrap_err(),
        "Linux original process profile requires a Linux host"
    );
}
