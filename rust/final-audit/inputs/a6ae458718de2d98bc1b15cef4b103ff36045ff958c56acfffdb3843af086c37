use crate::{
    Result,
    manifest::{self, Manifest, Role},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use lol_html::{RewriteStrSettings, element, rewrite_str};
use serde::Serialize;
use serde_json::Value;
use std::{cell::RefCell, collections::BTreeSet, path::Path, rc::Rc};

#[derive(Debug, Serialize)]
pub struct ExecutableFile {
    pub path: String,
    pub role: Role,
    pub bytes: u64,
    pub sha256: String,
    pub reason: String,
}
#[derive(Debug, Serialize)]
pub struct WasmEvidence {
    pub path: String,
    pub code_functions: u32,
    pub exports: Vec<String>,
    pub bytes: usize,
    pub sha256: String,
}
#[derive(Debug, Serialize)]
pub struct BindingEvidence {
    pub raw_path: String,
    pub javascript: String,
    pub wasm: String,
    pub mode: String,
    pub generator: String,
    pub reproduced_js_sha256: String,
    pub reproduced_wasm_sha256: String,
    pub emitted_files: Vec<String>,
    pub declared_snippet_groups: usize,
}
#[derive(Debug, Serialize)]
pub struct HtmlEvidence {
    pub path: String,
    pub executable_scripts: Vec<String>,
    pub inert_scripts: usize,
    pub csp: Vec<String>,
}
#[derive(Debug, Serialize)]
pub struct Report {
    pub schema: String,
    pub passed: bool,
    pub manifest_sha256: String,
    pub target: String,
    pub files: usize,
    pub total_bytes: u64,
    pub executable_files: Vec<ExecutableFile>,
    pub wasm: Vec<WasmEvidence>,
    pub bindings: Vec<BindingEvidence>,
    pub html: Vec<HtmlEvidence>,
    pub offline_static_bytes_sha256: Option<String>,
    pub violations: Vec<String>,
}

pub fn host_adapters() -> [(&'static str, &'static [u8]); 5] {
    [
        (
            "site/wasm/boot.js",
            include_bytes!("../../web/host/boot.js"),
        ),
        (
            "offline/dist/offline-loader.js",
            include_bytes!("../../web-product/host/offline-loader.js"),
        ),
        (
            "extension/page-hook.js",
            include_bytes!("../../extension/host/page-hook.js"),
        ),
        (
            "extension/content-loader.js",
            include_bytes!("../../extension/host/content-loader.js"),
        ),
        (
            "extension/popup-loader.js",
            include_bytes!("../../extension/host/popup-loader.js"),
        ),
    ]
}

#[derive(Debug, Default, Clone)]
pub struct HtmlInspection {
    pub scripts: Vec<(String, String)>,
    pub inert_scripts: usize,
    pub csp: Vec<String>,
    pub head: bool,
    pub violations: Vec<String>,
}
pub fn inspect_html(text: &str) -> Result<HtmlInspection> {
    let state = Rc::new(RefCell::new(HtmlInspection::default()));
    let script = state.clone();
    let attrs = state.clone();
    let csp = state.clone();
    let head = state.clone();
    rewrite_str(
        text,
        RewriteStrSettings {
            element_content_handlers: vec![
                element!("script", move |el| {
                    let mut data = script.borrow_mut();
                    let kind = el
                        .get_attribute("type")
                        .unwrap_or_default()
                        .trim()
                        .to_ascii_lowercase();
                    if ["application/json", "application/ld+json"].contains(&kind.as_str()) {
                        data.inert_scripts += 1;
                        if el.get_attribute("src").is_some() {
                            data.violations
                                .push("inert JSON script has a source URL".into());
                        }
                    } else {
                        data.scripts
                            .push((el.get_attribute("src").unwrap_or_default(), kind));
                    }
                    Ok(())
                }),
                element!("*", move |el| {
                    for attr in el.attributes().iter() {
                        let name = attr.name().to_ascii_lowercase();
                        let value = attr.value().trim().to_ascii_lowercase();
                        if name.starts_with("on") {
                            attrs
                                .borrow_mut()
                                .violations
                                .push(format!("inline event handler {name}"));
                        }
                        if name == "srcdoc"
                            || value.starts_with("javascript:")
                            || value.starts_with("data:text/html")
                        {
                            attrs
                                .borrow_mut()
                                .violations
                                .push(format!("executable inline URL/attribute {name}"));
                        }
                    }
                    Ok(())
                }),
                element!("meta[http-equiv]", move |el| {
                    if el
                        .get_attribute("http-equiv")
                        .is_some_and(|s| s.eq_ignore_ascii_case("content-security-policy"))
                    {
                        csp.borrow_mut()
                            .csp
                            .push(el.get_attribute("content").unwrap_or_default());
                    }
                    Ok(())
                }),
                element!("head", move |_| {
                    head.borrow_mut().head = true;
                    Ok(())
                }),
            ],
            ..RewriteStrSettings::default()
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(state.borrow().clone())
}

fn directives(csp: &str) -> Vec<Vec<String>> {
    csp.split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.split_whitespace().map(str::to_owned).collect())
        .collect()
}
fn expected_wasm_csp(original: &str) -> Vec<Vec<String>> {
    let mut parts = directives(original);
    let mut found = false;
    for directive in &mut parts {
        if directive.first().is_some_and(|s| s == "script-src") {
            found = true;
            if !directive.iter().any(|s| s == "'wasm-unsafe-eval'") {
                directive.push("'wasm-unsafe-eval'".into());
            }
        }
    }
    if !found {
        parts.push(vec![
            "script-src".into(),
            "'self'".into(),
            "'wasm-unsafe-eval'".into(),
        ]);
    }
    parts
}

fn validate_wasm(root: &Path, relative: &str) -> Result<WasmEvidence> {
    let bytes = manifest::read(&root.join(relative))?;
    wasmparser::Validator::new()
        .validate_all(&bytes)
        .map_err(|e| format!("{relative}: invalid WASM: {e}"))?;
    let mut exports = Vec::new();
    let mut code = 0;
    for item in wasmparser::Parser::new(0).parse_all(&bytes) {
        match item.map_err(|e| e.to_string())? {
            wasmparser::Payload::CodeSectionStart { count, .. } => code = count,
            wasmparser::Payload::ExportSection(section) => {
                for entry in section {
                    exports.push(entry.map_err(|e| e.to_string())?.name.into());
                }
            }
            _ => {}
        }
    }
    if code == 0 {
        return Err(format!("{relative}: WASM has no computed functions"));
    }
    Ok(WasmEvidence {
        path: relative.into(),
        code_functions: code,
        exports,
        bytes: bytes.len(),
        sha256: manifest::hash(bytes),
    })
}

fn binding(
    root: &Path,
    label: &str,
    stem: &str,
    package: &str,
    offline: bool,
) -> Result<BindingEvidence> {
    // These obsolete bindgen environment flags change the library's defaults.
    // Report their presence instead of mutating global process environment.
    if [
        "WASM_BINDGEN_ANYREF",
        "WASM_BINDGEN_EXTERNREF",
        "WASM_BINDGEN_MULTI_VALUE",
    ]
    .iter()
    .any(|key| std::env::var_os(key).is_some())
    {
        return Err(
            "unset WASM_BINDGEN_ANYREF/EXTERNREF/MULTI_VALUE for the pinned default binding audit"
                .into(),
        );
    }
    let raw_path = format!("audit-inputs/{label}.wasm");
    let mut generator = wasm_bindgen_cli_support::Bindgen::new();
    generator
        .input_path(root.join(&raw_path))
        .out_name(stem)
        .typescript(false)
        // The CLI's default is false; Bindgen::new() defaults to true.
        .omit_default_module_path(false);
    if offline {
        generator
            .no_modules(true)
            .map_err(|e| e.to_string())?
            .no_modules_global("krdsOfflineWasm")
            .map_err(|e| e.to_string())?;
    } else {
        generator.web(true).map_err(|e| e.to_string())?;
    }
    let mut output = generator
        .generate_output()
        .map_err(|e| format!("{label} binding generation: {e}"))?;
    // Bindgen records crate snippet groups with empty vectors. They produce no
    // JS. Audit the files actually emitted, so real snippets, local modules,
    // npm metadata, TypeScript and separate start scripts are still rejected.
    let declared_snippet_groups = output.snippets().len();
    let temporary = tempfile::Builder::new()
        .prefix("krds-binding-audit-")
        .tempdir()
        .map_err(|e| e.to_string())?;
    output.emit(temporary.path()).map_err(|e| e.to_string())?;
    let emitted = manifest::tree(temporary.path())?;
    let emitted_files = emitted.files.keys().cloned().collect::<Vec<_>>();
    if !emitted.directories.is_empty()
        || emitted_files != vec![format!("{stem}.js"), format!("{stem}_bg.wasm")]
    {
        return Err(format!(
            "{label}: generator emitted unexpected files or authored snippets/modules: {emitted_files:?}"
        ));
    }
    let javascript = format!("{package}/{stem}.js");
    let wasm = format!("{package}/{stem}_bg.wasm");
    let js_bytes = manifest::read(&temporary.path().join(format!("{stem}.js")))?;
    let wasm_bytes = manifest::read(&temporary.path().join(format!("{stem}_bg.wasm")))?;
    if js_bytes != manifest::read(&root.join(&javascript))? {
        return Err(format!(
            "{javascript}: differs from native wasm-bindgen 0.2.130 recomputation"
        ));
    }
    if wasm_bytes != manifest::read(&root.join(&wasm))? {
        return Err(format!(
            "{wasm}: differs from native wasm-bindgen 0.2.130 recomputation"
        ));
    }
    Ok(BindingEvidence {
        raw_path,
        javascript,
        wasm,
        mode: if offline {
            "no-modules; global krdsOfflineWasm".into()
        } else {
            "web".into()
        },
        generator: "wasm-bindgen-cli-support =0.2.130 (native Rust)".into(),
        reproduced_js_sha256: manifest::hash(js_bytes),
        reproduced_wasm_sha256: manifest::hash(wasm_bytes),
        emitted_files,
        declared_snippet_groups,
    })
}

fn native_magic(path: &Path, target: &str) -> Result<()> {
    let bytes = manifest::read(path)?;
    let u32le = |offset: usize| {
        bytes
            .get(offset..offset + 4)
            .and_then(|p| <[u8; 4]>::try_from(p).ok())
            .map(u32::from_le_bytes)
    };
    let u16le = |offset: usize| {
        bytes
            .get(offset..offset + 2)
            .and_then(|p| <[u8; 2]>::try_from(p).ok())
            .map(u16::from_le_bytes)
    };
    let arch = target.split('-').next().unwrap_or("");
    let valid = ["aarch64", "x86_64"].contains(&arch)
        && bytes.len() >= 256
        && if target.contains("apple-darwin") {
            bytes.starts_with(b"\xcf\xfa\xed\xfe")
                && u32le(4)
                    == Some(match arch {
                        "aarch64" => 0x0100_000c,
                        "x86_64" => 0x0100_0007,
                        _ => 0,
                    })
                && u32le(12) == Some(2) // MH_EXECUTE; not a dylib or object file.
        } else if target.contains("windows") {
            let offset = u32le(60).map(|n| n as usize).unwrap_or(usize::MAX);
            bytes.starts_with(b"MZ")
                && offset < bytes.len().saturating_sub(24)
                && bytes.get(offset..offset + 4) == Some(b"PE\0\0")
                && u16le(offset + 4)
                    == Some(match arch {
                        "aarch64" => 0xaa64,
                        "x86_64" => 0x8664,
                        _ => 0,
                    })
        } else {
            bytes.starts_with(b"\x7fELF\x02\x01")
                && u16le(18)
                    == Some(match arch {
                        "aarch64" => 183,
                        "x86_64" => 62,
                        _ => 0,
                    })
                && [Some(2), Some(3)].contains(&u16le(16)) // ELF executable or PIE.
        };
    if !valid {
        return Err(format!(
            "{}: not a native executable for {target}",
            path.display()
        ));
    }
    Ok(())
}

fn component_manifests(root: &Path, actual: &manifest::Tree) -> Result<()> {
    let site: Value = serde_json::from_slice(&manifest::read(&root.join("site/rust-assets.json"))?)
        .map_err(|e| e.to_string())?;
    if site["schema"] != "krds/rust-assets@1" {
        return Err("unknown site asset schema".into());
    }
    let assets = site["assets"].as_array().ok_or("site asset list missing")?;
    let mut paths = BTreeSet::new();
    for asset in assets {
        let path = asset["path"].as_str().ok_or("site asset path missing")?;
        if !manifest::safe_path(path) || !paths.insert(path.to_owned()) {
            return Err("unsafe or duplicated site component path".into());
        }
        let state = actual
            .files
            .get(&format!("site/{path}"))
            .ok_or_else(|| format!("missing site asset {path}"))?;
        if asset["bytes"].as_u64() != Some(state.bytes)
            || asset["sha256"].as_str() != Some(state.sha256.as_str())
        {
            return Err(format!("site component manifest differs for {path}"));
        }
    }
    let expected = actual
        .files
        .keys()
        .filter_map(|p| p.strip_prefix("site/"))
        .filter(|p| !["rust-assets.json", ".nojekyll"].contains(p))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    if paths != expected {
        return Err(
            "site component manifest does not enumerate exactly the actual site files".into(),
        );
    }
    let offline: Value = serde_json::from_slice(&manifest::read(
        &root.join("offline/release-manifest.json"),
    )?)
    .map_err(|e| e.to_string())?;
    let bundle = &offline["bundles"]["offlineApp"];
    if bundle["root"] != "." {
        return Err("offline component root must be '.'".into());
    }
    let mut declared = BTreeSet::new();
    for key in ["releaseFiles", "repoOnlyFiles"] {
        for path in bundle[key]
            .as_array()
            .ok_or("offline component file list missing")?
        {
            let path = path
                .as_str()
                .ok_or("offline component path must be string")?;
            if !manifest::safe_path(path) || !declared.insert(path.to_owned()) {
                return Err("unsafe or duplicated offline component path".into());
            }
        }
    }
    let expected = actual
        .files
        .keys()
        .filter_map(|p| p.strip_prefix("offline/"))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    if declared != expected {
        return Err(
            "offline component manifest does not enumerate exactly the actual offline files".into(),
        );
    }
    let extension = manifest::read(&root.join("extension/manifest.json"))?;
    if extension != include_bytes!("../../extension/manifest.json") {
        return Err("MV3 manifest differs from the settled Rust extension contract".into());
    }
    Ok(())
}

pub fn run(root: &Path, expected_manifest_sha256: Option<&str>) -> Result<Report> {
    let bytes = manifest::read(&root.join(manifest::MANIFEST_NAME))?;
    let declared: Manifest =
        serde_json::from_slice(&bytes).map_err(|e| format!("release manifest: {e}"))?;
    let mut report = Report {
        schema: "krds/native-release-audit@1".into(),
        passed: false,
        manifest_sha256: manifest::hash(&bytes),
        target: declared.target.clone(),
        files: 0,
        total_bytes: 0,
        executable_files: Vec::new(),
        wasm: Vec::new(),
        bindings: Vec::new(),
        html: Vec::new(),
        offline_static_bytes_sha256: None,
        violations: Vec::new(),
    };
    if expected_manifest_sha256.is_some_and(|expected| expected != report.manifest_sha256) {
        report
            .violations
            .push("release manifest differs from the externally pinned SHA-256".into());
    }
    if declared.schema != manifest::SCHEMA
        || declared.rust_version != crate::RUST_VERSION
        || declared.wasm_bindgen_version != crate::BINDGEN_VERSION
    {
        report
            .violations
            .push("release schema or pinned tool versions differ".into());
    }
    let actual = match manifest::tree(root) {
        Ok(tree) => tree,
        Err(e) => {
            report.violations.push(e);
            return Ok(report);
        }
    };
    report.files = actual.files.len();
    report.total_bytes = actual.files.values().map(|f| f.bytes).sum();
    let mut listed = BTreeSet::new();
    for file in &declared.files {
        if !manifest::safe_path(&file.path)
            || manifest::forbidden(&file.path).is_some()
            || file.path == manifest::MANIFEST_NAME
            || !listed.insert(file.path.clone())
        {
            report.violations.push(format!(
                "unsafe, forbidden, self-listed or duplicated manifest path: {:?}",
                file.path
            ));
            continue;
        }
        match manifest::classification(&file.path) {
            Ok((role, reason)) if role == file.role && reason == file.reason => {}
            _ => report.violations.push(format!(
                "spoofed or unrecognized role/reason for {}",
                file.path
            )),
        }
        match actual.files.get(&file.path) {
            Some(state)
                if state.bytes == file.bytes
                    && state.sha256 == file.sha256
                    && state.mode == file.mode => {}
            Some(_) => report
                .violations
                .push(format!("bytes/hash/mode differ: {}", file.path)),
            None => report
                .violations
                .push(format!("missing listed file: {}", file.path)),
        }
        #[cfg(unix)]
        if file.mode
            != if file.role == Role::NativeExecutable {
                0o755
            } else {
                0o644
            }
        {
            report
                .violations
                .push(format!("invalid executable/permission mode: {}", file.path));
        }
        if matches!(
            file.role,
            Role::GeneratedBinding
                | Role::HostAdapter
                | Role::StaticWasmBytes
                | Role::NativeExecutable
        ) {
            report.executable_files.push(ExecutableFile {
                path: file.path.clone(),
                role: file.role.clone(),
                bytes: file.bytes,
                sha256: file.sha256.clone(),
                reason: file.reason.clone(),
            });
        }
    }
    let expected = actual
        .files
        .keys()
        .filter(|p| p.as_str() != manifest::MANIFEST_NAME)
        .cloned()
        .collect::<BTreeSet<_>>();
    if expected != listed {
        report.violations.push(format!(
            "unlisted extra/missing files: extra {:?}; missing {:?}",
            expected.difference(&listed).collect::<Vec<_>>(),
            listed.difference(&expected).collect::<Vec<_>>()
        ));
    }
    if declared.directories != actual.directories
        || declared
            .directories
            .iter()
            .any(|p| !manifest::safe_path(p) || manifest::forbidden(p).is_some())
    {
        report
            .violations
            .push("manifest directory enumeration differs or contains forbidden paths".into());
    }
    for relative in ["site", "offline", "extension", "audit-inputs"] {
        if !actual.directories.iter().any(|p| p == relative) {
            report
                .violations
                .push(format!("missing component directory: {relative}"));
        }
    }
    for name in manifest::NATIVE_NAMES {
        if let Err(e) = native_magic(&root.join(name), &declared.target) {
            report.violations.push(e);
        }
    }
    for (name, data) in host_adapters() {
        match manifest::read(&root.join(name)) {
            Ok(actual) if actual == data => {}
            _ => report
                .violations
                .push(format!("reviewed host adapter bytes differ: {name}")),
        }
    }
    for size in [16, 48, 128] {
        let path = format!("extension/icons/icon{size}.png");
        let expected = krds_extension::icons::create_png(size)?;
        if !manifest::read(&root.join(&path)).is_ok_and(|bytes| bytes == expected) {
            report.violations.push(format!(
                "{path}: differs from actual Rust procedural icon computation"
            ));
        }
    }
    for (label, stem, package, offline) in [
        ("web", "krds_web", "site/wasm", false),
        ("offline", "krds_web_product", "offline/dist", true),
        ("extension", "krds_extension", "extension/pkg", false),
    ] {
        for path in [
            format!("audit-inputs/{label}.wasm"),
            format!("{package}/{stem}_bg.wasm"),
        ] {
            match validate_wasm(root, &path) {
                Ok(evidence) => report.wasm.push(evidence),
                Err(e) => report.violations.push(e),
            }
        }
        match binding(root, label, stem, package, offline) {
            Ok(evidence) => report.bindings.push(evidence),
            Err(e) => report.violations.push(e),
        }
    }
    for (path, exports) in [
        ("site/wasm/krds_web_bg.wasm", &["start"][..]),
        ("offline/dist/krds_web_product_bg.wasm", &["init"][..]),
        (
            "extension/pkg/krds_extension_bg.wasm",
            &["init_content", "init_popup", "init_page_hook"][..],
        ),
    ] {
        if let Some(module) = report.wasm.iter().find(|w| w.path == path) {
            for export in exports {
                if !module.exports.iter().any(|name| name == export) {
                    report
                        .violations
                        .push(format!("{path}: missing actual product export {export}"));
                }
            }
        }
    }
    let prefix = "// Generated WebAssembly asset data; no authored product logic.\nconst KRDS_OFFLINE_WASM_BYTES = '";
    let suffix = "';\n";
    let static_check = || -> Result<String> {
        let bytes = manifest::read(&root.join("offline/dist/offline-wasm-bytes.js"))?;
        let text = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
        let data = text
            .strip_prefix(prefix)
            .and_then(|s| s.strip_suffix(suffix))
            .ok_or("offline static bytes must contain exactly the one reviewed constant")?;
        let decoded = STANDARD.decode(data).map_err(|e| e.to_string())?;
        if STANDARD.encode(&decoded) != data
            || decoded != manifest::read(&root.join("offline/dist/krds_web_product_bg.wasm"))?
        {
            return Err("offline static byte data differs from the actual WASM".into());
        }
        Ok(manifest::hash(decoded))
    };
    match static_check() {
        Ok(hash) => report.offline_static_bytes_sha256 = Some(hash),
        Err(e) => report.violations.push(e),
    }
    if let Err(e) = component_manifests(root, &actual) {
        report.violations.push(e);
    }
    let info: Value = serde_json::from_slice(&manifest::read(&root.join("build-info.json"))?)
        .map_err(|e| format!("build provenance: {e}"))?;
    if info["schema"] != "krds/native-release-build@1"
        || info["target"] != declared.target
        || info["sources_before"]
            .as_object()
            .is_none_or(|sources| sources.is_empty())
        || info["changed_inputs"]
            .as_array()
            .is_none_or(|changes| !changes.is_empty())
        || info["sources_before"] != info["sources_after"]
    {
        report.violations.push(
            "source/build provenance differs, omitted hashes, or inputs changed during build"
                .into(),
        );
    }
    let original_csp = info["original_csp"].as_object();
    for (path, state) in &actual.files {
        if path.ends_with(".html") || path.ends_with(".svg") {
            let inspect = || -> Result<HtmlInspection> {
                let data = manifest::read(&root.join(path))?;
                inspect_html(std::str::from_utf8(&data).map_err(|e| e.to_string())?)
            };
            match inspect() {
                Ok(html) => {
                    for e in &html.violations {
                        report.violations.push(format!("{path}: {e}"));
                    }
                    let scripts = if path.starts_with("site/") && path.ends_with(".html") {
                        let relative = Path::new(path.strip_prefix("site/").unwrap_or(path));
                        let depth = relative.parent().map_or(0, |p| p.components().count());
                        if html.head {
                            vec![(
                                format!("{}wasm/boot.js", "../".repeat(depth)),
                                "module".into(),
                            )]
                        } else {
                            Vec::new()
                        }
                    } else if path == "offline/index.html" {
                        vec![
                            ("dist/krds_web_product.js".into(), String::new()),
                            ("dist/offline-wasm-bytes.js".into(), String::new()),
                            ("dist/offline-loader.js".into(), String::new()),
                        ]
                    } else if path == "extension/popup.html" {
                        vec![("popup-loader.js".into(), "module".into())]
                    } else {
                        Vec::new()
                    };
                    if html.scripts != scripts {
                        report.violations.push(format!("{path}: executable script entries/order differ from the native package contract: {:?}", html.scripts));
                    }
                    for csp in &html.csp {
                        if directives(csp)
                            .iter()
                            .flatten()
                            .any(|token| token == "'unsafe-eval'")
                        {
                            report
                                .violations
                                .push(format!("{path}: broad unsafe-eval permission"));
                        }
                        if !scripts.is_empty()
                            && !directives(csp)
                                .iter()
                                .flatten()
                                .any(|token| token == "'wasm-unsafe-eval'")
                        {
                            report.violations.push(format!(
                                "{path}: missing essential wasm-unsafe-eval permission"
                            ));
                        }
                    }
                    if path == "offline/index.html"
                        && (html.csp.len() != 1
                            || html.csp.iter().any(|c| {
                                directives(c)
                                    .into_iter()
                                    .filter(|d| d.first().is_some_and(|name| name == "connect-src"))
                                    .collect::<Vec<_>>()
                                    != vec![vec!["connect-src".to_owned(), "'none'".to_owned()]]
                            }))
                    {
                        report
                            .violations
                            .push("offline connect-src 'none' is missing or broadened".into());
                    }
                    if path.starts_with("site/") && path.ends_with(".html") {
                        match original_csp.and_then(|o| o.get(path)).and_then(Value::as_array) {
                            Some(original) if original.len() == html.csp.len() && original.iter().zip(&html.csp).all(|(old, current)| old.as_str().is_some_and(|old| expected_wasm_csp(old) == directives(current))) => {}
                            _ => report.violations.push(format!("{path}: original network CSP directives were changed or provenance is missing")),
                        }
                    }
                    report.html.push(HtmlEvidence {
                        path: path.clone(),
                        executable_scripts: html.scripts.into_iter().map(|p| p.0).collect(),
                        inert_scripts: html.inert_scripts,
                        csp: html.csp,
                    });
                }
                Err(e) => report.violations.push(format!("{path}: {e}")),
            }
        }
        if let Some(original) = info["content_inputs"].get(path) {
            if !path.ends_with(".html")
                && original["sha256"].as_str() != Some(state.sha256.as_str())
            {
                report
                    .violations
                    .push(format!("original static content bytes changed: {path}"));
            }
        } else if path.starts_with("site/")
            && !path.starts_with("site/wasm/")
            && !["site/.nojekyll", "site/rust-assets.json"].contains(&path.as_str())
        {
            report.violations.push(format!(
                "site content has no original input provenance: {path}"
            ));
        }
    }
    report.passed = report.violations.is_empty();
    Ok(report)
}
