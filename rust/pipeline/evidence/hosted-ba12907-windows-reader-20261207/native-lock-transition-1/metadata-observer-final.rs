use krds_pipeline::{files, lift_fixture_custody, runner::Runner};
use serde_json::json;
use std::path::PathBuf;

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    assert_eq!(args.len(), 2, "source root and new owned output are required");
    let source = PathBuf::from(&args[0]);
    let mut runner = Runner::new(&PathBuf::from(&args[1]), None).unwrap();
    let execution = lift_fixture_custody::run(&source, &mut runner);
    let summary = json!({
        "schema": "krds/read-only-fixture-metadata-observer@1",
        "source": source,
        "passed": execution.is_ok(),
        "error": execution.as_ref().err(),
        "fixture_custody": execution.as_ref().ok().map(|proof| proof.report()),
        "commands": runner.events,
        "actual_cargo_metadata_processes": runner.events.len(),
        "actual_app_lift_executed": false,
        "original_program_or_bridge_gate_executed": false,
        "actual_windows_qualification": false,
        "after_lift_receipt_requires_fresh_hosted_successful_producer": true
    });
    files::json(&runner.out.join("observer-summary.json"), &summary).unwrap();
    println!("{}", serde_json::to_string_pretty(&summary).unwrap());
    if execution.is_err() {
        std::process::exit(1);
    }
}
