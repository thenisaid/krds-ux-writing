use native_support::port;
use serde_json::Value;
use std::path::Path;

fn replay(file: &str, run: impl Fn(&Value) -> Value) {
    let cases = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap();
    for (index, line) in cases.lines().enumerate() {
        let case: Value = serde_json::from_str(line).unwrap();
        // Launcher failures are checked by the real-process test and proof crate.
        if case.get("error").is_some() {
            continue;
        }
        let actual = run(&case["args"][0]);
        // Serialized comparison checks object key order, XML/JSON bytes and errors.
        assert_eq!(
            serde_json::to_string(&actual).unwrap(),
            serde_json::to_string(&case["ok"]).unwrap(),
            "{file} case {index} {}",
            case["args"][0]["id"]
        );
    }
}

#[test]
fn owl_reference_xml_json_stdout_and_errors() {
    replay("proof/owl-rs/cases.jsonl", port::export_owl);
}

#[test]
fn shell_reference_bytes_backups_duplicates_symlinks_and_exit() {
    let source_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let profile = krds_host_profiles::select(source_root, std::env::consts::OS).unwrap();
    assert_eq!(profile.case_count, 27);
    assert_eq!(profile.error_cases, 1);
    let cases = source_root.join(profile.case_path);
    replay(cases.to_str().unwrap(), |input| {
        port::switch_ai(input).unwrap()
    });
}

#[test]
fn chrome_reference_all_five_assertions_and_error_order() {
    replay("proof/chrome-rs/cases.jsonl", port::validate_chrome);
}
