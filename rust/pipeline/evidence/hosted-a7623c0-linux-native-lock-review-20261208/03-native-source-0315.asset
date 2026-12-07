//! Authored operation diagnostics and source-frame presentation from full Python runs.
use std::path::Path;

#[test]
fn full_original_python_driver_errors_preserve_exact_channels_and_source_frames() {
    let records = include_str!("../reference/chrome-driver-errors.jsonl");
    assert_eq!(records.lines().count(), 3);
    for line in records.lines() {
        let record: serde_json::Value = serde_json::from_str(line).unwrap();
        let stderr = native_support::port::chrome::format_browser_error(
            record["message"].as_str().unwrap(),
            Path::new(record["extension"].as_str().unwrap()),
        )
        .unwrap();
        assert_eq!(
            stderr,
            record["stderr"].as_str().unwrap(),
            "{}",
            record["case"]
        );
        assert_eq!(record["status"], 1);
        assert_eq!(record["stdout"], "");
    }
    assert!(
        native_support::port::chrome::format_browser_error(
            "CDP connection closed",
            Path::new("/virtual/extension")
        )
        .is_none()
    );
    assert!(native_support::port::chrome::format_browser_error(
        "Locator.click: Timeout 30000ms exceeded.\nCall log:\n  - waiting for locator(\"mark.krds-inline-lint-mark\").first\n\n",
        Path::new("/virtual/extension")
    ).is_none());
}
