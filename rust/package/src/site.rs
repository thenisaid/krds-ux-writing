//! Validate a product directory before a native listener can expose it.
use lol_html::{RewriteStrSettings, element, rewrite_str};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{cell::Cell, collections::BTreeSet, path::Path, rc::Rc};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteManifest {
    schema: String,
    authored_product_javascript: usize,
    original_runtime_fallbacks: usize,
    pages: usize,
    generated_javascript: Vec<String>,
    host_glue: Vec<String>,
    assets: Vec<SiteAsset>,
    #[serde(rename = "excluded")]
    _excluded: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteAsset {
    path: String,
    bytes: u64,
    sha256: String,
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn safe_path(path: &str) -> bool {
    !path.contains(['\\', ':', '\0'])
        && path
            .split('/')
            .all(|part| !part.is_empty() && !matches!(part, "." | ".."))
}

fn inventory(root: &Path) -> Result<BTreeSet<String>, String> {
    let mut pending = vec![root.to_owned()];
    let mut files = BTreeSet::new();
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory).map_err(|error| error.to_string())? {
            let entry = entry.map_err(|error| error.to_string())?;
            let path = entry.path();
            let relative = path
                .strip_prefix(root)
                .map_err(|error| error.to_string())?
                .to_str()
                .ok_or("Non-UTF8 site path")?
                .replace(std::path::MAIN_SEPARATOR, "/");
            if !safe_path(&relative) {
                return Err(format!("Invalid site asset path: {relative}"));
            }
            let kind = entry.file_type().map_err(|error| error.to_string())?;
            if kind.is_dir() {
                pending.push(path);
            } else if kind.is_file() {
                files.insert(relative);
            } else {
                return Err(format!("Site asset is not a regular file: {relative}"));
            }
        }
    }
    Ok(files)
}

fn markup(bytes: &[u8], path: &str, page: bool) -> Result<(), String> {
    let text = std::str::from_utf8(bytes).map_err(|error| format!("{path}: {error}"))?;
    let depth = Path::new(path)
        .parent()
        .map_or(0, |parent| parent.components().count());
    let loader = format!("{}wasm/boot.js", "../".repeat(depth));
    let scripts = Rc::new(Cell::new(0));
    let count = scripts.clone();
    rewrite_str(
        text,
        RewriteStrSettings {
            element_content_handlers: vec![
                element!("script", move |el| {
                    let kind = el
                        .get_attribute("type")
                        .unwrap_or_default()
                        .trim()
                        .to_ascii_lowercase();
                    if ["application/json", "application/ld+json"].contains(&kind.as_str()) {
                        if el.get_attribute("src").is_some() {
                            return Err("Inert JSON script has a source URL".into());
                        }
                    } else if page
                        && kind == "module"
                        && el.get_attribute("src").as_deref() == Some(loader.as_str())
                        && el.get_attribute("data-krds-wasm").is_some()
                        && el.get_attribute("blocking").as_deref() == Some("render")
                    {
                        count.set(count.get() + 1);
                    } else {
                        return Err("Executable script is not the Rust bootstrap".into());
                    }
                    Ok(())
                }),
                element!("*", |el| {
                    for attribute in el.attributes().iter() {
                        let name = attribute.name().to_ascii_lowercase();
                        let value = attribute.value().trim().to_ascii_lowercase();
                        if name.starts_with("on")
                            || name == "srcdoc"
                            || value.starts_with("javascript:")
                            || value.starts_with("data:text/html")
                        {
                            return Err(format!("Executable inline attribute: {name}").into());
                        }
                    }
                    Ok(())
                }),
            ],
            ..RewriteStrSettings::default()
        },
    )
    .map_err(|error| format!("{path}: {error}"))?;
    if page && scripts.get() != 1 {
        return Err(format!("{path}: expected exactly one Rust bootstrap"));
    }
    Ok(())
}

/// Check the emitted site's complete file inventory and hashes, and its runtime
/// entry points. The release audit separately reproduces wasm-bindgen output.
pub fn verify_site(root: &Path) -> Result<(), String> {
    let manifest_path = root.join("rust-assets.json");
    if !std::fs::symlink_metadata(&manifest_path)
        .is_ok_and(|metadata| metadata.file_type().is_file())
    {
        return Err(format!(
            "{}: missing regular Rust asset manifest",
            root.display()
        ));
    }
    let manifest: SiteManifest = serde_json::from_slice(&read(&manifest_path)?)
        .map_err(|error| format!("{}: {error}", manifest_path.display()))?;
    if manifest.schema != "krds/rust-assets@1"
        || manifest.authored_product_javascript != 0
        || manifest.original_runtime_fallbacks != 0
        || manifest.generated_javascript != ["wasm/krds_web.js"]
        || manifest.host_glue != ["wasm/boot.js"]
    {
        return Err("The supplied site is not a zero-fallback Rust product bundle".into());
    }
    let actual = inventory(root)?;
    let mut allowed = BTreeSet::from(["rust-assets.json".to_owned()]);
    if actual.contains(".nojekyll") {
        if !read(&root.join(".nojekyll"))?.is_empty() {
            return Err("GitHub Pages .nojekyll marker must be empty".into());
        }
        allowed.insert(".nojekyll".into());
    }
    let mut pages = 0;
    for asset in manifest.assets {
        if !safe_path(&asset.path) || !allowed.insert(asset.path.clone()) {
            return Err(format!(
                "Invalid or duplicate site asset path: {}",
                asset.path
            ));
        }
        if !actual.contains(&asset.path) {
            return Err(format!("Missing site asset: {}", asset.path));
        }
        let bytes = read(&root.join(&asset.path))?;
        if asset.bytes != bytes.len() as u64
            || asset.sha256 != format!("{:x}", Sha256::digest(&bytes))
        {
            return Err(format!("Site asset hash or length differs: {}", asset.path));
        }
        match asset.path.as_str() {
            "wasm/boot.js" if bytes == include_bytes!("../../web/host/boot.js") => {}
            "wasm/boot.js" => return Err("Rust bootstrap bytes differ".into()),
            "wasm/krds_web.js" => {
                std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
            }
            "wasm/krds_web_bg.wasm" if bytes.starts_with(b"\0asm\x01\0\0\0") => {}
            "wasm/krds_web_bg.wasm" => return Err("Invalid Rust WebAssembly header".into()),
            path if super::retained(path) => {
                let extension = Path::new(path).extension().and_then(|part| part.to_str());
                if extension == Some("html") {
                    markup(&bytes, path, true)?;
                    pages += 1;
                } else if extension == Some("svg") {
                    markup(&bytes, path, false)?;
                }
            }
            path => return Err(format!("Original executable source in site bundle: {path}")),
        }
    }
    for required in [
        "index.html",
        "wasm/boot.js",
        "wasm/krds_web.js",
        "wasm/krds_web_bg.wasm",
    ] {
        if !allowed.contains(required) {
            return Err(format!("Missing required Rust site asset: {required}"));
        }
    }
    if pages != manifest.pages {
        return Err("Site page count differs from manifest".into());
    }
    if actual != allowed {
        return Err("Site file list differs from manifest".into());
    }
    Ok(())
}
