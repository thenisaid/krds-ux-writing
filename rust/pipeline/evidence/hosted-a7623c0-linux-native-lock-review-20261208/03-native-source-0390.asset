use crate::{
    Result,
    manifest::{self, FileState},
    process,
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs,
    path::{Component, Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct Options {
    pub source: PathBuf,
    pub out: PathBuf,
    pub internal: bool,
}

#[derive(Debug, Serialize)]
pub struct CommandRecord {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: String,
    pub output: process::Output,
}

#[derive(Debug, Serialize)]
pub struct BuildInfo {
    pub schema: String,
    pub source_root: String,
    pub git_head: String,
    pub target: String,
    pub internal_site: bool,
    pub tool_versions: BTreeMap<String, String>,
    pub commands: Vec<CommandRecord>,
    pub sources_before: BTreeMap<String, FileState>,
    pub sources_after: BTreeMap<String, FileState>,
    pub changed_inputs: Vec<String>,
    pub content_inputs: BTreeMap<String, FileState>,
    pub original_csp: BTreeMap<String, Vec<String>>,
    pub host_adapter_sha256: BTreeMap<String, String>,
    pub offline_build: process::Output,
    pub offline_verification: process::Output,
}

fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}
fn command(
    program: &str,
    args: Vec<String>,
    source: &Path,
    records: &mut Vec<CommandRecord>,
) -> Result<String> {
    let output = process::infrastructure(program, &args, source)?;
    let stdout = output.stdout.utf8.clone().unwrap_or_default();
    let success = output.exit_code == Some(0) && !output.timed_out;
    let failure = output.stderr.utf8.clone().unwrap_or_default();
    records.push(CommandRecord {
        program: program.into(),
        args,
        cwd: path_text(source),
        output,
    });
    if !success {
        return Err(format!("{program} failed: {failure}"));
    }
    Ok(stdout.trim().into())
}

fn parent_out(out: &Path) -> Result<PathBuf> {
    if out.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("--out must not contain '..'".into());
    }
    if fs::symlink_metadata(out).is_ok() {
        return Err(format!("refusing existing output: {}", out.display()));
    }
    let absolute = if out.is_absolute() {
        out.to_owned()
    } else {
        std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join(out)
    };
    let parent = absolute.parent().ok_or("output has no parent")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let parent = fs::canonicalize(parent).map_err(|e| e.to_string())?;
    let name = absolute.file_name().ok_or("output has no file name")?;
    Ok(parent.join(name))
}

fn source_snapshot(source: &Path) -> Result<BTreeMap<String, FileState>> {
    let mut result = BTreeMap::new();
    // Hash Rust/compiler inputs and content only. Explicitly never read .env,
    // credentials, node_modules, Git storage or recording/proof binaries.
    for directory in [
        "web",
        "web-common",
        "web-product",
        "domain",
        "domain-core",
        "extension",
        "package",
        "http-host",
        "generation-core",
        "cli",
        "tools",
        "tools-core",
        "ci-core",
        "quality-core",
        "native-support",
        "release",
    ] {
        snapshot_walk(
            source,
            &source.join("rust").join(directory),
            &mut result,
            true,
        )?;
    }
    for relative in [
        "rust/server-rs/src/port.rs",
        "rust/server-rs/src/js.rs",
        "rust/characterization/generation-data.json",
        "_config.yml",
    ] {
        snapshot_file(source, &source.join(relative), &mut result)?;
    }
    snapshot_walk(source, source, &mut result, false)?;
    Ok(result)
}
fn snapshot_walk(
    root: &Path,
    current: &Path,
    result: &mut BTreeMap<String, FileState>,
    rust: bool,
) -> Result<()> {
    let mut entries = fs::read_dir(current)
        .map_err(|e| format!("source input {}: {e}", current.display()))?
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let ty = entry.file_type().map_err(|e| e.to_string())?;
        if ty.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ty.is_dir() {
            let skipped = if rust {
                [
                    "target",
                    "node_modules",
                    "tests",
                    "fixtures",
                    "proof",
                    "reference",
                    "characterization",
                    "reports",
                    "evidence",
                ]
                .contains(&name.as_str())
                    || name.ends_with("-rs")
                    || name.ends_with("-reference")
                    || name.ends_with("-check")
            } else {
                [
                    "rust",
                    "node_modules",
                    "graft",
                    "graphify-out",
                    "tests",
                    "scripts",
                    "api",
                    "functions",
                    "bin",
                    "krds-extension",
                    "offline-app",
                    "local-skills",
                    "design-mockups",
                    "PPT",
                ]
                .contains(&name.as_str())
            };
            if !skipped {
                snapshot_walk(root, &path, result, rust)?;
            }
        } else if ty.is_file() {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default();
            let allowed = if rust {
                ["rs", "toml", "json", "html", "css", "js", "png", "lock"].contains(&ext)
            } else {
                [
                    "html", "css", "json", "md", "svg", "png", "jpg", "jpeg", "gif", "webp", "ico",
                    "woff", "woff2", "ttf", "otf", "pdf", "txt",
                ]
                .contains(&ext)
                    || ["LICENSE", "NOTICE", "VERSION", "_headers", "_redirects"]
                        .contains(&name.as_str())
            };
            if allowed {
                snapshot_file(root, &path, result)?;
            }
        }
    }
    // Additional content inputs used by the settled offline/extension assemblers.
    if current == root && !rust {
        for relative in [
            "offline-app/index.html",
            "krds-extension/popup.html",
            "krds-extension/popup.css",
            "krds-extension/content.css",
        ] {
            snapshot_file(root, &root.join(relative), result)?;
        }
    }
    Ok(())
}
fn snapshot_file(root: &Path, path: &Path, result: &mut BTreeMap<String, FileState>) -> Result<()> {
    let metadata =
        fs::symlink_metadata(path).map_err(|e| format!("input {}: {e}", path.display()))?;
    if !metadata.is_file() || metadata.is_symlink() {
        return Err(format!("non-regular source input: {}", path.display()));
    }
    let bytes = manifest::read(path)?;
    let relative = path
        .strip_prefix(root)
        .map_err(|e| e.to_string())?
        .to_str()
        .ok_or("non-UTF8 source path")?
        .replace('\\', "/");
    result.insert(
        relative,
        FileState {
            bytes: bytes.len() as u64,
            sha256: manifest::hash(bytes),
            mode: manifest::mode(&metadata),
        },
    );
    Ok(())
}

fn adapter_output(tuple: (String, String, i32)) -> process::Output {
    process::Output {
        exit_code: Some(tuple.2),
        signal: None,
        timed_out: false,
        stdout: process::Bytes::new(tuple.0.as_bytes()),
        stderr: process::Bytes::new(tuple.1.as_bytes()),
    }
}
fn successful(output: &process::Output, label: &str) -> Result<()> {
    if output.exit_code != Some(0) {
        return Err(format!(
            "{label}: {}",
            output.stderr.utf8.as_deref().unwrap_or("non-UTF8 error")
        ));
    }
    Ok(())
}
fn copy(source: &Path, out: &Path) -> Result<()> {
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::copy(source, out).map_err(|e| format!("copy {}: {e}", source.display()))?;
    Ok(())
}

/// Reserve the final directory exclusively and link only new regular files.
/// rename() can replace an empty directory created in its race window. Creating
/// the directory and each entry without replacement preserves collisions even
/// then. The manifest is last, so an interrupted publish cannot pass an audit.
fn publish(staging: &Path, out: &Path) -> Result<()> {
    let tree = manifest::tree(staging)?;
    fs::create_dir(out)
        .map_err(|e| format!("refusing output collision at {}: {e}", out.display()))?;
    manifest::set_mode(out, 0o755)?;
    for directory in tree.directories {
        let path = out.join(directory);
        fs::create_dir(&path).map_err(|e| format!("new release directory: {e}"))?;
        manifest::set_mode(&path, 0o755)?;
    }
    for file in tree
        .files
        .keys()
        .filter(|p| p.as_str() != manifest::MANIFEST_NAME)
    {
        fs::hard_link(staging.join(file), out.join(file)).map_err(|e| {
            format!("new release file {file}: {e}; partial output retained without replacement")
        })?;
    }
    fs::hard_link(
        staging.join(manifest::MANIFEST_NAME),
        out.join(manifest::MANIFEST_NAME),
    )
    .map_err(|e| format!("new release manifest: {e}"))?;
    Ok(())
}

pub fn run(options: &Options) -> Result<manifest::Manifest> {
    let source = fs::canonicalize(&options.source).map_err(|e| e.to_string())?;
    let out = parent_out(&options.out)?;
    if out == source {
        return Err("release output is the source root".into());
    }
    let parent = out.parent().ok_or("output parent missing")?;
    let staging = tempfile::Builder::new()
        .prefix(".krds-release-stage-")
        .tempdir_in(parent)
        .map_err(|e| e.to_string())?;
    let work = tempfile::Builder::new()
        .prefix(".krds-release-work-")
        .tempdir_in(parent)
        .map_err(|e| e.to_string())?;
    // Reuse one owned Cargo target directory without touching helper targets.
    let target_dir = source.join("rust/release/target/product-builds");
    let before = source_snapshot(&source)?;
    let mut commands = Vec::new();
    let cargo_version = command(
        "cargo",
        vec![format!("+{}", crate::RUST_VERSION), "--version".into()],
        &source,
        &mut commands,
    )?;
    let rustc_version = command(
        "rustc",
        vec![format!("+{}", crate::RUST_VERSION), "-vV".into()],
        &source,
        &mut commands,
    )?;
    let bindgen_version = command(
        "wasm-bindgen",
        vec!["--version".into()],
        &source,
        &mut commands,
    )?;
    if !cargo_version.starts_with("cargo 1.99.1 ")
        || !rustc_version.starts_with("rustc 1.99.1 ")
        || bindgen_version != "wasm-bindgen 0.2.130"
    {
        return Err("expected Cargo/Rust 1.99.1 and wasm-bindgen 0.2.130".into());
    }
    let host = rustc_version
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .ok_or("rustc omitted host target")?
        .to_owned();
    let targets = command(
        "rustup",
        vec![
            "target".into(),
            "list".into(),
            "--installed".into(),
            "--toolchain".into(),
            crate::RUST_VERSION.into(),
        ],
        &source,
        &mut commands,
    )?;
    if !targets
        .lines()
        .any(|target| target == "wasm32-unknown-unknown")
    {
        return Err("wasm32-unknown-unknown is not installed for Rust 1.99.1; no automatic tool installation".into());
    }
    let git_head = command(
        "git",
        vec!["rev-parse".into(), "HEAD".into()],
        &source,
        &mut commands,
    )?;
    fs::create_dir_all(staging.path().join("audit-inputs")).map_err(|e| e.to_string())?;
    for (crate_path, stem, label, mode) in [
        ("web", "krds_web", "web", "web"),
        ("web-product", "krds_web_product", "offline", "no-modules"),
        ("extension", "krds_extension", "extension", "web"),
    ] {
        eprintln!("Building locked Rust WASM: rust/{crate_path}");
        let cargo_manifest = source.join("rust").join(crate_path).join("Cargo.toml");
        if !cargo_manifest.with_file_name("Cargo.lock").is_file() {
            return Err(format!("missing locked manifest: {crate_path}"));
        }
        command(
            "cargo",
            vec![
                format!("+{}", crate::RUST_VERSION),
                "build".into(),
                "--locked".into(),
                "--release".into(),
                "--lib".into(),
                "--manifest-path".into(),
                path_text(&cargo_manifest),
                "--target".into(),
                "wasm32-unknown-unknown".into(),
                "--target-dir".into(),
                path_text(&target_dir),
            ],
            &source,
            &mut commands,
        )?;
        let raw = target_dir
            .join("wasm32-unknown-unknown/release")
            .join(format!("{stem}.wasm"));
        copy(
            &raw,
            &staging
                .path()
                .join("audit-inputs")
                .join(format!("{label}.wasm")),
        )?;
        let generated = work.path().join(label);
        let mut args = vec![
            path_text(&raw),
            "--target".into(),
            mode.into(),
            "--out-name".into(),
            stem.into(),
            "--out-dir".into(),
            path_text(&generated),
            "--no-typescript".into(),
        ];
        if label == "offline" {
            args.extend(["--no-modules-global".into(), "krdsOfflineWasm".into()]);
        }
        command("wasm-bindgen", args, &source, &mut commands)?;
    }
    let site = krds_package::build(
        &source,
        &work.path().join("web"),
        &staging.path().join("site"),
        options.internal,
    )?;
    let offline = staging.path().join("offline");
    let offline_build = adapter_output(krds_product_tooling::run_tool(
        "build-offline-app",
        &[
            "--wasm-pkg".into(),
            path_text(&work.path().join("offline")),
            "--output-dir".into(),
            path_text(&offline),
        ],
        &source,
    )?);
    successful(&offline_build, "native offline build")?;
    let offline_verification = adapter_output(krds_product_tooling::run_tool(
        "verify-offline-app-bundle",
        &[
            "--offline-root".into(),
            path_text(&offline),
            "--manifest".into(),
            path_text(&offline.join("release-manifest.json")),
            "--manifest-markdown".into(),
            path_text(&offline.join("MANIFEST.md")),
        ],
        &source,
    )?);
    successful(&offline_verification, "native offline verifier")?;
    let extension = staging.path().join("extension");
    for name in ["krds_extension.js", "krds_extension_bg.wasm"] {
        copy(
            &work.path().join("extension").join(name),
            &extension.join("pkg").join(name),
        )?;
    }
    copy(
        &source.join("rust/extension/manifest.json"),
        &extension.join("manifest.json"),
    )?;
    for name in ["page-hook.js", "content-loader.js", "popup-loader.js"] {
        copy(
            &source.join("rust/extension/host").join(name),
            &extension.join(name),
        )?;
    }
    for name in ["content.css", "popup.css"] {
        copy(
            &source.join("krds-extension").join(name),
            &extension.join(name),
        )?;
    }
    let popup = String::from_utf8(manifest::read(&source.join("krds-extension/popup.html"))?)
        .map_err(|e| e.to_string())?;
    let old = "<script src=\"popup.js\"></script>";
    if popup.matches(old).count() != 1 {
        return Err(
            "extension popup copying contract changed: expected exactly one popup.js entry".into(),
        );
    }
    fs::write(
        extension.join("popup.html"),
        popup.replace(
            old,
            "<script type=\"module\" src=\"popup-loader.js\"></script>",
        ),
    )
    .map_err(|e| e.to_string())?;
    fs::create_dir_all(extension.join("icons")).map_err(|e| e.to_string())?;
    for size in [16, 48, 128] {
        fs::write(
            extension.join(format!("icons/icon{size}.png")),
            krds_extension::icons::create_png(size)?,
        )
        .map_err(|e| e.to_string())?;
    }
    for (crate_path, binaries) in [
        ("http-host", &["krds-http-host", "krds-preview"][..]),
        ("cli", &["krds-lint"][..]),
        ("tools", &["krds-tools"][..]),
        ("release", &["krds-release"][..]),
    ] {
        eprintln!("Building locked native Rust binaries: rust/{crate_path}");
        let cargo_manifest = source.join("rust").join(crate_path).join("Cargo.toml");
        if !cargo_manifest.with_file_name("Cargo.lock").is_file() {
            return Err(format!("missing locked manifest: {crate_path}"));
        }
        command(
            "cargo",
            vec![
                format!("+{}", crate::RUST_VERSION),
                "build".into(),
                "--locked".into(),
                "--release".into(),
                "--bins".into(),
                "--manifest-path".into(),
                path_text(&cargo_manifest),
                "--target".into(),
                host.clone(),
                "--target-dir".into(),
                path_text(&target_dir),
            ],
            &source,
            &mut commands,
        )?;
        for name in binaries {
            let suffix = if host.contains("windows") { ".exe" } else { "" };
            let deliver = if *name == "krds-http-host" {
                "krds-server"
            } else {
                name
            };
            copy(
                &target_dir
                    .join(&host)
                    .join("release")
                    .join(format!("{name}{suffix}")),
                &staging.path().join(deliver),
            )?;
        }
    }
    let after = source_snapshot(&source)?;
    let changed = before
        .keys()
        .chain(after.keys())
        .filter(|key| before.get(*key) != after.get(*key))
        .cloned()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    if !changed.is_empty() {
        return Err(format!(
            "source inputs changed during build; rerun on final inputs: {}",
            changed.join(", ")
        ));
    }
    let mut content = BTreeMap::new();
    let mut original_csp = BTreeMap::new();
    for asset in site.assets {
        let source_path = source.join(&asset.path);
        if source_path.is_file() && !asset.path.starts_with("wasm/") {
            let key = format!("site/{}", asset.path);
            let state = before
                .get(&asset.path)
                .ok_or_else(|| format!("unhashed site input: {}", asset.path))?;
            content.insert(key, state.clone());
            if asset.path.ends_with(".html") {
                let html =
                    String::from_utf8(manifest::read(&source_path)?).map_err(|e| e.to_string())?;
                original_csp.insert(
                    format!("site/{}", asset.path),
                    crate::audit::inspect_html(&html)?.csp,
                );
            }
        }
    }
    for (out_path, input) in [
        ("offline/index.html", "offline-app/index.html"),
        ("extension/popup.html", "krds-extension/popup.html"),
        ("extension/popup.css", "krds-extension/popup.css"),
        ("extension/content.css", "krds-extension/content.css"),
    ] {
        content.insert(
            out_path.into(),
            before
                .get(input)
                .ok_or("missing content input hash")?
                .clone(),
        );
    }
    let info = BuildInfo {
        schema: "krds/native-release-build@1".into(),
        source_root: path_text(&source),
        git_head,
        target: host.clone(),
        internal_site: options.internal,
        tool_versions: BTreeMap::from([
            ("cargo".into(), cargo_version),
            ("rustc".into(), rustc_version),
            ("wasm-bindgen".into(), bindgen_version),
            ("installed-targets".into(), targets),
        ]),
        commands,
        sources_before: before,
        sources_after: after,
        changed_inputs: changed,
        content_inputs: content,
        original_csp,
        host_adapter_sha256: crate::audit::host_adapters()
            .into_iter()
            .map(|(name, data)| (name.into(), manifest::hash(data)))
            .collect(),
        offline_build,
        offline_verification,
    };
    manifest::write_json(&staging.path().join("build-info.json"), &info)?;
    let actual = manifest::tree(staging.path())?;
    for path in actual.directories {
        manifest::set_mode(&staging.path().join(path), 0o755)?;
    }
    for path in actual.files.keys() {
        manifest::set_mode(
            &staging.path().join(path),
            if manifest::NATIVE_NAMES.contains(&path.as_str()) {
                0o755
            } else {
                0o644
            },
        )?;
    }
    manifest::set_mode(staging.path(), 0o755)?;
    let release = manifest::create(staging.path(), host)?;
    manifest::write_json(&staging.path().join(manifest::MANIFEST_NAME), &release)?;
    let audit = crate::audit::run(staging.path(), None)?;
    if !audit.passed {
        return Err(format!(
            "staged release audit failed: {}",
            audit.violations.join("; ")
        ));
    }
    if fs::symlink_metadata(&out).is_ok() {
        return Err(format!("output appeared during build: {}", out.display()));
    }
    publish(staging.path(), &out)?;
    eprintln!(
        "Built and audited {} files at {}",
        release.files.len(),
        out.display()
    );
    Ok(release)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn final_publish_preserves_a_collision_that_appears_after_staging() {
        let root = tempfile::tempdir().unwrap();
        let staging = root.path().join("stage");
        fs::create_dir(&staging).unwrap();
        fs::write(staging.join("build-info.json"), "{}").unwrap();
        fs::write(staging.join(manifest::MANIFEST_NAME), "{}").unwrap();
        let out = root.path().join("release");
        fs::create_dir(&out).unwrap();
        fs::write(out.join("sentinel"), "preserve this").unwrap();
        assert!(
            publish(&staging, &out)
                .unwrap_err()
                .contains("refusing output collision")
        );
        assert_eq!(fs::read(out.join("sentinel")).unwrap(), b"preserve this");
        assert!(!out.join(manifest::MANIFEST_NAME).exists());
    }
}
