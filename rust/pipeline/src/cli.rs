use crate::{
    Result, app, bootstrap, bytes, checks, coverage, defaults, desktop, files, platform, products,
    proofs, reference, runner::Runner, stage, upstream,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub const USAGE: &str = concat!(
    "krds-pipeline <command> --out <new output directory> [--source <workspace>] [--tool-bin <pinned tools>]\n",
    "reference-tests: --out optional; default is a fresh private directory\n",
    "upstream: unchanged upstream controls, source-bound callbacks, real deadlines and native CLI installation; --out rust/pipeline/evidence/<new directory>\n",
    "checks: --profile core|platform [--crates <explicit comma-separated subset>]\ngates: sequential isolated immutable proofs\n",
    "proof-plan: audit the frozen 33-slot/6239-case inventory and actual-host custody without executing gates\n",
    "checks|gates|stage: [--source-view <new disjoint source path>] for original absolute fixture guards\n",
    "app-lift: --source-view <new original absolute path>; ephemeral Linux only, actual anchored Rust site and pinned automated lift\n",
    "original-coverage: --source-view <new original absolute path>; independent actual-Linux original-only coverage diagnostic\n",
    "release|site|offline|stage: build the actual shared products or private source view\n",
    "platform: --zig <native Zig 0.15.2> [--host-vercel]\nplatform-audit: --source <existing private assembled workspace>\ndesktop: --platform macos|windows\n",
    "default-platforms: --zig <native Zig 0.15.2>; actual root provider entry builds\ndefault-native: actual root build and empty-PATH native launches\n",
    "default-bootstrap: --node <absolute pinned Node 22.23.5>; isolated shipped Linux ELF, private pinned tools and complete Vercel runtime\n",
    "linux-byte-paths: --release-root <pipeline release outputs>\n",
    "container: --release-root <pipeline release outputs> --fixtures <rust directory>\n",
    "native-runtime|inside-container: --release <payload> --fixtures <recorded data> --anchor <external digest>\n",
    "archive: --input <directory> --output <new tar.gz> (no --out)\n",
    "hash: --input <file> (no --out)\nverify-hash: --input <file> --sha256 <expected digest> (no --out)"
);

pub fn options(args: &[String]) -> Result<BTreeMap<String, String>> {
    let mut result = BTreeMap::new();
    let mut index = 0;
    while index < args.len() {
        let name = &args[index];
        if !name.starts_with("--") {
            return Err(format!("expected option, found {name}"));
        }
        let value = if name == "--host-vercel" {
            "true".into()
        } else {
            index += 1;
            args.get(index)
                .filter(|v| !v.starts_with("--"))
                .ok_or_else(|| format!("missing value for {name}"))?
                .clone()
        };
        if result.insert(name.clone(), value).is_some() {
            return Err(format!("duplicate option {name}"));
        }
        index += 1;
    }
    Ok(result)
}

fn required(options: &BTreeMap<String, String>, name: &str) -> Result<PathBuf> {
    options
        .get(name)
        .map(PathBuf::from)
        .ok_or_else(|| format!("required option {name}"))
}

pub fn run(args: &[String]) -> Result<Value> {
    if args == ["--help"] || args.is_empty() {
        return Ok(json!({"usage":USAGE}));
    }
    if args == ["--version"] {
        return Ok(json!({"krds-pipeline":env!("CARGO_PKG_VERSION")}));
    }
    if args == ["macos-display-snapshot"] {
        return crate::macos_display::snapshot();
    }
    let command = args[0].as_str();
    let options = options(&args[1..])?;
    let specific: &[&str] = match command {
        "checks" => &["--profile", "--source-view", "--crates"],
        "gates" | "stage" | "app-lift" | "original-coverage" => &["--source-view"],
        "reference-tests" | "release" | "site" | "offline" | "platform-audit" | "proof-plan"
        | "default-native" | "upstream" => &[],
        "default-platforms" => &["--zig"],
        "default-bootstrap" => &["--node"],
        "platform" => &["--zig", "--host-vercel"],
        "desktop" => &["--platform"],
        "container" => &["--release-root", "--fixtures"],
        "linux-byte-paths" => &["--release-root"],
        "inside-container" => &["--release", "--fixtures", "--anchor"],
        "native-runtime" => &["--release", "--fixtures", "--anchor"],
        "archive" => &["--input", "--output"],
        "hash" => &["--input"],
        "verify-hash" => &["--input", "--sha256"],
        _ => return Err(format!("unknown command {command}\n{USAGE}")),
    };
    for name in options.keys() {
        if !["--source", "--out", "--tool-bin"].contains(&name.as_str())
            && !specific.contains(&name.as_str())
        {
            return Err(format!("unknown option {name} for {command}"));
        }
    }
    if command == "archive" {
        return files::archive(
            &required(&options, "--input")?,
            &required(&options, "--output")?,
        );
    }
    if command == "hash" || command == "verify-hash" {
        let input = required(&options, "--input")?;
        let bytes = files::read(&input)?;
        let digest = files::hash(&bytes);
        if command == "verify-hash" && options.get("--sha256") != Some(&digest) {
            return Err("SHA-256 differs from independently pinned value".into());
        }
        return Ok(json!({"input":input,"bytes":bytes.len(),"sha256":digest,"passed":true}));
    }
    let source = options
        .get("--source")
        .map(PathBuf::from)
        .unwrap_or(std::env::current_dir().map_err(|e| e.to_string())?);
    let source = std::fs::canonicalize(source).map_err(|e| e.to_string())?;
    let out = if command == "reference-tests" && !options.contains_key("--out") {
        fresh_reference_output(&source)?
    } else {
        required(&options, "--out")?
    };
    let mut runner = Runner::new(&out, options.get("--tool-bin").map(PathBuf::from))?;
    crate::upstream_source::materialize(&source, &runner.out)?;
    match command {
        "proof-plan" => {
            let original = proofs::observe_original(&source);
            files::json(
                &runner.out.join("original-proof-inventory.json"),
                &json!({
                    "inventory":original.as_ref().ok(),"error":original.as_ref().err()
                }),
            )?;
            let plan = original.and_then(|original| proofs::prepare_plan(&source, &original));
            let report = json!({"schema":"krds/pipeline-proof-plan@1","qualification":false,
                "gate_processes_started":0,"plan":plan.as_ref().ok(),"error":plan.as_ref().err()});
            files::json(&runner.out.join("proof-plan.json"), &report)?;
            plan.map(|_| report)
        }
        "app-lift" => app::run(&source, &required(&options, "--source-view")?, &mut runner),
        "original-coverage" => {
            coverage::run(&source, &required(&options, "--source-view")?, &mut runner)
        }
        "native-runtime" => products::native_runtime(
            &required(&options, "--release")?,
            &required(&options, "--fixtures")?,
            &required(&options, "--anchor")?,
            &mut runner,
        ),
        "linux-byte-paths" => {
            bytes::run(&source, &required(&options, "--release-root")?, &mut runner)
        }
        "checks" => {
            let view = stage::prepare(
                &source,
                &mut runner,
                options.get("--source-view").map(Path::new),
            )?;
            let result = checks::run_selected(
                &view.root,
                options.get("--profile").map_or("core", String::as_str),
                options.get("--crates").map(String::as_str),
                &mut runner,
            );
            view.retain()?;
            result
        }
        "gates" => checks::gates_at(
            &source,
            &mut runner,
            options.get("--source-view").map(Path::new),
        ),
        "stage" => {
            let view = stage::prepare(
                &source,
                &mut runner,
                options.get("--source-view").map(Path::new),
            )?;
            let execution_view = view.root.clone();
            let private = view.retain()?;
            Ok(json!({"workspace":private,"execution_view":execution_view,
                "report":runner.out.join("staging.json"),"passed":true}))
        }
        "reference-tests" => reference::run(&source, &mut runner),
        "upstream" => upstream::run(&source, &mut runner),
        "platform-audit" => {
            let audit = platform::audit(&source, &mut runner)?;
            Ok(json!({"passed":true,"audit":audit}))
        }
        "container" => products::container(
            &required(&options, "--release-root")?,
            &required(&options, "--fixtures")?,
            &mut runner,
        ),
        "inside-container" => products::inside_container(
            &required(&options, "--release")?,
            &required(&options, "--fixtures")?,
            &required(&options, "--anchor")?,
            &mut runner,
        ),
        _ => {
            let private = stage::run(&source, &mut runner)?;
            match command {
                "default-native" => defaults::native(&private, &mut runner),
                "default-bootstrap" => {
                    bootstrap::run(&private, &required(&options, "--node")?, &mut runner)
                }
                "default-platforms" => {
                    defaults::platforms(&private, &required(&options, "--zig")?, &mut runner)
                }
                "release" => products::release(&private, &mut runner),
                "site" => products::site(&private, &mut runner),
                "offline" => {
                    Ok(json!({"offline":products::offline(&private,&mut runner)?,"passed":true}))
                }
                "platform" => platform::run(
                    &private,
                    &required(&options, "--zig")?,
                    options.contains_key("--host-vercel"),
                    &mut runner,
                ),
                "desktop" => desktop::run(
                    &private,
                    options
                        .get("--platform")
                        .ok_or("required option --platform")?,
                    &mut runner,
                ),
                _ => Err(format!("unsupported command {command}")),
            }
        }
    }
}

pub fn fresh_reference_output(root: &Path) -> Result<PathBuf> {
    static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let sequence = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    Ok(root
        .join("rust/pipeline/target/reference-tests")
        .join(format!("{time}-{}-{sequence}", std::process::id())))
}
