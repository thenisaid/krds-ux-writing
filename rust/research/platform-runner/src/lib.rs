//! Deterministic native assembly. Shared Rust implementation files are copied
//! byte for byte; no original executable JS, Python or proof bindings are inputs.
#![forbid(unsafe_code)]
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    path::{Component, Path},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Vercel,
    Cloudflare,
}

impl Target {
    fn directory(self) -> &'static str {
        match self {
            Self::Vercel => "vercel",
            Self::Cloudflare => "cloudflare",
        }
    }
}

pub const SECURITY_HEADERS: [(&str, &str); 4] = [
    ("X-Frame-Options", "DENY"),
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "strict-origin-when-cross-origin"),
    (
        "Permissions-Policy",
        "geolocation=(), microphone=(), camera=()",
    ),
];

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}
fn text(path: &Path) -> Result<String, String> {
    String::from_utf8(read(path)?).map_err(|e| format!("{}: {e}", path.display()))
}
fn write(root: &Path, path: &str, bytes: &[u8]) -> Result<(), String> {
    let destination = root.join(path);
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&destination, bytes).map_err(|e| format!("{}: {e}", destination.display()))
}
fn safe_relative(value: &str) -> bool {
    !value.is_empty()
        && !value.contains('\\')
        && Path::new(value)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

fn files(root: &Path, prefix: &Path) -> Result<Vec<String>, String> {
    let mut result = Vec::new();
    let mut entries = fs::read_dir(root.join(prefix))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        let path = prefix.join(entry.file_name());
        if kind.is_symlink() {
            return Err(format!(
                "Symlink is not a self-contained input: {}",
                path.display()
            ));
        }
        if kind.is_dir() {
            result.extend(files(root, &path)?);
        } else if kind.is_file() {
            result.push(
                path.to_str()
                    .ok_or("Non-UTF8 input path")?
                    .replace('\\', "/"),
            );
        }
    }
    Ok(result)
}

fn copied(
    root: &Path,
    output: &Path,
    source: &str,
    destination: &str,
    inputs: &mut Vec<Value>,
) -> Result<(), String> {
    let bytes = read(&root.join(source))?;
    write(output, destination, &bytes)?;
    inputs.push(json!({"source": source, "destination": destination, "bytes": bytes.len(), "sha256": hash(&bytes)}));
    Ok(())
}

/// Validate the actual file list and hashes, not a manifest's claim by itself.
pub fn verify_site(site: &Path) -> Result<(Value, Vec<String>), String> {
    let manifest: Value = serde_json::from_slice(&read(&site.join("rust-assets.json"))?)
        .map_err(|e| e.to_string())?;
    if manifest["schema"] != "krds/rust-assets@1"
        || manifest["authored_product_javascript"] != 0
        || manifest["original_runtime_fallbacks"] != 0
    {
        return Err("The supplied site is not a zero-fallback Rust product bundle".into());
    }
    let declared = manifest["assets"]
        .as_array()
        .ok_or("Missing site assets list")?;
    let mut allowed = BTreeSet::from(["rust-assets.json".to_string()]);
    // rust/build.sh writes this inert GitHub Pages marker after its hashed
    // asset manifest. Account for exactly the empty marker, not arbitrary extras.
    if site.join(".nojekyll").is_file() {
        if !read(&site.join(".nojekyll"))?.is_empty() {
            return Err("GitHub Pages .nojekyll marker must be empty".into());
        }
        allowed.insert(".nojekyll".into());
    }
    for asset in declared {
        let path = asset["path"]
            .as_str()
            .filter(|p| safe_relative(p))
            .ok_or("Invalid site asset path")?;
        if !allowed.insert(path.to_string()) {
            return Err(format!("Duplicate site asset: {path}"));
        }
        let bytes = read(&site.join(path))?;
        if asset["bytes"].as_u64() != Some(bytes.len() as u64)
            || asset["sha256"].as_str() != Some(hash(&bytes).as_str())
        {
            return Err(format!("Site asset hash or length differs: {path}"));
        }
    }
    let actual: BTreeSet<_> = files(site, Path::new(""))?.into_iter().collect();
    if actual != allowed {
        return Err(format!(
            "Site file list differs from manifest: added {:?}, missing {:?}",
            actual.difference(&allowed).collect::<Vec<_>>(),
            allowed.difference(&actual).collect::<Vec<_>>()
        ));
    }
    let js: BTreeSet<String> = ["generated_javascript", "host_glue"]
        .into_iter()
        .flat_map(|key| {
            manifest[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
        })
        .collect();
    for path in &actual {
        let extension = Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        if ["cjs", "mjs", "ts", "py", "node"].contains(&extension)
            || (extension == "js" && !js.contains(path))
        {
            return Err(format!("Original executable source in site bundle: {path}"));
        }
    }
    for path in &js {
        if !actual.contains(path) {
            return Err(format!("Missing declared JavaScript glue: {path}"));
        }
        let contents = text(&site.join(path))?;
        if contents.contains("eval(") || contents.contains("new Function(") {
            return Err(format!("Dynamic code execution in site glue: {path}"));
        }
    }
    Ok((manifest, actual.into_iter().collect()))
}

fn escape_regex(text: &str) -> String {
    text.chars()
        .flat_map(|ch| {
            if ".+*?()[]{}^$|\\".contains(ch) {
                vec!['\\', ch]
            } else {
                vec![ch]
            }
        })
        .collect()
}

/// Build Output API routes name the exact static files. No catch-all targets
/// the function, so static interception is impossible at the platform boundary.
pub fn vercel_routes(site_files: &[String]) -> Vec<Value> {
    let headers: serde_json::Map<String, Value> = SECURITY_HEADERS
        .into_iter()
        .map(|(k, v)| (k.into(), json!(v)))
        .collect();
    let mut routes = vec![
        json!({"src":"^/(.*)$", "headers":headers, "continue":true}),
        json!({"src":"^/(?:krds-ux-writing/)?api/generate(?:\\.rs)?$", "dest":"/api/generate",
            "transforms":[{"type":"request.path","op":"set","args":"/api/generate"}]}),
        json!({"src":"^/(?:krds-ux-writing/?)?$", "dest":"/public/index.html"}),
    ];
    for path in site_files {
        if let Some(directory) = path.strip_suffix("/index.html") {
            routes.push(json!({"src":format!("^/(?:krds-ux-writing/)?{}/?$", escape_regex(directory)), "dest":format!("/public/{path}")}));
        }
    }
    routes.push(json!({"src":"^/(?:krds-ux-writing/)?(.*)$", "dest":"/public/$1"}));
    routes
}

fn verify_bootstrap_source(root: &Path, site: &Path) -> Result<(), String> {
    let asset = read(&root.join("rust/web/host/boot.asset"))?;
    if asset != read(&root.join("rust/web/host/boot.js"))?
        || asset != read(&site.join("wasm/boot.js"))?
    {
        return Err(
            "Compile-time bootstrap asset differs from retained host source or verified site"
                .into(),
        );
    }
    Ok(())
}

fn verify_package_bootstrap_source(root: &Path, site: &Path) -> Result<(), String> {
    if read(&root.join("rust/package/src/boot.asset"))? != read(&site.join("wasm/boot.js"))? {
        return Err("Package bootstrap asset differs from verified site".into());
    }
    Ok(())
}

pub fn assemble(target: Target, root: &Path, site: &Path, output: &Path) -> Result<Value, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let site = site.canonicalize().map_err(|e| e.to_string())?;
    if output.exists() {
        return Err(format!("Output already exists: {}", output.display()));
    }
    let (manifest, site_files) = verify_site(&site)?;
    krds_package::verify_site(&site)?;
    verify_bootstrap_source(&root, &site)?;
    if target == Target::Vercel {
        verify_package_bootstrap_source(&root, &site)?;
    }
    let parent = output
        .parent()
        .ok_or("Output must have a parent directory")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let absolute = parent
        .canonicalize()
        .map_err(|e| e.to_string())?
        .join(output.file_name().ok_or("Output name is missing")?);
    if absolute.starts_with(&site) || site.starts_with(&absolute) || root.starts_with(&absolute) {
        return Err("Output overlaps an input tree".into());
    }
    fs::create_dir(&absolute).map_err(|e| e.to_string())?;
    let mut inputs = Vec::new();
    let result = (|| -> Result<Value, String> {
        for directory in [
            "rust/domain-core/src",
            "rust/domain-core/assets",
            "rust/generation-core/src",
        ] {
            for file in files(&root, Path::new(directory))? {
                if file.ends_with(".rs") || file.ends_with(".json") {
                    copied(&root, &absolute, &file, &file, &mut inputs)?;
                } else {
                    return Err(format!("Unexpected runtime crate input: {file}"));
                }
            }
        }
        for file in [
            "rust/domain-core/Cargo.toml",
            "rust/generation-core/Cargo.toml",
            "rust/server-rs/src/js.rs",
            "rust/server-rs/src/port.rs",
            "rust/server-rs/src/shared.rs",
            "rust/server-rs/src/generation-data.json",
            "rust/api-shared-rs/src/port.rs",
            "rust/characterization/generation-data.json",
        ] {
            copied(&root, &absolute, file, file, &mut inputs)?;
        }
        let source = format!("rust/{}", target.directory());
        let mut cargo = text(&root.join(&source).join("Cargo.toml"))?;
        // Preserve each copied dependency's existing independent workspace.
        // Cargo otherwise auto-enrolls nested path dependencies in this root.
        cargo = cargo.replace("[workspace]\n", "[workspace]\nexclude = [\"rust/generation-core\", \"rust/http-host\", \"rust/domain-core\", \"rust/package\"]\n");
        cargo = cargo.replace(
            "path = \"../generation-core\"",
            "path = \"rust/generation-core\"",
        );
        if target == Target::Vercel {
            cargo = cargo.replace("path = \"../http-host\"", "path = \"rust/http-host\"");
            for file in files(&root, Path::new("rust/package/src"))? {
                if !file.ends_with(".rs") && file != "rust/package/src/boot.asset" {
                    return Err(format!("Unexpected package crate input: {file}"));
                }
                copied(&root, &absolute, &file, &file, &mut inputs)?;
            }
            for file in ["rust/package/Cargo.toml", "rust/web/host/boot.asset"] {
                copied(&root, &absolute, file, file, &mut inputs)?;
            }
            for file in files(&root, Path::new("rust/http-host/src"))? {
                if !file.ends_with(".rs") {
                    return Err(format!("Unexpected HTTP crate input: {file}"));
                }
                copied(&root, &absolute, &file, &file, &mut inputs)?;
            }
            copied(
                &root,
                &absolute,
                "rust/http-host/Cargo.toml",
                "rust/http-host/Cargo.toml",
                &mut inputs,
            )?;
            copied(
                &root,
                &absolute,
                "rust/vercel/api/generate.rs",
                "api/generate.rs",
                &mut inputs,
            )?;
        }
        write(&absolute, "Cargo.toml", cargo.as_bytes())?;
        let original_cargo = read(&root.join(&source).join("Cargo.toml"))?;
        inputs.push(json!({"source":format!("{source}/Cargo.toml"), "destination":"Cargo.toml",
            "bytes":original_cargo.len(), "sha256":hash(&original_cargo), "outputSha256":hash(cargo.as_bytes()),
            "transform":"relocate path dependencies and explicitly exclude independent workspaces"}));
        copied(
            &root,
            &absolute,
            &format!("{source}/Cargo.lock"),
            "Cargo.lock",
            &mut inputs,
        )?;
        for file in files(&root, Path::new(&format!("{source}/src")))? {
            if !file.ends_with(".rs") {
                return Err(format!("Unexpected adapter source: {file}"));
            }
            let suffix = file
                .strip_prefix(&format!("{source}/"))
                .ok_or("Adapter source path")?;
            copied(&root, &absolute, &file, suffix, &mut inputs)?;
        }
        write(
            &absolute,
            "rust-toolchain.toml",
            b"[toolchain]\nchannel = \"1.99.1\"\nprofile = \"minimal\"\n",
        )?;
        for file in &site_files {
            copied(
                &site,
                &absolute,
                file,
                &format!("public/{file}"),
                &mut inputs,
            )?;
        }
        if target == Target::Vercel {
            let routes = vercel_routes(&site_files);
            let config = json!({"$schema":"https://openapi.vercel.sh/vercel.json", "builds":[{"src":"api/generate.rs","use":"@vercel/rust@24.0.0"}], "routes":routes});
            write(
                &absolute,
                "vercel.json",
                &serde_json::to_vec_pretty(&config).map_err(|e| e.to_string())?,
            )?;
        } else {
            let configuration = text(&root.join(&source).join("wrangler.toml"))?
                .replace("directory = \"../dist/site\"", "directory = \"./public\"");
            write(&absolute, "wrangler.toml", configuration.as_bytes())?;
            let original_configuration = read(&root.join(&source).join("wrangler.toml"))?;
            inputs.push(json!({"source":format!("{source}/wrangler.toml"), "destination":"wrangler.toml",
                "bytes":original_configuration.len(), "sha256":hash(&original_configuration),
                "outputSha256":hash(configuration.as_bytes()), "transform":"relocate explicit static assets input"}));
            let mut headers = String::from("/*\n");
            for (name, value) in SECURITY_HEADERS {
                headers.push_str(&format!("  {name}: {value}\n"));
            }
            headers.push_str("\n/wasm/*.wasm\n  Content-Type: application/wasm\n");
            write(&absolute, "public/_headers", headers.as_bytes())?;
        }
        inputs.sort_by(|a, b| a["destination"].as_str().cmp(&b["destination"].as_str()));
        let report = json!({
            "schema":"krds/platform-source@1", "platform":target.directory(), "rustToolchain":"1.99.1",
            "siteManifestSha256":hash(&read(&site.join("rust-assets.json"))?),
            "siteFiles":site_files.len(), "generatedJavascript":manifest["generated_javascript"],
            "hostGlue":manifest["host_glue"], "originalRuntimeFallbacks":0, "inputs":inputs,
        });
        write(
            &absolute,
            "platform-inputs.json",
            &serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?,
        )?;
        Ok(report)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&absolute);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("build/tests")
                .join(format!(
                    "{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn site(&self) -> PathBuf {
            let site = self.0.join("site");
            fs::create_dir_all(&site).unwrap();
            let content = "서울😀시".as_bytes();
            fs::write(site.join("index.html"), content).unwrap();
            let manifest = json!({"schema":"krds/rust-assets@1","authored_product_javascript":0,"original_runtime_fallbacks":0,"generated_javascript":[],"host_glue":[],"assets":[{"path":"index.html","bytes":content.len(),"sha256":hash(content)}]});
            fs::write(
                site.join("rust-assets.json"),
                serde_json::to_vec(&manifest).unwrap(),
            )
            .unwrap();
            site
        }
        fn product_site(&self) -> PathBuf {
            let source = self.0.join("content");
            let binding = self.0.join("binding");
            let site = self.0.join("product");
            fs::create_dir_all(&source).unwrap();
            fs::create_dir_all(&binding).unwrap();
            fs::write(source.join("_config.yml"), "exclude: []\n").unwrap();
            fs::write(
                source.join("index.html"),
                "<html><head></head><body>서울😀시</body></html>",
            )
            .unwrap();
            fs::write(
                binding.join("krds_web.js"),
                "export default async function init() {}\n",
            )
            .unwrap();
            fs::write(binding.join("krds_web_bg.wasm"), b"\0asm\x01\0\0\0").unwrap();
            krds_package::build(&source, &binding, &site, false).unwrap();
            site
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn assembled_sources_embed_bootstrap_as_data_and_keep_runtime_inventory() {
        let f = Fixture::new();
        let site = f.product_site();
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        for target in [Target::Vercel, Target::Cloudflare] {
            let output = f.0.join(target.directory());
            assemble(target, &root, &site, &output).unwrap();
            let javascript: Vec<_> = files(&output, Path::new(""))
                .unwrap()
                .into_iter()
                .filter(|file| {
                    matches!(
                        Path::new(file).extension().and_then(|part| part.to_str()),
                        Some("js" | "mjs" | "cjs")
                    )
                })
                .collect();
            assert_eq!(
                javascript,
                ["public/wasm/boot.js", "public/wasm/krds_web.js"]
            );
            assert_eq!(
                read(&output.join("public/wasm/boot.js")).unwrap(),
                read(&root.join("rust/web/host/boot.js")).unwrap()
            );
            assert!(!output.join("rust/web/host/boot.js").exists());
            if target == Target::Vercel {
                assert_eq!(
                    read(&output.join("rust/web/host/boot.asset")).unwrap(),
                    read(&root.join("rust/web/host/boot.js")).unwrap()
                );
                for file in files(&root, Path::new("rust/package/src")).unwrap() {
                    assert_eq!(
                        read(&output.join(&file)).unwrap(),
                        read(&root.join(&file)).unwrap()
                    );
                }
            }
        }
    }

    #[test]
    fn bootstrap_source_drift_stops_assembly_before_output_is_created() {
        let f = Fixture::new();
        let site = f.product_site();
        let root = f.0.join("source");
        let host = root.join("rust/web/host");
        fs::create_dir_all(&host).unwrap();
        let bootstrap = read(&site.join("wasm/boot.js")).unwrap();
        for (asset, retained) in [
            (b"changed".as_slice(), bootstrap.as_slice()),
            (bootstrap.as_slice(), b"changed".as_slice()),
            (b"changed".as_slice(), b"changed".as_slice()),
        ] {
            fs::write(host.join("boot.asset"), asset).unwrap();
            fs::write(host.join("boot.js"), retained).unwrap();
            for target in [Target::Vercel, Target::Cloudflare] {
                let output = f.0.join(target.directory());
                assert!(
                    assemble(target, &root, &site, &output)
                        .unwrap_err()
                        .contains("Compile-time bootstrap asset differs")
                );
                assert!(!output.exists());
            }
        }
    }

    #[test]
    fn contained_package_bootstrap_must_match_the_verified_product() {
        let f = Fixture::new();
        let site = f.product_site();
        let root = f.0.join("source");
        let package = root.join("rust/package/src");
        fs::create_dir_all(&package).unwrap();
        let asset = package.join("boot.asset");
        let verified = read(&site.join("wasm/boot.js")).unwrap();
        fs::write(&asset, &verified).unwrap();
        assert!(verify_package_bootstrap_source(&root, &site).is_ok());
        fs::write(&asset, b"changed bootstrap").unwrap();
        assert!(
            verify_package_bootstrap_source(&root, &site)
                .unwrap_err()
                .contains("Package bootstrap asset differs")
        );
        fs::remove_file(&asset).unwrap();
        assert!(verify_package_bootstrap_source(&root, &site).is_err());
        fs::write(&asset, &verified).unwrap();
        fs::write(site.join("wasm/boot.js"), b"changed product").unwrap();
        assert!(verify_package_bootstrap_source(&root, &site).is_err());
    }

    #[test]
    fn manifest_checks_real_korean_bytes_and_rejects_changed_or_unknown_files() {
        let f = Fixture::new();
        let site = f.site();
        assert!(verify_site(&site).is_ok());
        fs::write(site.join("index.html"), "서울시").unwrap();
        assert!(verify_site(&site).unwrap_err().contains("hash or length"));
        fs::write(site.join("index.html"), "서울😀시").unwrap();
        fs::write(site.join("unknown😀.js"), "legacy()").unwrap();
        assert!(verify_site(&site).unwrap_err().contains("file list"));
    }

    #[test]
    fn only_the_empty_post_manifest_github_pages_marker_is_accepted() {
        let f = Fixture::new();
        let site = f.site();
        fs::write(site.join(".nojekyll"), b"").unwrap();
        assert!(verify_site(&site).is_ok());
        fs::write(site.join(".nojekyll"), b"unexpected").unwrap();
        assert!(verify_site(&site).unwrap_err().contains("must be empty"));
    }

    #[test]
    fn declared_business_javascript_cannot_be_accepted_as_an_asset() {
        let f = Fixture::new();
        let site = f.site();
        let mut manifest: Value =
            serde_json::from_slice(&fs::read(site.join("rust-assets.json")).unwrap()).unwrap();
        let content = b"legacy()";
        fs::write(site.join("app.js"), content).unwrap();
        manifest["assets"]
            .as_array_mut()
            .unwrap()
            .push(json!({"path":"app.js","bytes":content.len(),"sha256":hash(content)}));
        fs::write(
            site.join("rust-assets.json"),
            serde_json::to_vec(&manifest).unwrap(),
        )
        .unwrap();
        assert!(
            verify_site(&site)
                .unwrap_err()
                .contains("Original executable source")
        );
    }

    #[test]
    fn traversal_and_duplicate_manifest_paths_are_rejected() {
        let f = Fixture::new();
        let site = f.site();
        let mut manifest: Value =
            serde_json::from_slice(&fs::read(site.join("rust-assets.json")).unwrap()).unwrap();
        manifest["assets"][0]["path"] = json!("../index.html");
        fs::write(
            site.join("rust-assets.json"),
            serde_json::to_vec(&manifest).unwrap(),
        )
        .unwrap();
        assert!(
            verify_site(&site)
                .unwrap_err()
                .contains("Invalid site asset path")
        );
        assert!(!safe_relative("a\\b"));
        assert!(!safe_relative("/root"));
    }

    #[test]
    fn platform_routes_keep_function_and_static_destinations_separate() {
        let routes = vercel_routes(&[
            "index.html".into(),
            "generator/index.html".into(),
            "principles/structure/index.html".into(),
            "wasm/krds_web_bg.wasm".into(),
        ]);
        assert_eq!(routes[1]["dest"], "/api/generate");
        assert_eq!(routes[1]["transforms"][0]["args"], "/api/generate");
        assert!(
            routes
                .iter()
                .any(|r| r["dest"] == "/public/generator/index.html")
        );
        assert!(
            routes
                .iter()
                .any(|r| r["dest"] == "/public/principles/structure/index.html")
        );
        assert_eq!(
            routes
                .iter()
                .filter(|r| r["dest"] == "/api/generate")
                .count(),
            1
        );
        assert_eq!(routes.last().unwrap()["dest"], "/public/$1");
    }
}
