//! Preserve content assets and replace executable page scripts with one Rust
//! WebAssembly entry point. Original programs are not package inputs.
#![forbid(unsafe_code)]

use lol_html::{RewriteStrSettings, element, html_content::ContentType, rewrite_str};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

mod site;
pub use site::verify_site;

// Embed bootstrap data without adding executable JavaScript to standalone
// server source bundles. Source assembly checks the retained host source bytes.
const BOOTSTRAP: &[u8] = include_bytes!("../../web/host/boot.asset");

fn wasm_csp(value: &str) -> String {
    let mut directives = Vec::new();
    let mut script = false;
    for directive in value
        .split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
    {
        let mut fields = directive.split_whitespace().collect::<Vec<_>>();
        if fields.first() == Some(&"script-src") {
            script = true;
            if !fields.contains(&"'wasm-unsafe-eval'") {
                fields.push("'wasm-unsafe-eval'");
            }
        }
        directives.push(fields.join(" "));
    }
    if !script {
        directives.push("script-src 'self' 'wasm-unsafe-eval'".into());
    }
    format!("{};", directives.join("; "))
}

pub fn rewrite_page(html: &str, relative: &Path) -> Result<String, String> {
    let depth = relative
        .parent()
        .map_or(0, |path| path.components().count());
    let loader = format!("{}wasm/boot.js", "../".repeat(depth));
    let tag = format!(
        "\n<script type=\"module\" src=\"{loader}\" data-krds-wasm blocking=\"render\"></script>\n"
    );
    rewrite_str(
        html,
        RewriteStrSettings {
            element_content_handlers: vec![
                element!("script", |element| {
                    let kind = element
                        .get_attribute("type")
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    if !["application/json", "application/ld+json"].contains(&kind.trim()) {
                        element.remove();
                    }
                    Ok(())
                }),
                element!("*", |element| {
                    let names = element
                        .attributes()
                        .iter()
                        .map(|attribute| attribute.name())
                        .collect::<Vec<_>>();
                    for name in names {
                        if name.to_ascii_lowercase().starts_with("on") {
                            element.remove_attribute(&name);
                        }
                    }
                    Ok(())
                }),
                element!("meta[http-equiv]", |element| {
                    if element
                        .get_attribute("http-equiv")
                        .is_some_and(|name| name.eq_ignore_ascii_case("content-security-policy"))
                    {
                        let csp = element.get_attribute("content").unwrap_or_default();
                        element.set_attribute("content", &wasm_csp(&csp))?;
                    }
                    Ok(())
                }),
                element!("head", move |element| {
                    element.append(&tag, ContentType::Html);
                    Ok(())
                }),
            ],
            ..RewriteStrSettings::default()
        },
    )
    .map_err(|error| error.to_string())
}

#[derive(Serialize)]
pub struct Asset {
    pub path: String,
    pub bytes: usize,
    pub sha256: String,
}

#[derive(Serialize)]
pub struct Manifest {
    pub schema: &'static str,
    pub authored_product_javascript: usize,
    pub original_runtime_fallbacks: usize,
    pub pages: usize,
    pub generated_javascript: Vec<String>,
    pub host_glue: Vec<String>,
    pub assets: Vec<Asset>,
    pub excluded: Vec<String>,
}

fn retained(name: &str) -> bool {
    let path = Path::new(name);
    if matches!(
        name,
        "package.json" | "package-lock.json" | "wrangler.toml" | "vercel.json"
    ) {
        return false;
    }
    if ["LICENSE", "NOTICE", "VERSION", "_headers", "_redirects"].contains(&name) {
        return true;
    }
    matches!(
        path.extension().and_then(|extension| extension.to_str()),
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

fn skipped_directory(name: &str) -> bool {
    name.starts_with('.')
        || [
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
        .contains(&name)
}

fn files(
    root: &Path,
    path: &Path,
    excludes: &[String],
    result: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let mut entries = std::fs::read_dir(path)
        .map_err(|error| error.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let full = entry.path();
        let relative = full.strip_prefix(root).map_err(|error| error.to_string())?;
        let relative_text = relative.to_string_lossy().replace('\\', "/");
        if excludes.iter().any(|excluded| {
            relative_text == excluded.trim_end_matches('/')
                || relative_text.starts_with(&format!("{}/", excluded.trim_end_matches('/')))
        }) {
            continue;
        }
        let kind = entry.file_type().map_err(|error| error.to_string())?;
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            if !skipped_directory(&entry.file_name().to_string_lossy()) {
                files(root, &full, excludes, result)?;
            }
        } else if kind.is_file() && !entry.file_name().to_string_lossy().starts_with('.') {
            result.push(relative.to_owned());
        }
    }
    Ok(())
}

fn asset(root: &Path, relative: &Path) -> Result<Asset, String> {
    let bytes = std::fs::read(root.join(relative)).map_err(|error| error.to_string())?;
    Ok(Asset {
        path: relative.to_string_lossy().replace('\\', "/"),
        bytes: bytes.len(),
        sha256: format!("{:x}", Sha256::digest(&bytes)),
    })
}

pub fn build(source: &Path, wasm: &Path, out: &Path, internal: bool) -> Result<Manifest, String> {
    let source = std::fs::canonicalize(source).map_err(|error| error.to_string())?;
    if out.exists() {
        return Err(format!("output already exists: {}", out.display()));
    }
    let excludes = std::fs::read_to_string(source.join("_config.yml"))
        .map_err(|error| error.to_string())?
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- ").map(str::to_owned))
        .filter(|path| {
            !internal || !["ontology-query.html", "term-graph.html"].contains(&path.as_str())
        })
        .collect::<Vec<_>>();
    let mut paths = Vec::new();
    files(&source, &source, &excludes, &mut paths)?;
    std::fs::create_dir_all(out.join("wasm")).map_err(|error| error.to_string())?;
    let mut manifest = Manifest {
        schema: "krds/rust-assets@1",
        authored_product_javascript: 0,
        original_runtime_fallbacks: 0,
        pages: 0,
        generated_javascript: vec!["wasm/krds_web.js".into()],
        host_glue: vec!["wasm/boot.js".into()],
        assets: Vec::new(),
        excluded: excludes,
    };
    for path in paths {
        let name = path.to_string_lossy().replace('\\', "/");
        if !retained(&name) {
            manifest.excluded.push(name);
            continue;
        }
        let target = out.join(&path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        if path
            .extension()
            .is_some_and(|extension| extension == "html")
        {
            let text =
                std::fs::read_to_string(source.join(&path)).map_err(|error| error.to_string())?;
            std::fs::write(&target, rewrite_page(&text, &path)?)
                .map_err(|error| error.to_string())?;
            manifest.pages += 1;
        } else {
            std::fs::copy(source.join(&path), &target).map_err(|error| error.to_string())?;
        }
        manifest.assets.push(asset(out, &path)?);
    }
    for name in ["krds_web.js", "krds_web_bg.wasm"] {
        std::fs::copy(wasm.join(name), out.join("wasm").join(name))
            .map_err(|error| error.to_string())?;
        manifest
            .assets
            .push(asset(out, &Path::new("wasm").join(name))?);
    }
    std::fs::write(out.join("wasm/boot.js"), BOOTSTRAP).map_err(|error| error.to_string())?;
    manifest.assets.push(asset(out, Path::new("wasm/boot.js"))?);
    std::fs::write(out.join(".nojekyll"), []).map_err(|error| error.to_string())?;
    std::fs::write(
        out.join("rust-assets.json"),
        serde_json::to_vec_pretty(&manifest).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;
    verify_site(out)?;
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_retains_content_data_and_csp_network_boundary() {
        let original = "<html lang='ko'><head><meta http-equiv='Content-Security-Policy' content=\"default-src 'self'; script-src 'self'; connect-src 'none';\"><style>.x { color: red }</style><script>window.oldBusinessLogic()</script></head><body><button onclick='old()'>한국어 😀</button><script type='application/ld+json'>{\"name\":\"한국어\"}</script></body></html>";
        let output = rewrite_page(original, Path::new("principles/core-info/index.html"))
            .expect("valid HTML");
        assert!(output.contains("../../wasm/boot.js"));
        assert!(output.contains("connect-src 'none'"));
        assert!(output.contains("'wasm-unsafe-eval'"));
        assert!(output.contains("<style>.x { color: red }</style>"));
        assert!(output.contains("{\"name\":\"한국어\"}"));
        assert!(output.contains("한국어 😀</button>"));
        assert!(!output.contains("oldBusinessLogic"));
        assert!(!output.contains("onclick"));
    }
}
