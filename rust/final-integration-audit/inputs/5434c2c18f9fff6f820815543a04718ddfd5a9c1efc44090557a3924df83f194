use crate::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path};

pub const MANIFEST_NAME: &str = "release-manifest.json";
pub const SCHEMA: &str = "krds/native-release@1";
pub const NATIVE_NAMES: [&str; 5] = [
    "krds-server",
    "krds-lint",
    "krds-preview",
    "krds-tools",
    "krds-release",
];

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    NativeExecutable,
    WasmModule,
    GeneratedBinding,
    HostAdapter,
    StaticWasmBytes,
    Html,
    Content,
    Metadata,
    BuildInput,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct File {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
    pub mode: u32,
    pub role: Role,
    pub reason: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: String,
    pub target: String,
    pub rust_version: String,
    pub wasm_bindgen_version: String,
    pub manifest_hash_scope: String,
    pub directories: Vec<String>,
    pub files: Vec<File>,
}

#[derive(Debug, Default)]
pub struct Tree {
    pub directories: Vec<String>,
    pub files: BTreeMap<String, FileState>,
}
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct FileState {
    pub bytes: u64,
    pub sha256: String,
    pub mode: u32,
}

pub fn hash(bytes: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(bytes.as_ref()))
}

pub fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))
}

pub fn json<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    Ok(bytes)
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    fs::write(path, json(value)?).map_err(|e| format!("write {}: {e}", path.display()))
}

/// Manifest paths are portable relative file names, not operating-system paths.
pub fn safe_path(path: &str) -> bool {
    !path.is_empty()
        && !path.contains(['\\', '\0', ':'])
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
        && !path.starts_with('/')
        && !path.chars().any(char::is_control)
}

pub fn forbidden(path: &str) -> Option<&str> {
    path.split('/').find(|part| {
        let lower = part.to_ascii_lowercase();
        [
            ".git",
            "node_modules",
            "tests",
            "test",
            "proof",
            "proofs",
            "fixtures",
            "characterization",
            "shadows",
            "napi",
        ]
        .contains(&lower.as_str())
            || lower.starts_with(".env")
    })
}

#[cfg(unix)]
pub fn mode(metadata: &fs::Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o7777
}
#[cfg(not(unix))]
pub fn mode(_: &fs::Metadata) -> u32 {
    0
}

#[cfg(unix)]
pub fn set_mode(path: &Path, value: u32) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(value)).map_err(|e| e.to_string())
}
#[cfg(not(unix))]
pub fn set_mode(_: &Path, _: u32) -> Result<()> {
    Ok(())
}

pub fn tree(root: &Path) -> Result<Tree> {
    if fs::symlink_metadata(root)
        .map_err(|e| e.to_string())?
        .is_symlink()
    {
        return Err("release root is a symlink".into());
    }
    let mut result = Tree::default();
    visit(root, root, &mut result)?;
    result.directories.sort();
    Ok(result)
}

fn visit(root: &Path, current: &Path, result: &mut Tree) -> Result<()> {
    let mut entries = fs::read_dir(current)
        .map_err(|e| e.to_string())?
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let relative = path
            .strip_prefix(root)
            .map_err(|e| e.to_string())?
            .to_str()
            .ok_or("non-UTF8 release path")?
            .replace('\\', "/");
        if !safe_path(&relative) {
            return Err(format!("unsafe release path: {relative:?}"));
        }
        if let Some(part) = forbidden(&relative) {
            return Err(format!("forbidden release path: {relative} ({part})"));
        }
        let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if metadata.is_symlink() {
            return Err(format!("symlink in release: {relative}"));
        }
        if metadata.is_dir() {
            result.directories.push(relative);
            visit(root, &path, result)?;
        } else if metadata.is_file() {
            let bytes = read(&path)?;
            result.files.insert(
                relative,
                FileState {
                    bytes: bytes.len() as u64,
                    sha256: hash(bytes),
                    mode: mode(&metadata),
                },
            );
        } else {
            return Err(format!("non-regular release file: {relative}"));
        }
    }
    Ok(())
}

pub fn classification(path: &str) -> Result<(Role, String)> {
    let (role, reason) = if NATIVE_NAMES.contains(&path) {
        (
            Role::NativeExecutable,
            "Locked Cargo build of the actual shared Rust service or tool",
        )
    } else {
        match path {
            "build-info.json"
            | "site/rust-assets.json"
            | "site/.nojekyll"
            | "offline/release-manifest.json"
            | "offline/MANIFEST.md"
            | "extension/manifest.json" => (
                Role::Metadata,
                "Release provenance or component package metadata",
            ),
            "audit-inputs/web.wasm"
            | "audit-inputs/offline.wasm"
            | "audit-inputs/extension.wasm" => (
                Role::BuildInput,
                "Raw Rust Cargo WASM retained to reproduce generated bindings without an interpreter",
            ),
            "site/wasm/krds_web_bg.wasm"
            | "offline/dist/krds_web_product_bg.wasm"
            | "extension/pkg/krds_extension_bg.wasm" => (
                Role::WasmModule,
                "Actual Rust product behavior compiled to WebAssembly",
            ),
            "site/wasm/krds_web.js"
            | "offline/dist/krds_web_product.js"
            | "extension/pkg/krds_extension.js" => (
                Role::GeneratedBinding,
                "wasm-bindgen 0.2.130 output reproduced byte-for-byte from the raw Rust WASM",
            ),
            "site/wasm/boot.js"
            | "offline/dist/offline-loader.js"
            | "extension/page-hook.js"
            | "extension/content-loader.js"
            | "extension/popup-loader.js" => (
                Role::HostAdapter,
                "Byte-exact reviewed WebAssembly bootstrap or browser value-setter adapter",
            ),
            "offline/dist/offline-wasm-bytes.js" => (
                Role::StaticWasmBytes,
                "One constant of base64 WASM data, decoded and compared to the offline module",
            ),
            "offline/index.html" | "extension/popup.html" => (
                Role::Html,
                "Original content HTML with Rust WASM entry scripts",
            ),
            "extension/content.css" | "extension/popup.css" => {
                (Role::Content, "Original stylesheet content")
            }
            "extension/icons/icon16.png"
            | "extension/icons/icon48.png"
            | "extension/icons/icon128.png" => (
                Role::Content,
                "PNG produced by the actual Rust procedural icon implementation",
            ),
            _ if path.starts_with("site/") && static_content(path) => {
                if path.ends_with(".html") {
                    (
                        Role::Html,
                        "Original content HTML with executable scripts and handlers removed",
                    )
                } else {
                    (
                        Role::Content,
                        "Original HTML/CSS/JSON/image/font/document content, never a source runtime",
                    )
                }
            }
            _ => return Err(format!("unrecognized runtime file: {path}")),
        }
    };
    Ok((role, reason.into()))
}

fn static_content(path: &str) -> bool {
    let name = path.strip_prefix("site/").unwrap_or(path);
    if ["LICENSE", "NOTICE", "VERSION", "_headers", "_redirects"].contains(&name) {
        return true;
    }
    if [
        "package.json",
        "package-lock.json",
        "vercel.json",
        "wrangler.toml",
    ]
    .contains(&name)
    {
        return false;
    }
    matches!(
        Path::new(name).extension().and_then(|e| e.to_str()),
        Some(
            "html"
                | "css"
                | "json"
                | "md"
                | "svg"
                | "png"
                | "jpg"
                | "jpeg"
                | "gif"
                | "webp"
                | "ico"
                | "woff"
                | "woff2"
                | "ttf"
                | "otf"
                | "pdf"
                | "txt"
        )
    )
}

pub fn create(root: &Path, target: String) -> Result<Manifest> {
    let actual = tree(root)?;
    let mut files = Vec::new();
    for (path, state) in actual.files {
        if path == MANIFEST_NAME {
            continue;
        }
        let (role, reason) = classification(&path)?;
        files.push(File {
            path,
            bytes: state.bytes,
            sha256: state.sha256,
            mode: state.mode,
            role,
            reason,
        });
    }
    Ok(Manifest { schema: SCHEMA.into(), target, rust_version: crate::RUST_VERSION.into(), wasm_bindgen_version: crate::BINDGEN_VERSION.into(), manifest_hash_scope: "Every release file except this manifest; externally pin the SHA-256 of this manifest for authenticity".into(), directories: actual.directories, files })
}
