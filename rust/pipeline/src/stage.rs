use crate::{ORIGINAL_WORKSPACE, Result, files, runner::Runner};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

// These are immutable source dependencies, not a general evidence exception.
// The build-check adapter is an original source directory named `build`.
pub const SEALED_SOURCE_INPUTS: &[(&str, &str)] = &[
    (
        "rust/pipeline/evidence/hosted-originals-20261207/index.json",
        "c94b37f0586a37916631f661d43dcac723b990bbb50880afe28a7da2c209d9e5",
    ),
    (
        "rust/pipeline/evidence/hosted-originals-20261207/proofs.asset",
        "c8e6f9d7f031bb138e86a1bb19c6017065bea0f07be7eb6fe6a6e3773b3ded25",
    ),
    (
        "rust/web-product/tooling/characterization/build/index.ts",
        "0f97dd0d12fe9bca5b331063bbd8cc688aca330ee2e47fc5eee74b2894abbf26",
    ),
    (
        "rust/web-product/tooling/characterization/build/reference.cjs",
        "7cf62fe8c684341c2cd38bd9fe5f6f0e4ad04360e684a4a2ef1a3900c386ac9b",
    ),
    (
        "rust/web-product/tooling/characterization/build/inputs.jsonl",
        "7520c3f15e9cf034f44998a22586d71e4e3f4b2d567cdf331ebc8c204dbe6a8c",
    ),
];
pub const SEALED_COERCION_REFERENCE: (&str, &str) = (
    "rust/verification/product-final/evidence/coercion-reference.json",
    "3125c7567494f05d3ee4376f09bd8df14601f5a5ffbcd0d89556cb74c197586a",
);
const BUILD_REFERENCE_ROOT: &str = "rust/web-product/tooling/characterization/build";
const UPSTREAM_MANIFEST: &str = "rust/upstream-reference/fd64901/source-manifest.json";
const UPSTREAM_ROOT: &str = "rust/upstream-reference/fd64901/source";
const UPSTREAM_MANIFEST_SHA256: &str =
    "90c6c328b42ce2723922dd90d920aa21786a25f4c38c570ed7134e7b54f6a696";
const UPSTREAM_MANIFEST_BYTES: &[u8] =
    include_bytes!("../../upstream-reference/fd64901/source-manifest.json");

fn upstream_rows() -> &'static BTreeMap<String, String> {
    static ROWS: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    ROWS.get_or_init(|| {
        serde_json::from_slice::<Value>(UPSTREAM_MANIFEST_BYTES)
            .ok()
            .and_then(|manifest| manifest["all_upstream_tracked_files"].as_object().cloned())
            .into_iter()
            .flatten()
            .filter_map(|(relative, row)| {
                row["sha256"]
                    .as_str()
                    .map(|hash| (format!("{UPSTREAM_ROOT}/{relative}"), hash.to_owned()))
            })
            .collect()
    })
}

fn upstream_inventory(root: &Path, current: &Path, files: &mut BTreeSet<String>) -> Result<()> {
    if !fs::symlink_metadata(current)
        .is_ok_and(|info| info.is_dir() && !info.file_type().is_symlink())
    {
        return Err(format!(
            "frozen upstream parent is not an ordinary directory: {}",
            current.display()
        ));
    }
    for entry in fs::read_dir(current).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        let relative = files::p(path.strip_prefix(root).map_err(|error| error.to_string())?)?
            .replace('\\', "/");
        let metadata = fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
        if metadata.is_dir() && !metadata.file_type().is_symlink() {
            if !upstream_rows()
                .keys()
                .any(|file| Path::new(file).starts_with(&relative))
            {
                return Err(format!(
                    "unexpected directory in frozen upstream source: {relative}"
                ));
            }
            upstream_inventory(root, &path, files)?;
        } else if metadata.is_file() && !metadata.file_type().is_symlink() {
            if !upstream_rows().contains_key(&relative) {
                return Err(format!(
                    "unexpected file in frozen upstream source: {relative}"
                ));
            }
            files.insert(relative);
        } else {
            return Err(format!("nonordinary frozen upstream source: {relative}"));
        }
    }
    Ok(())
}

fn verify_upstream_declaration(source: &Path) -> Result<()> {
    let declaration = source.join(UPSTREAM_MANIFEST);
    if !declaration
        .try_exists()
        .map_err(|error| error.to_string())?
    {
        if source
            .join(UPSTREAM_ROOT)
            .try_exists()
            .map_err(|error| error.to_string())?
        {
            return Err(format!(
                "missing frozen upstream declaration: {UPSTREAM_MANIFEST}"
            ));
        }
        return Ok(());
    }
    for relative in [
        "rust",
        "rust/upstream-reference",
        "rust/upstream-reference/fd64901",
        UPSTREAM_ROOT,
    ] {
        if !fs::symlink_metadata(source.join(relative))
            .is_ok_and(|info| info.is_dir() && !info.file_type().is_symlink())
        {
            return Err(format!(
                "frozen upstream parent is not an ordinary directory: {relative}"
            ));
        }
    }
    if files::hash(UPSTREAM_MANIFEST_BYTES) != UPSTREAM_MANIFEST_SHA256
        || upstream_rows().len() != 232
        || !fs::symlink_metadata(&declaration)
            .is_ok_and(|info| info.is_file() && !info.file_type().is_symlink())
        || files::hash(&files::read(&declaration)?) != UPSTREAM_MANIFEST_SHA256
    {
        return Err(format!(
            "frozen upstream source declaration changed: {UPSTREAM_MANIFEST}; expected SHA-256 {UPSTREAM_MANIFEST_SHA256}"
        ));
    }
    let mut actual = BTreeSet::new();
    upstream_inventory(source, &source.join(UPSTREAM_ROOT), &mut actual)?;
    let expected = upstream_rows().keys().cloned().collect::<BTreeSet<_>>();
    if actual != expected {
        return Err(format!(
            "frozen upstream source inventory changed; missing: {:?}",
            expected.difference(&actual).collect::<Vec<_>>()
        ));
    }
    Ok(())
}

fn sealed_source_path(relative: &Path) -> bool {
    SEALED_SOURCE_INPUTS
        .iter()
        .chain(std::iter::once(&SEALED_COERCION_REFERENCE))
        .any(|(path, _)| Path::new(path).starts_with(relative))
        || upstream_rows()
            .keys()
            .any(|path| Path::new(path).starts_with(relative))
}

fn sealed_source_hash(relative: &Path) -> Option<&'static str> {
    SEALED_SOURCE_INPUTS
        .iter()
        .chain(std::iter::once(&SEALED_COERCION_REFERENCE))
        .find(|(path, _)| relative == Path::new(path))
        .map(|(_, hash)| *hash)
        .or_else(|| {
            upstream_rows()
                .iter()
                .find(|(path, _)| relative == Path::new(path))
                .map(|(_, hash)| hash.as_str())
        })
}

fn ignored(relative: &Path, directory: bool, include_app: bool) -> bool {
    // The integrated products build http-host/web directly. The primary's
    // separate app-lift scaffold is not an input to this validation unit.
    if !include_app && relative.starts_with("rust/app") && !relative.starts_with("rust/app-cases") {
        return true;
    }
    // Official tool downloads and final-audit payload captures are evidence,
    // not source inputs. Zig is supplied explicitly to the platform command.
    if relative.starts_with("rust/final-audit")
        || relative.starts_with("rust/final-integration-audit")
        || (relative.starts_with("rust/verification") && !sealed_source_path(relative))
        || relative
            .strip_prefix("rust/research")
            .ok()
            .and_then(|p| p.components().next())
            .is_some_and(|c| c.as_os_str().to_string_lossy().starts_with("zig-"))
    {
        return true;
    }
    if relative.starts_with("rust/web-common/characterization/browser") {
        return ![
            "rust/web-common/characterization/browser",
            "rust/web-common/characterization/browser/original",
            "rust/web-common/characterization/browser/original/radar-color-cases.json",
        ]
        .iter()
        .any(|p| relative == Path::new(p));
    }
    if relative.starts_with("rust/browser-state") {
        return true;
    }
    if relative.starts_with(BUILD_REFERENCE_ROOT) && !sealed_source_path(relative) {
        return true;
    }
    if relative
        .components()
        .any(|c| c.as_os_str() == "characterization")
        && !directory
    {
        let name = relative.file_name().and_then(|v| v.to_str()).unwrap_or("");
        if matches!(
            relative.extension().and_then(|e| e.to_str()),
            Some("stderr" | "stdout" | "log")
        ) || name.contains("-gate-")
            || name.ends_with("gate.json")
            || name.contains("-diff-")
        {
            return true;
        }
    }
    // Live evidence is output. These two characterization assets are actual
    // shared Rust build/test inputs and remain byte-exact.
    if relative.starts_with("rust/characterization") && !directory {
        let name = relative.file_name().and_then(|v| v.to_str()).unwrap_or("");
        if ![
            "generation-data.json",
            "source-root.txt",
            "body-order-original.json",
        ]
        .contains(&name)
            && !matches!(
                relative.extension().and_then(|e| e.to_str()),
                Some("py" | "mjs" | "js" | "ts")
            )
        {
            return true;
        }
    }
    if relative
        .components()
        .next()
        .is_some_and(|c| c.as_os_str() == "rust")
        && relative.components().any(|c| c.as_os_str() == "evidence")
        && !sealed_source_path(relative)
    {
        return true;
    }
    if relative.parent() == Some(Path::new("rust"))
        && relative.extension().is_some_and(|e| e == "md")
    {
        return true;
    }
    if [
        "rust/native-support/reference/runs",
        "rust/native-support/reference/browser-session",
        "rust/native-support/reference/playwright-env",
        "rust/native-support/reference/wheels",
        "rust/native-support/reference/clock/__pycache__",
        "rust/native-support/rust",
        "rust/integration/browser",
        "rust/extension/evidence/browser",
        "rust/web-product/evidence/browser",
    ]
    .iter()
    .any(|p| relative.starts_with(p))
    {
        return true;
    }
    // This tree includes intentionally broken and cyclic symlink fixtures. The
    // unchanged seed.json reconstructs it for the process tests; it is never a
    // build input or a source runtime.
    if relative.starts_with("rust/cli/fixtures/input") {
        return true;
    }
    let name = relative.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if name == ".git"
        || name == "node_modules"
        || name == "graft"
        || name == ".gstack"
        || name == ".env"
        || name.starts_with(".env.")
        || [".npmrc", ".netrc", ".pypirc", ".curlrc", ".git-credentials"].contains(&name)
        || name.starts_with(".venv")
        || name.starts_with(".playwright")
    {
        return true;
    }
    let in_rust = relative
        .components()
        .next()
        .is_some_and(|c| c.as_os_str() == "rust");
    in_rust
        && directory
        && !sealed_source_path(relative)
        && [
            "target",
            "build",
            "dist",
            ".tools",
            ".windows-tools",
            ".cache",
            "pkg",
            "playwright-browsers",
            "verification-target",
            "__pycache__",
        ]
        .contains(&name)
}

pub fn inputs(source: &Path) -> Result<BTreeMap<String, Value>> {
    verify_upstream_declaration(source)?;
    let mut rows = BTreeMap::new();
    walk(source, source, &mut rows, false)?;
    if rows.contains_key(UPSTREAM_MANIFEST) {
        let manifest: Value =
            serde_json::from_slice(UPSTREAM_MANIFEST_BYTES).map_err(|error| error.to_string())?;
        for (path, expected) in upstream_rows() {
            if rows.get(path).is_none_or(|row| row["sha256"] != *expected) {
                return Err(format!(
                    "missing frozen upstream staging input: {path}; expected SHA-256 {expected}"
                ));
            }
            let relative = path
                .strip_prefix(&format!("{UPSTREAM_ROOT}/"))
                .ok_or("frozen upstream row escaped its immutable source root")?;
            let original = &manifest["all_upstream_tracked_files"][relative];
            if rows[path]["bytes"] != original["bytes"]
                || (cfg!(unix) && rows[path]["mode"] != original["mode"])
            {
                return Err(format!(
                    "frozen upstream source bytes or native mode changed: {path}"
                ));
            }
        }
    }
    for (declaration, required) in [
        (krds_host_profiles::ORIGIN_PATH, &SEALED_SOURCE_INPUTS[..2]),
        (
            "rust/web-product/tooling/build-check/rust-anything.json",
            &SEALED_SOURCE_INPUTS[2..],
        ),
    ] {
        if rows.contains_key(declaration) {
            for (relative, hash) in required {
                if !rows.contains_key(*relative) {
                    return Err(format!(
                        "missing sealed staging source input: {relative}; expected SHA-256 {hash}"
                    ));
                }
            }
        }
    }
    let (relative, hash) = SEALED_COERCION_REFERENCE;
    if rows.contains_key("rust/web-product/tests/json_coercion.rs") && !rows.contains_key(relative)
    {
        return Err(format!(
            "missing sealed staging source input: {relative}; expected SHA-256 {hash}"
        ));
    }
    Ok(rows)
}

/// Additional source inputs for the separately authorized app-lift copy.
/// Product staging keeps excluding the scaffold and the shared root reports.
pub fn app_inputs(source: &Path) -> Result<BTreeMap<String, Value>> {
    let app = source.join("rust/app");
    let metadata = fs::symlink_metadata(&app).map_err(|e| e.to_string())?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err("app source must be an ordinary directory".into());
    }
    let mut rows = BTreeMap::from([(
        "rust/app".into(),
        json!({"kind":"directory","mode":files::mode(&app)?}),
    )]);
    walk(source, &app, &mut rows, true)?;
    for row in rows.values_mut().filter(|row| row.get("kind").is_none()) {
        row["kind"] = json!("file");
    }
    for relative in ["rust/DECISIONS.md", "rust/RULES.md", "rust/MAP.md"] {
        let path = source.join(relative);
        let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            return Err("app decision/rule/map input must be an ordinary file".into());
        }
        let bytes = files::read(&path)?;
        rows.insert(
            relative.into(),
            json!({"kind":"file","bytes":bytes.len(),"sha256":files::hash(&bytes),"mode":files::mode(&path)?}),
        );
    }
    Ok(rows)
}

fn walk(
    source: &Path,
    current: &Path,
    rows: &mut BTreeMap<String, Value>,
    include_app: bool,
) -> Result<()> {
    let mut entries = fs::read_dir(current)
        .map_err(|e| e.to_string())?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let relative = path.strip_prefix(source).map_err(|e| e.to_string())?;
        let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if ignored(relative, metadata.is_dir(), include_app) {
            continue;
        }
        if metadata.file_type().is_symlink() {
            let fixture = relative.components().any(|c| {
                ["fixtures", "file-cases", "read-fixtures"]
                    .iter()
                    .any(|name| c.as_os_str() == *name)
            });
            if fixture {
                let target = fs::read_link(&path).map_err(|e| e.to_string())?;
                if target.is_absolute() {
                    return Err("absolute reference fixture link refused".into());
                }
                let target = files::p(&target)?;
                rows.insert(files::p(relative)?.replace('\\',"/"),json!({"kind":"reference-fixture-symlink","target":target,"sha256":files::hash(target.as_bytes())}));
                continue;
            }
            return Err(format!(
                "source symlink is outside the staging contract: {}",
                path.display()
            ));
        }
        if sealed_source_path(relative)
            && ((sealed_source_hash(relative).is_some() && !metadata.is_file())
                || (sealed_source_hash(relative).is_none() && !metadata.is_dir()))
        {
            return Err(format!(
                "sealed staging source requires ordinary files and directory parents: {}",
                path.display()
            ));
        }
        if metadata.is_dir() {
            rows.insert(
                files::p(relative)?.replace('\\', "/"),
                json!({"kind":"directory","mode":files::mode(&path)?}),
            );
            walk(source, &path, rows, include_app)?;
        } else if metadata.is_file() {
            let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if ["node", "so", "dylib", "dll", "exe", "wasm"].contains(&extension)
                && !relative.components().any(|c| c.as_os_str() == "fixtures")
                && sealed_source_hash(relative).is_none()
            {
                continue;
            }
            let bytes = files::read(&path)?;
            let hash = files::hash(&bytes);
            let recorded_path = files::p(relative)?.replace('\\', "/");
            if let Some(expected) = sealed_source_hash(relative)
                && hash != expected
            {
                return Err(format!(
                    "sealed staging source input changed: {}; repository-relative path {recorded_path}; expected SHA-256 {expected}, consumed SHA-256 {hash}",
                    relative.display(),
                ));
            }
            rows.insert(
                recorded_path,
                json!({
                    "bytes":bytes.len(), "sha256":hash, "mode":files::mode(&path)?
                }),
            );
        } else {
            return Err(format!("special source file refused: {}", path.display()));
        }
    }
    Ok(())
}

pub fn copy_inputs(source: &Path, output: &Path) -> Result<Value> {
    let before = inputs(source)?;
    let relocations = copy_selected(source, output, &before, true)?;
    let after = inputs(source)?;
    if before != after {
        let changed: std::collections::BTreeSet<_> = before
            .keys()
            .chain(after.keys())
            .filter(|p| before.get(*p) != after.get(*p))
            .cloned()
            .collect();
        return Err(format!(
            "source inputs changed while staging; retained private output is not qualified: {changed:?}"
        ));
    }
    Ok(json!({
        "schema":"krds/pipeline-staging@1", "source":source, "output":output,
        "source_files":before.iter().filter(|(_,v)|v["kind"]!="directory").collect::<BTreeMap<_,_>>(),
        "source_directories":before.iter().filter(|(_,v)|v["kind"]=="directory").collect::<BTreeMap<_,_>>(),
        "source_unchanged":true, "proof_root_relocations":relocations,
        "excluded":"Git state, actual env files, node_modules, downloaded runtimes, compiled caches and generated Rust outputs"
    }))
}

pub fn copy_app_inputs(source: &Path, output: &Path) -> Result<Value> {
    let before = app_inputs(source)?;
    for required in [
        "rust/app/Cargo.toml",
        "rust/app/Cargo.lock",
        "rust/app/rust-anything.json",
        "rust/app/src/main.rs",
    ] {
        if before.get(required).is_none_or(|v| v["kind"] != "file") {
            return Err(format!("missing actual app input: {required}"));
        }
    }
    // Preflight every new path before writing any of the app or decision files.
    let output = fs::canonicalize(output).map_err(|e| e.to_string())?;
    for relative in before.keys() {
        let destination = output.join(relative);
        if fs::symlink_metadata(&destination).is_ok() {
            return Err(format!("refusing app input collision: {relative}"));
        }
        let mut parent = destination.parent();
        while let Some(path) = parent {
            if path == output {
                break;
            }
            if let Ok(metadata) = fs::symlink_metadata(path)
                && (!metadata.is_dir() || metadata.file_type().is_symlink())
            {
                return Err("app input parent is a file or symlink".into());
            }
            parent = path.parent();
        }
    }
    copy_selected(source, &output, &before, false)?;
    if app_inputs(source)? != before || app_inputs(&output)? != before {
        return Err("app source changed during the byte-exact lift copy".into());
    }
    Ok(
        json!({"schema":"krds/pipeline-app-inputs@1","source":source,"output":output,
        "files":before,"source_unchanged":true,"exact_bytes_paths_and_modes":true,
        "metadata_rewritten":false}),
    )
}

fn copy_selected(
    source: &Path,
    output: &Path,
    before: &BTreeMap<String, Value>,
    relocate_proofs: bool,
) -> Result<Vec<Value>> {
    let mut relocations = Vec::new();
    for relative in before.keys() {
        let from = source.join(relative);
        let to = output.join(relative);
        if before[relative]["kind"] == "directory" {
            fs::create_dir_all(&to).map_err(|e| e.to_string())?;
            continue;
        }
        if before[relative]["kind"] == "reference-fixture-symlink" {
            let target = before[relative]["target"]
                .as_str()
                .ok_or("fixture link target missing")?;
            fs::create_dir_all(to.parent().ok_or("fixture link parent missing")?)
                .map_err(|e| e.to_string())?;
            #[cfg(unix)]
            std::os::unix::fs::symlink(target, &to).map_err(|e| e.to_string())?;
            #[cfg(windows)]
            std::os::windows::fs::symlink_file(target, &to).map_err(|e| e.to_string())?;
            continue;
        }
        if relocate_proofs && relative.ends_with("/rust-anything.json") {
            let bytes = files::read(&from)?;
            let mut config: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            if config["schema"] == "rust-anything/bridge@1" {
                let old = config["root"].as_str().ok_or("proof root is missing")?;
                let suffix = Path::new(old)
                    .strip_prefix(source)
                    .or_else(|_| Path::new(old).strip_prefix(ORIGINAL_WORKSPACE))
                    .map_err(|_| {
                        format!("proof source root is outside the recorded workspace: {old}")
                    })?;
                let new = files::p(&output.join(suffix))?;
                let old = old.to_owned();
                config["root"] = json!(new);
                files::json(&to, &config)?;
                fs::set_permissions(
                    &to,
                    fs::metadata(&from)
                        .map_err(|e| e.to_string())?
                        .permissions(),
                )
                .map_err(|e| e.to_string())?;
                relocations.push(json!({
                    "path":relative, "old_root":old, "new_root":new,
                    "input_sha256":files::hash(&bytes),
                    "output_sha256":files::hash(&files::read(&to)?),
                    "change":"source-location metadata only; cases, exports, assertions and original bytes untouched"
                }));
                continue;
            }
        }
        files::copy(&from, &to)?;
    }
    // Apply directory permissions after its contents have been copied. An
    // empty read fixture remains a directory, and read-only source modes do
    // not prevent staging its children.
    for (relative, entry) in before.iter().rev() {
        if entry["kind"] == "directory" {
            fs::set_permissions(
                output.join(relative),
                fs::metadata(source.join(relative))
                    .map_err(|e| e.to_string())?
                    .permissions(),
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok(relocations)
}

pub fn run(source: &Path, runner: &mut Runner) -> Result<PathBuf> {
    let source = fs::canonicalize(source).map_err(|e| e.to_string())?;
    let output = runner.out.join("workspace");
    copy_repository(&source, &output, runner)?;
    Ok(output)
}

fn git_path_argument(path: &Path) -> std::ffi::OsString {
    files::external_path_argument(path)
}

// Rust retains verbatim filesystem paths after Windows canonicalization.
// Git arguments use ordinary drive/UNC syntax; only the namespace prefix
// changes, with native UTF-16 data retained even when it is not Unicode.
#[cfg(test)]
fn windows_git_path_units(path: &[u16]) -> Vec<u16> {
    files::windows_tool_path_units(path)
}

fn copy_repository(source: &Path, output: &Path, runner: &mut Runner) -> Result<()> {
    let before = runner.run(
        "source HEAD",
        "git",
        &["rev-parse".into(), "HEAD".into()],
        source,
    )?;
    let head = before
        .stdout
        .utf8
        .as_deref()
        .ok_or("Git HEAD was not UTF-8")?
        .trim()
        .to_owned();
    let mut clone_args = Vec::new();
    if cfg!(windows) {
        clone_args.extend(["-c", "core.longpaths=true"].map(str::to_owned));
    }
    clone_args.extend(["clone", "--local", "--no-hardlinks", "--no-checkout"].map(str::to_owned));
    let mut clone = runner.command("git", &clone_args, source)?;
    clone.args([git_path_argument(source), git_path_argument(output)]);
    runner.run_command(
        "private Git object copy without checkout or shared index",
        clone,
    )?;
    let copied_head = runner.run(
        "private HEAD",
        "git",
        &["rev-parse".into(), "HEAD".into()],
        output,
    )?;
    if copied_head.stdout.utf8.as_deref().map(str::trim) != Some(&head) {
        return Err("Git HEAD changed while creating private verification copy".into());
    }
    let mut report = copy_inputs(source, output)?;
    report["fixture_assets"] = materialize_fixtures(output, runner)?;
    report["git_head"] = json!(head);
    files::json(&runner.out.join("staging.json"), &report)?;
    Ok(())
}

#[cfg(test)]
mod git_path_tests {
    use super::*;

    fn wide(path: &str) -> Vec<u16> {
        path.encode_utf16().collect()
    }

    #[test]
    fn windows_git_arguments_preserve_drive_unc_unicode_and_native_units() {
        for (input, expected) in [
            (
                r"\\?\C:\Users\runneradmin\Temp\source",
                r"C:\Users\runneradmin\Temp\source",
            ),
            (r"\\?\c:\사용자\서울😀\사본", r"c:\사용자\서울😀\사본"),
            (r"\\?\UNC\서버\자료😀\사본", r"\\서버\자료😀\사본"),
            (r"\\?\uNc\server\share\source", r"\\server\share\source"),
        ] {
            assert_eq!(windows_git_path_units(&wide(input)), wide(expected));
        }
        let suffix = wide(&format!("{}\\서울😀", "long-component\\".repeat(30)));
        let mut long = wide(r"\\?\C:\");
        long.extend_from_slice(&suffix);
        let mut expected_long = wide(r"C:\");
        expected_long.extend_from_slice(&suffix);
        assert!(long.len() > 260);
        assert_eq!(windows_git_path_units(&long), expected_long);

        for (prefix, ordinary) in [
            (r"\\?\C:\", r"C:\"),
            (r"\\?\UNC\server\share\", r"\\server\share\"),
        ] {
            let mut input = wide(prefix);
            input.extend_from_slice(&[0xd800, u16::from(b'x'), 0xdc00]);
            let mut expected = wide(ordinary);
            expected.extend_from_slice(&[0xd800, u16::from(b'x'), 0xdc00]);
            assert_eq!(windows_git_path_units(&input), expected);
        }
    }

    #[test]
    fn windows_git_arguments_preserve_ordinary_paths_and_other_namespaces() {
        for path in [
            r"C:\Users\서울😀",
            r"\\server\share\서울😀",
            r"relative\서울😀",
            r"\\?\C:relative",
            r"\\?\Volume{identifier}\source",
            r"\\.\device\source",
            "/tmp/private/서울😀",
        ] {
            let units = wide(path);
            assert_eq!(windows_git_path_units(&units), units);
        }
    }

    #[test]
    #[cfg(windows)]
    fn native_windows_git_arguments_keep_utf16_through_the_command_boundary() {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        for (input_prefix, expected_prefix) in [
            (r"\\?\C:\사용자😀\", r"C:\사용자😀\"),
            (r"\\?\UNC\서버\자료😀\", r"\\서버\자료😀\"),
        ] {
            let suffix = [0xd800, u16::from(b'x'), 0xdc00];
            let mut input_units = wide(input_prefix);
            input_units.extend_from_slice(&suffix);
            let input = std::ffi::OsString::from_wide(&input_units);
            let mut expected = wide(expected_prefix);
            expected.extend_from_slice(&suffix);
            let argument = git_path_argument(Path::new(&input));
            assert_eq!(argument.encode_wide().collect::<Vec<_>>(), expected);
        }
    }

    #[test]
    #[cfg(unix)]
    fn unix_git_arguments_keep_literal_windows_prefixes_and_raw_bytes() {
        use std::os::unix::ffi::OsStrExt;
        let literal = Path::new(r"\\?\C:\서울😀");
        assert_eq!(git_path_argument(literal), literal.as_os_str());
        let bytes = b"private/\xff\xfe";
        let raw = Path::new(std::ffi::OsStr::from_bytes(bytes));
        assert_eq!(git_path_argument(raw).as_os_str().as_bytes(), bytes);
    }
}

fn materialize_fixtures(workspace: &Path, runner: &mut Runner) -> Result<Value> {
    let manifest = workspace.join("rust/fixture-assets/Cargo.toml");
    if !manifest.exists() {
        return Ok(json!({"present_in_source_snapshot":false}));
    }
    if !cfg!(unix) {
        return Ok(
            json!({"present_in_source_snapshot":true,"materialized":false,
            "qualification":"Windows desktop products do not consume Unix raw-path fixtures; exact Unix paths/permissions require the separate Linux checks and gates job"}),
        );
    }
    let bundles = [
        ("", "bundle/manifest.json"),
        ("supplemental", "supplemental/v1/bundle/manifest.json"),
        ("integration_audit", "supplemental/v3/bundle/manifest.json"),
        ("lint_base", "supplemental/v4/bundle/manifest.json"),
    ]
    .into_iter()
    .map(|(name, relative)| -> Result<_> {
        let bytes = files::read(&workspace.join("rust/fixture-assets").join(relative))?;
        let manifest: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        Ok((name, files::hash(&bytes), manifest))
    })
    .collect::<Result<Vec<_>>>()?;
    let immutable_bytes =
        files::read(&workspace.join("rust/fixture-assets/immutable-records.json"))?;
    let immutable: Value = serde_json::from_slice(&immutable_bytes).map_err(|e| e.to_string())?;
    let immutable_count = immutable
        .as_array()
        .ok_or("immutable record seal is not an array")?
        .len();
    if immutable_count == 0 {
        return Err("empty immutable fixture record seal refused".into());
    }
    let supplemental_immutable_bytes =
        files::read(&workspace.join("rust/fixture-assets/supplemental/v2/immutable-records.json"))?;
    let supplemental_immutable: Value =
        serde_json::from_slice(&supplemental_immutable_bytes).map_err(|e| e.to_string())?;
    let supplemental_immutable_count = supplemental_immutable
        .as_array()
        .filter(|records| !records.is_empty())
        .ok_or("empty or malformed supplemental immutable record seal refused")?
        .len();
    let lock = manifest.with_file_name("Cargo.lock");
    let lock_bytes = files::read(&lock)?;
    runner.cargo(
        "locked native lossless fixture materializer",
        &manifest,
        &[
            "build",
            "--locked",
            "--release",
            "--bin",
            "krds-fixture-assets",
        ],
        workspace,
    )?;
    let binary = crate::products::binary(&runner.out.join("cargo-target"), "krds-fixture-assets");
    let mut effects = Vec::new();
    for command in ["materialize", "verify", "immutable", "immutable-supplement"] {
        let output = runner.run(
            &format!("native lossless fixture {command} in private source view"),
            &files::p(&binary)?,
            &[command.into(), "--root".into(), files::p(workspace)?],
            workspace,
        )?;
        let verification: Value =
            serde_json::from_slice(&output.stdout.decode()?).map_err(|e| e.to_string())?;
        if command == "immutable" || command == "immutable-supplement" {
            let (schema, count, bytes) = if command == "immutable" {
                (
                    "krds/immutable-fixture-records@1",
                    immutable_count,
                    &immutable_bytes,
                )
            } else {
                (
                    "krds/immutable-supplemental-records@2",
                    supplemental_immutable_count,
                    &supplemental_immutable_bytes,
                )
            };
            if verification["schema"] != schema
                || verification["passed"] != true
                || verification["records"] != count
                || verification["records_sha256"] != files::hash(bytes)
            {
                return Err(
                    "native immutable fixture verification differs from consumed seal".into(),
                );
            }
        } else {
            for (name, seal, manifest) in &bundles {
                let part = if name.is_empty() {
                    &verification
                } else {
                    &verification[*name]
                };
                verify_fixture_report(part, seal, manifest)?;
            }
        }
        effects.push(json!({
            "command":command,"exit_code":output.exit_code,
            "verification":verification,
            "stdout":output.stdout,"stderr":output.stderr,
        }));
    }
    if files::read(&lock)? != lock_bytes {
        return Err("fixture staging changed its committed lockfile".into());
    }
    let mut result = json!({"present_in_source_snapshot":true,"native_binary_sha256":files::hash(&files::read(&binary)?),
        "cargo_lock_sha256":files::hash(&lock_bytes),
        "immutable_records_sha256":files::hash(&immutable_bytes),
        "processes":effects,
        "policy":"actual lossless materialization and strict native verification before compilation; complete physical-mode diagnostics retained"});
    for (name, seal, _) in bundles {
        if name.is_empty() {
            result["manifest_sha256"] = json!(seal);
        } else {
            result[name] = json!({"manifest_sha256":seal});
        }
    }
    result["supplemental"]["immutable_records_sha256"] =
        json!(files::hash(&supplemental_immutable_bytes));
    result["supplemental"]["authorized_setup_transition_sha256"] =
        json!(files::hash(&files::read(&workspace.join(
            "rust/fixture-assets/supplemental/v2/authorized-setup-transition.json"
        ))?));
    Ok(result)
}

fn verify_fixture_report(report: &Value, seal: &str, manifest: &Value) -> Result<()> {
    let expected_entries = manifest["entries"]
        .as_array()
        .filter(|entries| !entries.is_empty())
        .ok_or("consumed fixture manifest has no entries")?;
    let expected_counts = ["file", "directory", "symlink"].map(|kind| {
        expected_entries
            .iter()
            .filter(|entry| entry["kind"] == kind)
            .count() as u64
    });
    let expected_bytes = expected_entries
        .iter()
        .filter(|entry| entry["kind"] != "directory")
        .try_fold(0u64, |total, entry| {
            total
                .checked_add(
                    entry["bytes"]
                        .as_u64()
                        .ok_or("fixture manifest omitted file or symlink target bytes")?,
                )
                .ok_or("fixture manifest byte count overflow")
        })?;
    let entries = report["entries"]
        .as_u64()
        .ok_or("fixture verifier omitted entries")?;
    let counts = ["files", "directories", "symlinks"]
        .iter()
        .map(|name| {
            report[*name]
                .as_u64()
                .ok_or_else(|| format!("fixture verifier omitted {name}"))
        })
        .collect::<Result<Vec<_>>>()?;
    if report["schema"] != "krds/fixture-verification@1"
        || report["manifest_sha256"] != seal
        || entries == 0
        || counts[0] == 0
        || counts.iter().sum::<u64>() != entries
        || entries != expected_entries.len() as u64
        || counts != expected_counts
        || report["raw_bytes"] != expected_bytes
        || report["exact_bytes_and_paths"] != true
        || report["exact_file_directory_modes"] != true
    {
        return Err("fixture verifier lacks exact nonempty sealed byte/path/mode evidence".into());
    }
    let limitations = report["symlink_mode_limitations"]
        .as_array()
        .ok_or("fixture verifier omitted mode diagnostics")?;
    if report["exact_symlink_modes"] != true
        && (!cfg!(target_os = "linux") || limitations.is_empty())
    {
        return Err("fixture verifier lacks qualified symlink permission evidence".into());
    }
    if limitations.iter().any(|v| {
        v["actual_mode"] != 0o777
            || v["source_mode"].as_u64().is_none()
            || v["path_base64"].as_str().is_none_or(str::is_empty)
            || v["reason"].as_str().is_none_or(str::is_empty)
    }) {
        return Err(
            "fixture verifier has incomplete physical symlink permission diagnostics".into(),
        );
    }
    Ok(())
}

/// An exclusively created source view can use the original absolute path on
/// an ephemeral runner. Cargo's manifest directory then agrees with unchanged
/// path-bound fixture guards. Move only that newly owned view into the report
/// directory when finished; never replace or remove an existing workspace.
pub struct SourceView {
    pub root: PathBuf,
    retained: Option<PathBuf>,
}

impl SourceView {
    pub fn retain(mut self) -> Result<PathBuf> {
        self.retain_inner()
    }

    fn retain_inner(&mut self) -> Result<PathBuf> {
        let Some(destination) = self.retained.as_ref() else {
            return Ok(self.root.clone());
        };
        if fs::symlink_metadata(destination).is_ok() {
            return Err("refusing retained source view collision".into());
        }
        let metadata = fs::symlink_metadata(&self.root).map_err(|e| e.to_string())?;
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            return Err("owned source view changed its directory identity".into());
        }
        match fs::rename(&self.root, destination) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::CrossesDevices => {
                copy_owned_view(&self.root, destination)?;
                fs::remove_dir_all(&self.root).map_err(|e| {
                    format!(
                        "verified owned view copied to {}; source cleanup failed: {e}",
                        destination.display()
                    )
                })?;
            }
            Err(error) => {
                return Err(format!(
                    "owned view retained at {}; could not move to {}: {error}",
                    self.root.display(),
                    destination.display()
                ));
            }
        }
        let destination = destination.to_owned();
        self.root = destination.clone();
        self.retained = None;
        Ok(destination)
    }
}

// Retention includes generated Cargo/npm output as evidence, so it preserves
// links as links instead of applying the runtime package's no-symlink policy.
// It is only called for the SourceView directory created exclusively above.
fn copy_owned_view(source: &Path, destination: &Path) -> Result<()> {
    fs::create_dir(destination).map_err(|e| format!("owned retention collision: {e}"))?;
    let entries = |at: &Path| -> Result<Vec<std::ffi::OsString>> {
        let mut names = fs::read_dir(at)
            .map_err(|e| e.to_string())?
            .map(|entry| entry.map(|e| e.file_name()))
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        names.sort();
        Ok(names)
    };
    let names = entries(source)?;
    for name in &names {
        let from = source.join(name);
        let to = destination.join(name);
        let metadata = fs::symlink_metadata(&from).map_err(|e| e.to_string())?;
        if metadata.file_type().is_symlink() {
            let target = fs::read_link(&from).map_err(|e| e.to_string())?;
            #[cfg(unix)]
            std::os::unix::fs::symlink(&target, &to).map_err(|e| e.to_string())?;
            #[cfg(windows)]
            if from.is_dir() {
                std::os::windows::fs::symlink_dir(&target, &to).map_err(|e| e.to_string())?;
            } else {
                std::os::windows::fs::symlink_file(&target, &to).map_err(|e| e.to_string())?;
            }
            if fs::read_link(&to).map_err(|e| e.to_string())? != target {
                return Err("retained link target differs".into());
            }
        } else if metadata.is_dir() {
            copy_owned_view(&from, &to)?;
        } else if metadata.is_file() {
            files::copy(&from, &to)?;
            if files::read(&from)? != files::read(&to)? || files::mode(&from)? != files::mode(&to)?
            {
                return Err("retained file bytes or mode differ".into());
            }
        } else {
            return Err("special file in exclusively owned view refused".into());
        }
    }
    fs::set_permissions(
        destination,
        fs::metadata(source)
            .map_err(|e| e.to_string())?
            .permissions(),
    )
    .map_err(|e| e.to_string())?;
    if entries(source)? != names
        || entries(destination)? != names
        || files::mode(source)? != files::mode(destination)?
    {
        return Err("owned view changed during cross-filesystem retention".into());
    }
    Ok(())
}

impl Drop for SourceView {
    fn drop(&mut self) {
        if self.retained.is_some()
            && let Err(error) = self.retain_inner()
        {
            eprintln!("Source-view retention failed: {error}");
        }
    }
}

pub fn prepare(source: &Path, runner: &mut Runner, view: Option<&Path>) -> Result<SourceView> {
    let Some(view) = view else {
        return Ok(SourceView {
            root: run(source, runner)?,
            retained: None,
        });
    };
    let source = fs::canonicalize(source).map_err(|e| e.to_string())?;
    let name = view
        .file_name()
        .ok_or("source view requires a directory name")?;
    if !files::safe_relative(Path::new(name)) {
        return Err("unsafe source view name".into());
    }
    let parent = view
        .parent()
        .ok_or("source view requires an existing parent")?;
    let parent = fs::canonicalize(parent).map_err(|e| e.to_string())?;
    let root = parent.join(name);
    if root.starts_with(&source) || source.starts_with(&root) {
        return Err("external source view must be disjoint from its inputs".into());
    }
    let destination = runner.out.join("workspace");
    if fs::symlink_metadata(&destination).is_ok() {
        return Err("refusing retained source view collision".into());
    }
    fs::create_dir(&root)
        .map_err(|e| format!("refusing source view collision at {}: {e}", root.display()))?;
    let prepared = SourceView {
        root,
        retained: Some(destination.clone()),
    };
    files::json(
        &runner.out.join("source-view.json"),
        &json!({"execution_path":prepared.root,"retained_as":destination,
            "ownership":"exclusively created new directory; existing paths refused; retained on success or failure"}),
    )?;
    copy_repository(&source, &prepared.root, runner)?;
    Ok(prepared)
}

pub fn guarded(source: &Path) -> Result<BTreeMap<String, Value>> {
    Ok(inputs(source)?
        .into_iter()
        .filter(|(path, _)| {
            path.ends_with("cases.jsonl")
                || path.ends_with("Cargo.lock")
                || path.ends_with(".rs")
                || path == crate::proofs::RECORDING_CLOCK
                || (path.starts_with("rust/native-support/") && path.ends_with("Cargo.toml"))
                || path.contains(".test.")
                || path.starts_with("tests/")
                || ((path.contains("/reference/")
                    || path.contains("/fixtures/")
                    || path.contains("/characterization/"))
                    && !path.contains("/.rust-anything/")
                    && !path.contains("/file-cases/")
                    && !path.contains("/read-fixtures/")
                    && path.ends_with(".json"))
        })
        .collect())
}

#[cfg(test)]
mod retention_tests {
    use super::*;

    #[test]
    fn fixture_report_requires_the_consumed_manifest_and_exact_nonempty_results() {
        let seal = "a".repeat(64);
        let manifest = json!({"entries":[{"kind":"file","bytes":7},{"kind":"directory"},{"kind":"symlink","bytes":3}]});
        assert!(verify_fixture_report(&json!({"passed":true}), &seal, &manifest).is_err());
        let mut report = json!({"schema":"krds/fixture-verification@1","manifest_sha256":seal,
            "entries":3,"files":1,"directories":1,"symlinks":1,"raw_bytes":10,"exact_bytes_and_paths":true,
            "exact_file_directory_modes":true,"exact_symlink_modes":true,"symlink_mode_limitations":[]});
        assert!(verify_fixture_report(&report, &seal, &manifest).is_ok());
        report["manifest_sha256"] = json!("b".repeat(64));
        assert!(verify_fixture_report(&report, &seal, &manifest).is_err());
        report["manifest_sha256"] = json!(seal);
        report["exact_bytes_and_paths"] = json!(false);
        assert!(verify_fixture_report(&report, &seal, &manifest).is_err());
        report["exact_bytes_and_paths"] = json!(true);
        report["raw_bytes"] = json!(6);
        assert!(verify_fixture_report(&report, &seal, &manifest).is_err());
        report["raw_bytes"] = json!(10);
        report["entries"] = json!(4);
        report["directories"] = json!(2);
        assert!(verify_fixture_report(&report, &seal, &manifest).is_err());
        assert!(verify_fixture_report(&json!(null), &seal, &manifest).is_err());
    }

    #[test]
    fn cross_filesystem_copy_preserves_empty_directories_modes_and_links_without_following() {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path().join("source");
        fs::create_dir_all(source.join("empty")).unwrap();
        fs::write(source.join("tool"), "서울😀").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(source.join("tool"), fs::Permissions::from_mode(0o751)).unwrap();
            fs::set_permissions(source.join("empty"), fs::Permissions::from_mode(0o750)).unwrap();
            std::os::unix::fs::symlink("missing", source.join("broken")).unwrap();
            std::os::unix::fs::symlink(".", source.join("cycle")).unwrap();
        }
        let copied = tmp.path().join("copy");
        copy_owned_view(&source, &copied).unwrap();
        assert!(copied.join("empty").is_dir());
        assert_eq!(
            files::mode(&source.join("empty")).unwrap(),
            files::mode(&copied.join("empty")).unwrap()
        );
        assert_eq!(
            files::mode(&source.join("tool")).unwrap(),
            files::mode(&copied.join("tool")).unwrap()
        );
        assert_eq!(
            files::read(&copied.join("tool")).unwrap(),
            "서울😀".as_bytes()
        );
        #[cfg(unix)]
        assert_eq!(fs::read_link(copied.join("cycle")).unwrap(), Path::new("."));
        assert!(copy_owned_view(&source, &copied).is_err());
        assert!(source.join("tool").is_file());
    }
}
