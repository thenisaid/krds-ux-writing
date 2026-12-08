//! Execute the real upstream controls in their own immutable source version.
use crate::Result;
use krds_pipeline::{files, runner::Runner, stage, upstream_source};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

const VERSION: &str = "rust/upstream-reference/fd64901";
const MANIFEST_SHA256: &str = "90c6c328b42ce2723922dd90d920aa21786a25f4c38c570ed7134e7b54f6a696";
const TEST: &str = "tests/vercel-deployment-config.test.js";

fn inputs(source: &Path) -> Result<BTreeMap<String, Value>> {
    let declaration = source.join(VERSION).join("source-manifest.json");
    let raw = files::read(&declaration)?;
    if files::hash(&raw) != MANIFEST_SHA256 {
        return Err("immutable fd649013 source manifest differs from the reviewed version".into());
    }
    let manifest: Value = serde_json::from_slice(&raw).map_err(|error| error.to_string())?;
    let originals = manifest["all_upstream_tracked_files"]
        .as_object()
        .ok_or("immutable upstream source inventory missing")?;
    if originals.len() != 232 || !originals.contains_key(TEST) {
        return Err("complete immutable upstream source and original six controls required".into());
    }
    // The existing staging validator checks the entire declared reference tree,
    // including missing, changed, extra and normally excluded dist inputs.
    let selected = stage::inputs(source)?;
    let prefix = format!("{VERSION}/source/");
    let selected: BTreeMap<_, _> = selected
        .into_iter()
        .filter(|(relative, row)| relative.starts_with(&prefix) && row.get("bytes").is_some())
        .collect();
    if selected.len() != originals.len()
        || originals
            .keys()
            .any(|relative| !selected.contains_key(&format!("{prefix}{relative}")))
    {
        return Err("complete reviewed upstream source was not selected".into());
    }
    Ok(selected)
}

pub fn run(source: &Path, out: &Path) -> Result<Value> {
    let source = fs::canonicalize(source).map_err(|error| error.to_string())?;
    let mut runner = Runner::new(out, None)?;
    upstream_source::materialize(&source, &runner.out)?;
    let before = inputs(&source)?;
    files::json(
        &runner.out.join("reference-source-before.json"),
        &json!(before),
    )?;
    let reference = runner.out.join("immutable-upstream");
    let prefix = format!("{VERSION}/source/");
    for relative in before.keys() {
        let destination = reference.join(
            relative
                .strip_prefix(&prefix)
                .ok_or("upstream input escaped its version")?,
        );
        let original = source.join(relative);
        files::copy(&original, &destination)?;
        fs::set_permissions(
            &destination,
            fs::metadata(&original)
                .map_err(|error| error.to_string())?
                .permissions(),
        )
        .map_err(|error| error.to_string())?;
    }
    let report_path = runner.out.join("six-original-controls.json");
    let execution = (|| -> Result<Value> {
        let node = runner.run(
            "actual Node for immutable upstream",
            "node",
            &["--version".into()],
            &reference,
        )?;
        if node.stdout.decode()? != b"v22.23.5\n" {
            return Err("immutable upstream requires actual Node 22.23.5".into());
        }
        runner.run(
            "install exact locked original Vitest infrastructure",
            "npm",
            &[
                "ci".into(),
                "--ignore-scripts".into(),
                "--no-audit".into(),
                "--no-fund".into(),
            ],
            &reference,
        )?;
        runner.run(
            "six unchanged actual upstream deployment assertions",
            "node",
            &[
                files::p(&reference.join("node_modules/vitest/vitest.mjs"))?,
                "run".into(),
                TEST.into(),
                "--reporter=json".into(),
                format!("--outputFile={}", files::p(&report_path)?),
            ],
            &reference,
        )?;
        let report: Value = serde_json::from_slice(&files::read(&report_path)?)
            .map_err(|error| error.to_string())?;
        if report["success"] != true
            || report["numTotalTests"] != 6
            || report["numPassedTests"] != 6
            || report["numFailedTests"] != 0
            || report["numPendingTests"] != 0
        {
            return Err("all six unchanged original deployment controls must pass".into());
        }
        let assertions = report["testResults"]
            .as_array()
            .ok_or("original six-control result is incomplete")?
            .iter()
            .flat_map(|suite| suite["assertionResults"].as_array().into_iter().flatten())
            .collect::<Vec<_>>();
        if assertions.len() != 6 || assertions.iter().any(|result| result["status"] != "passed") {
            return Err("an original deployment assertion is missing, excluded or failed".into());
        }
        for (relative, expected) in &before {
            let copy = reference.join(
                relative
                    .strip_prefix(&prefix)
                    .ok_or("upstream input escaped")?,
            );
            let raw = files::read(&copy)?;
            if expected["bytes"].as_u64() != Some(raw.len() as u64)
                || expected["sha256"].as_str() != Some(&files::hash(&raw))
            {
                return Err(format!(
                    "original input changed during its actual suite: {relative}"
                ));
            }
            #[cfg(unix)]
            if expected["mode"].as_u64() != Some(files::mode(&copy)? as u64) {
                return Err(format!(
                    "original input mode changed during its actual suite: {relative}"
                ));
            }
        }
        Ok(report)
    })();
    let after = inputs(&source)?;
    files::json(
        &runner.out.join("reference-source-after.json"),
        &json!(after),
    )?;
    let passed = execution.is_ok() && before == after;
    let report = json!({
        "schema":"krds/actual-immutable-upstream-six-controls@1",
        "upstream":"fd6490132f27a103f29da14e9f5c610231de6669",
        "source_manifest_sha256":MANIFEST_SHA256,
        "source_files":before.len(), "original_test":TEST,
        "passed":passed, "source_inputs_unchanged":before == after,
        "actual_original_report":report_path, "commands":runner.out.join("commands.json"),
        "result":execution.as_ref().ok(), "error":execution.as_ref().err(),
        "merged_Rust_view_3_of_6_refusal_preserved":true,
        "native_CLI_Origin_routing_provider_and_bootstrap_qualification_completed":false,
    });
    files::json(&runner.out.join("reference-qualified.json"), &report)?;
    execution?;
    if !passed {
        return Err("immutable upstream inputs changed during six-control qualification".into());
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_actual_reference_selection_keeps_all_232_files_and_excludes_directory_rows() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let selected = inputs(source).unwrap();
        assert_eq!(selected.len(), 232);
        assert!(selected.values().all(|row| row["bytes"].is_u64()));
        assert!(selected.contains_key(
            "rust/upstream-reference/fd64901/source/offline-app/dist/jargon-dictionary.js"
        ));
        assert!(selected.contains_key(
            "rust/upstream-reference/fd64901/source/tests/vercel-deployment-config.test.js"
        ));
    }
}
