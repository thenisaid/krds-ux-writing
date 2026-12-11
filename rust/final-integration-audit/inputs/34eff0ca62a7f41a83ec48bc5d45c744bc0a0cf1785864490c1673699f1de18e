use crate::core;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
struct Options {
    manifest: Option<PathBuf>,
    package: Option<PathBuf>,
    markdown: Option<PathBuf>,
    offline_root: Option<PathBuf>,
    packed: Option<PathBuf>,
    actual: Option<PathBuf>,
    input: Option<PathBuf>,
    wasm_pkg: Option<PathBuf>,
    output: Option<PathBuf>,
    help: bool,
}

fn options(args: &[String], root: &Path) -> Result<Options, String> {
    let mut opts = Options::default();
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        if matches!(flag.as_str(), "--help" | "-h") {
            opts.help = true;
            continue;
        }
        let slot = match flag.as_str() {
            "--manifest" => &mut opts.manifest,
            "--package" => &mut opts.package,
            "--manifest-markdown" => &mut opts.markdown,
            "--offline-root" => &mut opts.offline_root,
            "--packed-paths" | "--packed-files" => &mut opts.packed,
            "--actual-paths" | "--actual-files" => &mut opts.actual,
            "--input-json" => &mut opts.input,
            "--wasm-pkg" => &mut opts.wasm_pkg,
            "--output-dir" => &mut opts.output,
            _ => return Err(format!("Unknown option: {flag}")),
        };
        let value = args
            .next()
            .ok_or_else(|| format!("Missing value for {flag}"))?;
        *slot = Some(root.join(value));
    }
    Ok(opts)
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}
fn read_json(path: &Path) -> Result<Value, String> {
    serde_json::from_str(&read(path)?).map_err(|e| format!("{}: {e}", path.display()))
}
fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// Read an explicit artifact inventory, including the shape produced by an npm
/// dry-run recording. This adapter never starts npm or another source runtime.
pub fn read_file_list(path: &Path) -> Result<Vec<String>, String> {
    let input = read_json(path)?;
    let values = if let Some(files) = input.get("files").and_then(Value::as_array) {
        files
    } else if let Some(paths) = input.get("paths").and_then(Value::as_array) {
        paths
    } else if let Some(items) = input.as_array() {
        if items.len() == 1 && items[0].get("files").is_some() {
            items[0]["files"]
                .as_array()
                .ok_or_else(|| "Artifact inventory files must be an array".to_owned())?
        } else {
            items
        }
    } else {
        return Err("Artifact inventory must be an array or an object with files/paths".into());
    };
    values
        .iter()
        .map(|item| {
            item.as_str()
                .or_else(|| item.get("path").and_then(Value::as_str))
                .map(str::to_owned)
                .ok_or_else(|| {
                    "Every artifact inventory entry must be a path string or an object with path"
                        .into()
                })
        })
        .collect()
}

/// Match fs.readdirSync's stable name order and Dirent behavior: explicit
/// exclusions only, regular files only, no implicit node_modules exclusion and
/// no following symlinks. Public for native callers that already own a bundle.
pub fn walk_dir(root: &Path, exclude: &[PathBuf]) -> Result<Vec<String>, String> {
    fn walk(
        root: &Path,
        current: &Path,
        exclude: &[PathBuf],
        output: &mut Vec<String>,
    ) -> Result<(), String> {
        let mut entries: Vec<_> = fs::read_dir(current)
            .map_err(|e| format!("{}: {e}", current.display()))?
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        entries.sort_by(|a, b| {
            a.file_name()
                .to_string_lossy()
                .encode_utf16()
                .cmp(b.file_name().to_string_lossy().encode_utf16())
        });
        for entry in entries {
            let path = entry.path();
            if exclude.contains(&path) {
                continue;
            }
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            if kind.is_dir() {
                walk(root, &path, exclude, output)?;
            } else if kind.is_file() {
                let rel = path.strip_prefix(root).map_err(|e| e.to_string())?;
                output.push(
                    rel.components()
                        .map(|part| part.as_os_str().to_string_lossy())
                        .collect::<Vec<_>>()
                        .join("/"),
                );
            }
        }
        Ok(())
    }
    let mut output = Vec::new();
    walk(root, root, exclude, &mut output)?;
    Ok(output)
}

fn exclusions(bundle: &Value, root: &Path) -> Vec<PathBuf> {
    core::strings(&bundle["excludeDirs"])
        .into_iter()
        .map(|p| root.join(p))
        .collect()
}

fn input_options(opts: &Options) -> Result<Value, String> {
    match &opts.input {
        Some(path) => {
            let value = read_json(path)?;
            if !value.is_object() {
                return Err("--input-json must contain an options object".into());
            }
            Ok(value)
        }
        None => Ok(json!({})),
    }
}

fn offline_options(opts: &Options, root: &Path) -> Result<Value, String> {
    let mut input = input_options(opts)?;
    let offline = opts
        .offline_root
        .clone()
        .unwrap_or_else(|| root.join("offline-app"));
    if input.get("releaseFiles").is_none() {
        let manifest = read_json(
            opts.manifest
                .as_deref()
                .unwrap_or(&root.join("release-manifest.json")),
        )?;
        let bundle = &manifest["bundles"]["offlineApp"];
        if !krds_web_product::core::truthy(bundle) {
            return Ok(json!({"missingBundle": true}));
        }
        input["releaseFiles"] = bundle
            .get("releaseFiles")
            .cloned()
            .unwrap_or_else(|| json!([]));
        input["repoOnlyFiles"] = bundle
            .get("repoOnlyFiles")
            .cloned()
            .unwrap_or_else(|| json!([]));
        input["excludeDirs"] = bundle
            .get("excludeDirs")
            .cloned()
            .unwrap_or_else(|| json!([]));
    }
    input["offlineAppRoot"] = json!(path_text(&offline));
    if input.get("manifestMarkdown").is_none() {
        input["manifestMarkdown"] = json!(read(
            opts.markdown
                .as_deref()
                .unwrap_or(&offline.join("MANIFEST.md"))
        )?);
    }
    if let Some(path) = &opts.actual {
        input["actualPaths"] = json!(read_file_list(path)?);
    } else if input.get("actualPaths").is_none() {
        input["actualPaths"] = json!(walk_dir(&offline, &exclusions(&input, &offline))?);
    }
    Ok(input)
}

fn release_options(opts: &Options, root: &Path) -> Result<Value, String> {
    let mut input = input_options(opts)?;
    if input.get("manifest").is_none() {
        input["manifest"] = read_json(
            opts.manifest
                .as_deref()
                .unwrap_or(&root.join("release-manifest.json")),
        )?;
    }
    if input.get("pkg").is_none() {
        input["pkg"] = read_json(
            opts.package
                .as_deref()
                .unwrap_or(&root.join("package.json")),
        )?;
    }
    input["rootDir"] = json!(path_text(root));
    if let Some(path) = &opts.packed {
        input["packedPaths"] = json!(read_file_list(path)?);
    } else if input.get("packedPaths").is_none() && input.get("packError").is_none() {
        // An absent inventory remains a reported verification failure. Deriving
        // it from the allowlist itself would conceal absent/extra artifacts.
        input["packError"] = json!(
            "검증할 파일 목록이 없습니다. --packed-paths <JSON 파일>로 실제 산출물 목록을 전달해 주세요."
        );
    }
    let bundle = &input["manifest"]["bundles"]["offlineApp"];
    if krds_web_product::core::truthy(bundle) {
        let offline = opts
            .offline_root
            .clone()
            .unwrap_or_else(|| root.join(krds_web_product::core::text(bundle, "root")));
        if input.get("exists").is_none() {
            input["exists"] = json!(offline.exists());
        }
        if let Some(path) = &opts.actual {
            input["actualPaths"] = json!(read_file_list(path)?);
        } else if input.get("actualPaths").is_none() && input["exists"] != false {
            input["actualPaths"] = json!(walk_dir(
                &offline,
                &exclusions(&input["manifest"]["bundles"]["offlineApp"], &offline)
            )?);
        }
    }
    Ok(input)
}

fn print_verification(result: &Value, offline: bool) -> (String, String, i32) {
    let mut stdout = if offline {
        "offline-app 배포 산출물 검증 결과\n".to_owned()
    } else {
        "release-manifest 검증 결과\n".to_owned()
    };
    let divider = "─".repeat(50) + "\n";
    stdout.push_str(&divider);
    for (key, prefix) in [("okLines", "✅ "), ("violations", "❌ ")] {
        for line in core::strings(&result[key]) {
            stdout.push_str(prefix);
            stdout.push_str(&line);
            stdout.push('\n');
        }
    }
    stdout.push_str(&divider);
    let count = result["violations"].as_array().map_or(0, Vec::len);
    if count != 0 {
        stdout.push_str(&format!("실패: {count}건의 위반 사항 발견\n"));
    } else if offline {
        stdout.push_str(
            "통과: offline-app 배포 산출물 분류와 MANIFEST.md 문서가 실제 파일과 일치함\n",
        );
    } else {
        stdout.push_str(
            "통과: 모든 배포 번들이 release-manifest.json과 일치하며 forbidden 경로가 없음\n",
        );
    }
    (stdout, String::new(), i32::from(count != 0))
}

/// Assemble the final offline product from a built Rust WASM package. Only the
/// unchanged original HTML/CSS and generated bindings/loader become assets;
/// none of the reference JS linter, schema, dictionary, or app is copied.
pub fn package_offline(
    root: &Path,
    wasm_pkg: &Path,
    output: &Path,
) -> Result<(String, String, i32), String> {
    let names = ["krds_web_product.js", "krds_web_product_bg.wasm"];
    for name in names {
        if !wasm_pkg.join(name).is_file() {
            return Err(format!(
                "Missing Rust WASM artifact: {}",
                wasm_pkg.join(name).display()
            ));
        }
    }
    let bytes = fs::read(wasm_pkg.join(names[1])).map_err(|e| e.to_string())?;
    if !bytes.starts_with(b"\0asm\x01\0\0\0") {
        return Err("Invalid Rust WASM artifact: missing WebAssembly version 1 header".into());
    }
    let html = read(&root.join("offline-app/index.html"))?;
    let scripts =
        regex::Regex::new(r"(?is)<script\b[^>]*>.*?</script\s*>").map_err(|e| e.to_string())?;
    let html = scripts.replace_all(&html, "").replace("script-src 'self';", "script-src 'self' 'wasm-unsafe-eval';").replace(
        "</body>",
        "<script src=\"dist/krds_web_product.js\"></script>\n<script src=\"dist/offline-wasm-bytes.js\"></script>\n<script src=\"dist/offline-loader.js\"></script>\n</body>",
    );
    let dist = output.join("dist");
    fs::create_dir_all(&dist).map_err(|e| e.to_string())?;
    let mut stdout = String::new();
    for name in names {
        fs::copy(wasm_pkg.join(name), dist.join(name)).map_err(|e| e.to_string())?;
        stdout.push_str(&format!(
            "copied {name} -> {}/dist/{name}\n",
            output.display()
        ));
    }
    fs::write(output.join("index.html"), html).map_err(|e| e.to_string())?;
    fs::write(
        dist.join("offline-loader.js"),
        include_str!("../../host/offline-loader.js"),
    )
    .map_err(|e| e.to_string())?;
    // Loading bytes as a static asset avoids fetch entirely, retaining the
    // original connect-src 'none' and allowing the bundle to open via file://.
    fs::write(dist.join("offline-wasm-bytes.js"), format!("// Generated WebAssembly asset data; no authored product logic.\nconst KRDS_OFFLINE_WASM_BYTES = '{}';\n", STANDARD.encode(&bytes))).map_err(|e| e.to_string())?;
    let release = [
        "index.html",
        "dist/krds_web_product.js",
        "dist/krds_web_product_bg.wasm",
        "dist/offline-wasm-bytes.js",
        "dist/offline-loader.js",
    ];
    let manifest = json!({"forbidden":{"prefixes":["node_modules/", ".env", "characterization/", "tests/"]},"bundles":{"offlineApp":{"root":".","releaseFiles":release,"repoOnlyFiles":["MANIFEST.md","release-manifest.json"],"excludeDirs":[]}}});
    fs::write(
        output.join("release-manifest.json"),
        serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| e.to_string())?;
    let mut markdown = "# KRDS Rust 오프라인 앱\n\nRust WASM 및 원본 HTML/CSS로 구성한 오프라인 배포 산출물입니다.\n\n## 파일 목록\n\n| 경로 | 설명 |\n| --- | --- |\n".to_owned();
    for file in release
        .into_iter()
        .chain(["MANIFEST.md", "release-manifest.json"])
    {
        markdown.push_str(&format!("| `{file}` | 오프라인 산출물 |\n"));
    }
    fs::write(output.join("MANIFEST.md"), markdown).map_err(|e| e.to_string())?;
    stdout.push_str(&format!("Rust offline bundle: {}\n", output.display()));
    Ok((stdout, String::new(), 0))
}

/// Adapter consumed by the native service tooling front door.
pub fn run_tool(name: &str, args: &[String], root: &Path) -> Result<(String, String, i32), String> {
    let name = name
        .rsplit('/')
        .next()
        .unwrap_or(name)
        .strip_suffix(".js")
        .unwrap_or_else(|| name.rsplit('/').next().unwrap_or(name));
    let opts = options(args, root)?;
    if opts.help {
        return Ok(("Usage: krds-product-tools <build-offline-app|verify-offline-app-bundle|verify-release-manifest> [options]\nVerification: --input-json <options.json>, --manifest <file>, --package <file>, --packed-paths <inventory.json>, --actual-paths <inventory.json>, --offline-root <dir>, --manifest-markdown <file>\nPackaging: --wasm-pkg <dir>, --output-dir <dir>\n".into(), String::new(), 0));
    }
    match name {
        "build-offline-app" => package_offline(
            root,
            opts.wasm_pkg
                .as_deref()
                .unwrap_or(&root.join("rust/web-product/pkg")),
            opts.output
                .as_deref()
                .unwrap_or(&root.join("rust/web-product/offline-dist")),
        ),
        "verify-offline-app-bundle" => {
            let input = offline_options(&opts, root)?;
            if input["missingBundle"] == true {
                return Ok((
                    "❌ release-manifest.json에 bundles.offlineApp 정의가 없다.\n".into(),
                    String::new(),
                    1,
                ));
            }
            Ok(print_verification(&core::verify_offline(&input), true))
        }
        "verify-release-manifest" => Ok(print_verification(
            &core::verify_release(&release_options(&opts, root)?),
            false,
        )),
        _ => Err(format!("Unknown product tool: {name}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!(
                "krds-product-tools-{}-{}",
                std::process::id(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn file(&self, name: &str, content: &str) {
            let path = self.0.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn native_verification_uses_delivered_inventory_and_exact_ordered_messages() {
        let f = Fixture::new();
        let input = json!({"manifest":{"bundles":{"offlineApp":{"root":"offline-app","releaseFiles":["app.js"],"repoOnlyFiles":[]}}},"pkg":{"files":["app.js"]},"actualPaths":["app.js"],"packedPaths":["package.json","app.js"],"exists":true});
        f.file("input.json", &input.to_string());
        let (stdout, stderr, code) = run_tool(
            "scripts/verify-release-manifest.js",
            &["--input-json".into(), "input.json".into()],
            &f.0,
        )
        .unwrap();
        assert_eq!(code, 0);
        assert!(stderr.is_empty());
        assert_eq!(
            stdout,
            format!(
                "release-manifest 검증 결과\n{}✅ npm 번들: 2개 파일 모두 allowlist와 일치, forbidden 경로 없음.\n✅ offline-app 번들: 1개 파일 모두 release-manifest.json과 정확히 일치, forbidden 경로 없음.\n{}통과: 모든 배포 번들이 release-manifest.json과 일치하며 forbidden 경로가 없음\n",
                "─".repeat(50) + "\n",
                "─".repeat(50) + "\n"
            )
        );
        let bad = json!({"manifest":{},"pkg":{"files":["기관😀.txt"]},"packedPaths":["extra😀"]});
        f.file("input.json", &bad.to_string());
        let (stdout, _, code) = run_tool(
            "verify-release-manifest",
            &["--input-json".into(), "input.json".into()],
            &f.0,
        )
        .unwrap();
        assert_eq!(code, 1);
        assert!(stdout.contains("실패: 3건"));
        assert!(stdout.find("extra😀").unwrap() < stdout.find("기관😀.txt").unwrap());
    }

    #[test]
    fn walks_all_regular_files_with_only_explicit_exclusions() {
        let f = Fixture::new();
        f.file("a/기관😀", "x");
        f.file("node_modules/unknown", "x");
        f.file("excluded/skip", "x");
        let paths = walk_dir(&f.0, &[f.0.join("excluded")]).unwrap();
        assert_eq!(paths, ["a/기관😀", "node_modules/unknown"]);
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(f.0.join("a"), f.0.join("symlink")).unwrap();
            assert_eq!(walk_dir(&f.0, &[f.0.join("excluded")]).unwrap(), paths);
        }
    }

    #[test]
    fn inventory_boundaries_missing_inputs_and_unknown_options_are_errors() {
        let f = Fixture::new();
        f.file(
            "paths.json",
            r#"[{"files":[{"path":"기관😀"},{"path":"기관😀"}]}]"#,
        );
        assert_eq!(
            read_file_list(&f.0.join("paths.json")).unwrap(),
            ["기관😀", "기관😀"]
        );
        f.file("paths.json", "[null]");
        assert!(read_file_list(&f.0.join("paths.json")).is_err());
        assert!(run_tool("verify-release-manifest", &["--packed-paths".into()], &f.0).is_err());
        assert!(run_tool("unknown", &[], &f.0).is_err());
        assert!(
            run_tool("build-offline-app", &[], &f.0)
                .unwrap_err()
                .contains("Missing Rust WASM artifact")
        );
    }

    #[test]
    fn offline_assembly_omits_all_legacy_logic_and_verifies_its_real_file_list() {
        let f = Fixture::new();
        f.file("offline-app/index.html", "<!doctype html><html><body><textarea id=\"input-text\"></textarea><script src=\"app.js\"></script><script src=\"dist/krds-lint.js\"></script></body></html>");
        f.file(
            "pkg/krds_web_product.js",
            "export default function init(){}; export function initOffline(){};",
        );
        fs::write(f.0.join("pkg/krds_web_product_bg.wasm"), b"\0asm\x01\0\0\0").unwrap();
        package_offline(&f.0, &f.0.join("pkg"), &f.0.join("output")).unwrap();
        let html = read(&f.0.join("output/index.html")).unwrap();
        assert!(html.contains("id=\"input-text\""));
        assert!(html.contains("dist/offline-loader.js"));
        assert!(!html.contains("type=\"module\""));
        assert!(!html.contains("src=\"app.js\""));
        assert!(!html.contains("dist/krds-lint.js"));
        let (stdout, _, code) = run_tool(
            "verify-offline-app-bundle",
            &[
                "--offline-root".into(),
                "output".into(),
                "--manifest".into(),
                "output/release-manifest.json".into(),
            ],
            &f.0,
        )
        .unwrap();
        assert_eq!(code, 0, "{stdout}");
        f.file("output/unknown😀.txt", "x");
        let (stdout, _, code) = run_tool(
            "verify-offline-app-bundle",
            &[
                "--offline-root".into(),
                "output".into(),
                "--manifest".into(),
                "output/release-manifest.json".into(),
            ],
            &f.0,
        )
        .unwrap();
        assert_eq!(code, 1);
        assert!(stdout.contains("unknown😀.txt"));
    }
}
