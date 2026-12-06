//! Record the Linux source-runtime byte boundary before final native replay.
use crate::{
    Result, files,
    runner::{Runner, require_complete},
    stage,
};
use serde_json::{Value, json};
use std::path::Path;

pub fn run(source: &Path, release_root: &Path, runner: &mut Runner) -> Result<Value> {
    if std::env::consts::OS != "linux" {
        return Err("original Linux byte-path qualification must run on Linux".into());
    }
    let workspace = stage::run(source, runner)?;
    let before = stage::guarded(&workspace)?;
    let release = std::fs::canonicalize(release_root.join("public")).map_err(|e| e.to_string())?;
    let digest = files::anchor(&release_root.join("anchors/public.sha256"))?;
    let audit = serde_json::to_value(krds_release::audit::run(&release, Some(&digest))?)
        .map_err(|e| e.to_string())?;
    require_complete(&audit, "byte qualification release audit")?;
    let cases = runner.out.join("linux-ci-byte-cases.json");
    let report_path = runner.out.join("linux-ci-byte-verify.json");
    let script = workspace.join("rust/characterization/ci-byte-boundaries.py");
    runner.run(
        "twice-repeated unchanged Linux Bash byte-boundary source process",
        "python3",
        &[
            files::p(&script)?,
            "record".into(),
            "--cases".into(),
            files::p(&cases)?,
        ],
        &workspace,
    )?;
    let original = files::read(&cases)?;
    let data: Value = serde_json::from_slice(&original).map_err(|e| e.to_string())?;
    if data["platform"] != "linux" || data["rows"].as_array().is_none_or(|a| a.len() != 38) {
        return Err("Linux original byte corpus is missing 38 real cases".into());
    }
    let binary = release.join("krds-tools");
    runner.run(
        "actual final native krds-tools Linux byte stdout stderr status filesystem comparison",
        "python3",
        &[
            files::p(&script)?,
            "verify".into(),
            "--cases".into(),
            files::p(&cases)?,
            "--binary".into(),
            files::p(&binary)?,
            "--report".into(),
            files::p(&report_path)?,
        ],
        &workspace,
    )?;
    let result: Value =
        serde_json::from_slice(&files::read(&report_path)?).map_err(|e| e.to_string())?;
    if result["total"] != 38
        || result["passed"] != 38
        || result["differences"]
            .as_array()
            .is_none_or(|a| !a.is_empty())
        || files::read(&cases)? != original
        || before != stage::guarded(&workspace)?
    {
        return Err("Linux byte process comparison differs or changed its originals".into());
    }
    let mut operation_reports = Vec::new();
    let operation_script = workspace.join("rust/characterization/ci-ops-byte-boundaries.py");
    for (label, count, command_errors) in [("operations", 36, false), ("command-errors", 2, true)] {
        let cases = runner.out.join(format!("linux-{label}-cases.json"));
        let verify = runner.out.join(format!("linux-{label}-verify.json"));
        let mut record_args = vec![
            files::p(&operation_script)?,
            "record".into(),
            "--cases".into(),
            files::p(&cases)?,
        ];
        if command_errors {
            record_args.push("--command-errors".into());
        }
        runner.run(
            &format!("twice-repeated original Linux {label} processes"),
            "python3",
            &record_args,
            &workspace,
        )?;
        let bytes = files::read(&cases)?;
        let original: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        if original["platform"] != "linux"
            || original["rows"].as_array().is_none_or(|a| a.len() != count)
        {
            return Err(format!("wrong Linux {label} original count"));
        }
        let mut verify_args = vec![
            files::p(&operation_script)?,
            "verify".into(),
            "--cases".into(),
            files::p(&cases)?,
            "--binary".into(),
            files::p(&binary)?,
            "--report".into(),
            files::p(&verify)?,
        ];
        if command_errors {
            verify_args.push("--command-errors".into());
        }
        runner.run(
            &format!("actual final native Linux {label} byte/status/files comparison"),
            "python3",
            &verify_args,
            &workspace,
        )?;
        let result: Value =
            serde_json::from_slice(&files::read(&verify)?).map_err(|e| e.to_string())?;
        if result["total"] != count
            || result["passed"] != count
            || result["differences"]
                .as_array()
                .is_none_or(|a| !a.is_empty())
            || files::read(&cases)? != bytes
        {
            return Err(format!("Linux {label} comparison differs"));
        }
        operation_reports.push(
            json!({"name":label,"cases":count,"record_sha256":files::hash(&bytes),"report":verify}),
        );
    }
    if before != stage::guarded(&workspace)? {
        return Err("Linux byte qualification changed source/locks/cases".into());
    }
    let report = json!({"schema":"krds/pipeline-linux-byte-paths@1","passed":true,
        "cases":76,"summary_cases":38,"original_replays":152,"operation_reports":operation_reports,"source_driver_sha256":files::hash(&files::read(&script)?),
        "cases_sha256":files::hash(&original),"native_binary_sha256":files::hash(&files::read(&binary)?),
        "report":report_path,"manifest_sha256":digest,"originals_records_sources_unchanged":true});
    files::json(&runner.out.join("linux-bytes.json"), &report)?;
    Ok(report)
}
