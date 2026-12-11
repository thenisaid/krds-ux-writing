use crate::Result;
use krds_pipeline::{files, runner::Runner, stage, upstream_source};
use serde_json::{Value, json};
use std::{fs, path::Path};

pub fn run(source: &Path, out: &Path, build_target: Option<&Path>) -> Result<Value> {
    let source = fs::canonicalize(source).map_err(|error| error.to_string())?;
    let mut runner = Runner::new(out, None)?;
    upstream_source::materialize(&source, &runner.out)?;
    let before = stage::inputs(&source)?;
    files::json(&runner.out.join("source-before.json"), &json!(before))?;
    let workspace = runner.out.join("workspace");
    let staged = stage::copy_inputs(&source, &workspace)?;
    files::json(&runner.out.join("staging.json"), &staged)?;
    let report = runner.out.join("installed-cli.json");
    let args = vec![
        files::p(&workspace.join("rust/upstream-qualification/verify-installed-cli.mjs"))?,
        files::p(&workspace)?,
        files::p(&runner.out.join("installed-cli"))?,
        files::p(&report)?,
        files::p(&source)?,
    ];
    let mut command = runner.command("node", &args, &workspace)?;
    if let Some(target) = build_target {
        let target = fs::canonicalize(target).map_err(|error| error.to_string())?;
        if !target.is_dir() {
            return Err("npm qualification build target is not a directory".into());
        }
        command.env("CARGO_TARGET_DIR", target);
    }
    let result = runner.run_command(
        "actual original and native npm installation and CLI interfaces",
        command,
    );
    let after = stage::inputs(&source)?;
    files::json(&runner.out.join("source-after.json"), &json!(after))?;
    if before != after {
        return Err("current source changed during private npm qualification".into());
    }
    result?;
    let value: Value =
        serde_json::from_slice(&files::read(&report)?).map_err(|error| error.to_string())?;
    if value["passed"] != true
        || value["native_original_runtime_fallbacks"] != 0
        || value["cases"].as_array().is_none_or(|cases| {
            cases.len() != 72
                || [
                    "native-source",
                    "native-tar",
                    "native-local-tar",
                    "native-without-interpreters",
                ]
                .iter()
                .any(|kind| cases.iter().filter(|case| case["kind"] == *kind).count() != 18)
        })
        || value["failures"]
            .as_array()
            .is_none_or(|failures| !failures.is_empty())
        || value["source_install_verified"] != true
        || value["tar_install_verified"] != true
        || value["tampered_tar_rejected"] != true
        || value["tampered_local_tar_rejected"] != true
        || value["immutable_upstream_source_unchanged"] != true
    {
        return Err(
            "npm qualification is missing a required actual installation or execution".into(),
        );
    }
    files::json(
        &runner.out.join("npm-qualified.json"),
        &json!({
            "schema":"krds/actual-native-npm-cli-qualification@1", "passed":true,
            "source_inputs_unchanged":true, "source_before":runner.out.join("source-before.json"),
            "source_after":runner.out.join("source-after.json"), "report":report,
            "commands":runner.out.join("commands.json"), "native_original_runtime_fallbacks":0
        }),
    )?;
    Ok(json!({"passed":true,"out":runner.out,"report":report}))
}
