//! Explicit source-built native process prerequisite for the two OWL proofs.
use crate::{Result, files, proofs, runner::Runner, stage};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub const MANIFEST: &str = "rust/native-support/Cargo.toml";
pub const INSTALLED: &str = "rust/native-support/target/release/krds-native-support";
pub const OWL_PROOFS: &[&str] = &[
    "rust/native-support/proof/owl-error-rs",
    "rust/native-support/proof/owl-json-rs",
];
const CONTRACT: &[(&str, &str)] = &[
    (
        MANIFEST,
        "589fe97937705d428710231bf120ca9b803309e06b46a57f322d10243481e0b3",
    ),
    (
        "rust/native-support/proof/owl-error-rs/src/port.rs",
        "d0772121e5534ec6d4d85753ea5b0dd9a1f2c8a810403fa051a14107fffa32b4",
    ),
    (
        "rust/native-support/proof/owl-json-rs/src/port.rs",
        "95ac7c0f71c80744a84537f84d5c1f6f023f43a516424e2e84e8ab0d4e8e612a",
    ),
    (
        "rust/native-support/reference/native-owl-json.rs",
        "848a4b9887d38773d81efe0e892da0436055f8cf01e13dadfc70dc0f9f1694c0",
    ),
];

pub fn required(slot: &proofs::Slot) -> bool {
    OWL_PROOFS.contains(&slot.selected_proof.as_str())
}

fn regular(path: &Path) -> Result<Vec<u8>> {
    let metadata =
        fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(format!(
            "native prerequisite requires an ordinary file: {}",
            path.display()
        ));
    }
    for parent in path.parent().into_iter().flat_map(Path::ancestors) {
        let metadata = fs::symlink_metadata(parent).map_err(|error| error.to_string())?;
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            return Err(format!(
                "native prerequisite parent is aliased: {}",
                parent.display()
            ));
        }
    }
    files::read(path)
}

pub fn source_inputs(root: &Path) -> Result<BTreeMap<String, Value>> {
    for (relative, expected) in CONTRACT {
        let bytes = regular(&root.join(relative))?;
        let consumed = files::hash(&bytes);
        if consumed != *expected {
            return Err(format!(
                "OWL native prerequisite source contract changed: {relative}; expected SHA-256 {expected}, consumed SHA-256 {consumed}"
            ));
        }
    }
    regular(&root.join("rust/native-support/Cargo.lock"))?;
    Ok(stage::inputs(root)?
        .into_iter()
        .filter(|(path, _)| {
            path.starts_with("rust/native-support/")
                && (!path.starts_with("rust/native-support/proof/")
                    || CONTRACT.iter().any(|(name, _)| path == name))
        })
        .collect())
}

pub fn build_arguments(root: &Path, target: &Path) -> Result<Vec<String>> {
    Ok(vec![
        format!("+{}", crate::RUST_VERSION),
        "build".into(),
        "--locked".into(),
        "--release".into(),
        "--manifest-path".into(),
        files::p(&root.join(MANIFEST))?,
        "--bin".into(),
        "krds-native-support".into(),
        "--target-dir".into(),
        files::p(target)?,
    ])
}

pub fn native_image(bytes: &[u8], host: &str, arch: &str) -> Result<()> {
    let valid = match (host, arch) {
        ("linux", "x86_64") => {
            bytes.len() >= 64 && bytes[..6] == *b"\x7fELF\x02\x01" && bytes[18..20] == [62, 0]
        }
        ("linux", "aarch64") => {
            bytes.len() >= 64 && bytes[..6] == *b"\x7fELF\x02\x01" && bytes[18..20] == [183, 0]
        }
        ("macos", "aarch64") => {
            bytes.len() >= 32 && bytes[..8] == [0xcf, 0xfa, 0xed, 0xfe, 12, 0, 0, 1]
        }
        ("macos", "x86_64") => {
            bytes.len() >= 32 && bytes[..8] == [0xcf, 0xfa, 0xed, 0xfe, 7, 0, 0, 1]
        }
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(
            "native prerequisite output is not an executable for the actual host/architecture"
                .into(),
        )
    }
}

pub fn identity(path: &Path) -> Result<Value> {
    let bytes = regular(path)?;
    Ok(
        json!({"path":path,"bytes":bytes.len(),"sha256":files::hash(&bytes),"mode":files::mode(path)?}),
    )
}

fn executable(path: &Path) -> Result<Value> {
    let bytes = regular(path)?;
    native_image(&bytes, std::env::consts::OS, std::env::consts::ARCH)?;
    if files::mode(path)? & 0o111 == 0 {
        return Err("native prerequisite output lacks executable mode".into());
    }
    identity(path)
}

pub fn install(root: &Path, produced: &Path, expected: &Value) -> Result<Value> {
    if identity(produced)? != *expected {
        return Err(
            "native prerequisite produced bytes or mode changed before installation".into(),
        );
    }
    let target = root.join("rust/native-support/target");
    if fs::symlink_metadata(&target).is_ok() {
        return Err(format!(
            "native prerequisite refuses unknown output collision: {}",
            target.display()
        ));
    }
    regular(&root.join(MANIFEST))?;
    fs::create_dir(&target).map_err(|error| error.to_string())?;
    fs::create_dir(target.join("release")).map_err(|error| error.to_string())?;
    let installed = root.join(INSTALLED);
    files::copy(produced, &installed)?;
    let consumed = identity(&installed)?;
    if identity(produced)? != *expected
        || consumed["bytes"] != expected["bytes"]
        || consumed["sha256"] != expected["sha256"]
        || consumed["mode"] != expected["mode"]
    {
        return Err("native prerequisite copy differs from the exact source-built output".into());
    }
    Ok(consumed)
}

pub struct NativeOwl {
    workspace: PathBuf,
    output: PathBuf,
    inputs: BTreeMap<String, Value>,
    produced: Value,
    installed: Value,
    event_index: usize,
    event: Value,
}

pub fn prepare(workspace: &Path, runner: &mut Runner) -> Result<NativeOwl> {
    if workspace != Path::new(crate::ORIGINAL_WORKSPACE)
        || !matches!(std::env::consts::OS, "macos" | "linux")
    {
        return Err(
            "OWL native prerequisite requires the already exclusive actual-host original-path view"
                .into(),
        );
    }
    let out = files::reserve(&runner.out.join("owl-native-prerequisite"))?;
    let target = out.join("cargo-target");
    let args = build_arguments(workspace, &target)?;
    let before = source_inputs(workspace);
    let guarded_before = stage::guarded(workspace);
    let event_index = runner.events.len();
    let observed = before.as_ref().map_err(Clone::clone).and_then(|_| {
        guarded_before.as_ref().map_err(Clone::clone)?;
        if fs::symlink_metadata(workspace.join("rust/native-support/target")).is_ok() {
            return Err(
                "OWL native prerequisite refuses an existing native-support target tree".into(),
            );
        }
        let mut command = runner.command("cargo", &args, workspace)?;
        command
            .env("CARGO_TARGET_DIR", &target)
            .env("RUSTUP_TOOLCHAIN", crate::RUST_VERSION);
        runner.observe(
            "explicit locked source-built OWL native CLI prerequisite",
            &mut command,
        )
    });
    let after = source_inputs(workspace);
    let guarded_after = stage::guarded(workspace);
    let unchanged = before
        .as_ref()
        .is_ok_and(|before| after.as_ref().is_ok_and(|after| before == after))
        && guarded_before
            .as_ref()
            .is_ok_and(|before| guarded_after.as_ref().is_ok_and(|after| before == after));
    let result = (|| -> Result<(Value, Value)> {
        let output = observed.as_ref().map_err(Clone::clone)?;
        if output.exit_code != Some(0) || output.timed_out {
            return Err(format!(
                "OWL native prerequisite build failed: exit {:?}, timeout {}",
                output.exit_code, output.timed_out
            ));
        }
        if !unchanged {
            return Err(
                "OWL native prerequisite build changed sealed source or lock inputs".into(),
            );
        }
        let produced_path = target.join("release/krds-native-support");
        let produced = executable(&produced_path)?;
        let installed = install(workspace, &produced_path, &produced)?;
        executable(&workspace.join(INSTALLED))?;
        Ok((produced, installed))
    })();
    let report = json!({"phase":"build-and-install","required":true,"passed":result.is_ok(),
        "command":{"program":"cargo","argv":args,"cargo_target_dir":target,"toolchain":crate::RUST_VERSION},
        "process":runner.events.get(event_index),"error":result.as_ref().err(),"build_error":observed.as_ref().err(),
        "source_inputs_before":before.as_ref().ok(),"source_inputs_after":after.as_ref().ok(),
        "source_guard_unchanged":unchanged,"source_guard_error":guarded_after.as_ref().err(),
        "changed_sources":before.as_ref().ok().zip(after.as_ref().ok()).map(|(before,after)| proofs::input_changes(before,after)),
        "produced":result.as_ref().ok().map(|(produced,_)|produced),
        "installed":result.as_ref().ok().map(|(_,installed)|installed),
        "unknown_collisions_refused":true,"source_build_only_no_original_execution":true});
    let report_path = out.join("build.json");
    files::json(&report_path, &report)?;
    crate::diagnostics::emit_owned(
        crate::diagnostics::Kind::NativePrerequisite,
        &report_path,
        &runner.out,
    );
    let (produced, installed) = result?;
    Ok(NativeOwl {
        workspace: workspace.into(),
        output: runner.out.clone(),
        inputs: before?,
        produced,
        installed,
        event_index,
        event: runner
            .events
            .get(event_index)
            .ok_or("native prerequisite build event missing")?
            .clone(),
    })
}

impl NativeOwl {
    pub fn verify(&self, workspace: &Path, runner: &Runner) -> Result<Value> {
        if self.workspace != workspace
            || self.output != runner.out
            || source_inputs(workspace)? != self.inputs
            || runner.events.get(self.event_index) != Some(&self.event)
            || self.event["exit_code"] != 0
            || self.event["timed_out"] != false
        {
            return Err("OWL native prerequisite is stale, from another source/run or has changed source/command custody".into());
        }
        for channel in ["stdout", "stderr"] {
            let anchor = &self.event[channel];
            let path = Path::new(
                anchor["path"]
                    .as_str()
                    .ok_or("native prerequisite stream path missing")?,
            );
            if path.parent() != Some(self.output.as_path()) {
                return Err("native prerequisite stream is outside this run's owned output".into());
            }
            let bytes = regular(path)?;
            if json!(bytes.len()) != anchor["bytes"] || files::hash(&bytes) != anchor["sha256"] {
                return Err("native prerequisite consumed build stream changed".into());
            }
        }
        let produced_path = Path::new(
            self.produced["path"]
                .as_str()
                .ok_or("native produced path missing")?,
        );
        let produced = executable(produced_path)?;
        let installed = executable(&workspace.join(INSTALLED))?;
        if produced != self.produced || installed != self.installed {
            return Err("OWL native prerequisite executable bytes or modes changed before/after proof consumption".into());
        }
        Ok(
            json!({"produced":produced,"installed":installed,"source_inputs_sha256":files::hash(&serde_json::to_vec(&self.inputs).map_err(|error|error.to_string())?),
            "build_event_index":self.event_index,"build_event_sha256":files::hash(&serde_json::to_vec(&self.event).map_err(|error|error.to_string())?),
            "same_run_source_build":true}),
        )
    }
}
