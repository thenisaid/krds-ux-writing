use krds_fixture_assets::{
    Archive, IMMUTABLE_RECORDS, INTEGRATION_AUDIT_MANIFEST_BYTES, LINT_BASE_MANIFEST_BYTES,
    MANIFEST_BYTES, Result, SUPPLEMENTAL_IMMUTABLE_RECORDS, SUPPLEMENTAL_MANIFEST_BYTES, Selection,
    capture, embedded_archive, integration_audit_archive, lint_base_archive, materialize,
    supplemental_archive, verify, verify_immutable,
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, ffi::OsString, path::PathBuf};

fn bundle_check(archive: Archive<'_>) -> Value {
    json!({"schema":"krds/fixture-bundle-check@1","entries":archive.manifest().entries.len(),"objects":archive.manifest().objects.len(),"passed":true})
}

fn run() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let command = args.next().ok_or("usage: krds-fixture-assets materialize|verify --root PRIVATE_SOURCE_VIEW; check; inspect; immutable --root SOURCE; capture --source SOURCE --selection JSON --output NEW_BUNDLE")?;
    let mut flags = BTreeMap::<OsString, PathBuf>::new();
    while let Some(flag) = args.next() {
        if !["--root", "--source", "--selection", "--output"]
            .iter()
            .any(|s| flag == *s)
        {
            return Err(format!("unknown flag: {flag:?}"));
        }
        let value = args.next().ok_or("missing flag value")?;
        if flags.insert(flag, PathBuf::from(value)).is_some() {
            return Err("duplicate flag refused".into());
        }
    }
    let allowed: &[&str] = if command == "materialize"
        || command == "verify"
        || command == "immutable"
        || command == "immutable-supplement"
    {
        &["--root"]
    } else if command == "check"
        || command == "inspect"
        || command == "inspect-supplement"
        || command == "inspect-integration-audit"
        || command == "inspect-lint-base"
    {
        &[]
    } else if command == "capture" {
        &["--source", "--selection", "--output"]
    } else {
        return Err(format!("unknown command: {command:?}"));
    };
    if flags
        .keys()
        .any(|k| !allowed.iter().any(|a| k == std::ffi::OsStr::new(a)))
    {
        return Err("unexpected flag for this command".into());
    }
    let required = |name: &str| {
        flags
            .get(std::ffi::OsStr::new(name))
            .map(PathBuf::as_path)
            .ok_or_else(|| format!("required flag: {name}"))
    };
    let output = if command == "materialize" {
        serde_json::to_value(materialize(required("--root")?)?).map_err(|e| e.to_string())?
    } else if command == "verify" {
        serde_json::to_value(verify(required("--root")?)?).map_err(|e| e.to_string())?
    } else if command == "check" {
        let mut report = bundle_check(embedded_archive()?);
        report["supplemental"] = bundle_check(supplemental_archive()?);
        report["integration_audit"] = bundle_check(integration_audit_archive()?);
        report["lint_base"] = bundle_check(lint_base_archive()?);
        report
    } else if command == "inspect" {
        serde_json::from_slice(MANIFEST_BYTES).map_err(|e| e.to_string())?
    } else if command == "inspect-supplement" {
        serde_json::from_slice(SUPPLEMENTAL_MANIFEST_BYTES).map_err(|e| e.to_string())?
    } else if command == "inspect-integration-audit" {
        serde_json::from_slice(INTEGRATION_AUDIT_MANIFEST_BYTES).map_err(|e| e.to_string())?
    } else if command == "inspect-lint-base" {
        serde_json::from_slice(LINT_BASE_MANIFEST_BYTES).map_err(|e| e.to_string())?
    } else if command == "immutable" {
        json!({"schema":"krds/immutable-fixture-records@1","records":verify_immutable(required("--root")?, IMMUTABLE_RECORDS)?,"records_sha256":krds_fixture_assets::sha256(IMMUTABLE_RECORDS),"passed":true})
    } else if command == "immutable-supplement" {
        json!({"schema":"krds/immutable-supplemental-records@2","records":verify_immutable(required("--root")?, SUPPLEMENTAL_IMMUTABLE_RECORDS)?,"records_sha256":krds_fixture_assets::sha256(SUPPLEMENTAL_IMMUTABLE_RECORDS),"passed":true})
    } else if command == "capture" {
        let selection: Selection = serde_json::from_slice(
            &std::fs::read(required("--selection")?).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let manifest = capture(required("--source")?, required("--output")?, &selection)?;
        json!({"schema":"krds/fixture-capture@1","entries":manifest.entries.len(),"objects":manifest.objects.len(),"passed":true})
    } else {
        return Err(format!("unknown command: {command:?}"));
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&output).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("fixture-assets: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
