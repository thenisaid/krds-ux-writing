//! Native default build orchestration and verified product selection.
#![forbid(unsafe_code)]
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    ffi::{OsStr, OsString},
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub mod bootstrap;
mod storage;
mod tools;
pub type Result<T> = std::result::Result<T, String>;

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn document(path: &Path) -> Result<Value> {
    serde_json::from_slice(&read(path)?).map_err(|e| format!("{}: {e}", path.display()))
}

/// External CLIs do not all accept Windows verbatim paths. Preserve raw UTF-16.
#[cfg(any(windows, test))]
fn windows_cli_units(units: &[u16]) -> Vec<u16> {
    if !units.starts_with(&[92, 92, 63, 92]) {
        return units.to_owned();
    }
    let suffix = &units[4..];
    let ascii_lower = |unit: u16| {
        if (65..=90).contains(&unit) {
            unit + 32
        } else {
            unit
        }
    };
    if suffix.len() >= 4
        && suffix[..3]
            .iter()
            .copied()
            .map(ascii_lower)
            .eq([117, 110, 99])
        && suffix[3] == 92
    {
        [&[92, 92][..], &suffix[4..]].concat()
    } else if suffix.len() >= 3
        && ((65..=90).contains(&suffix[0]) || (97..=122).contains(&suffix[0]))
        && suffix[1..3] == [58, 92]
    {
        suffix.to_owned()
    } else {
        // Volume/device/global namespaces are not drive or UNC prefixes.
        units.to_owned()
    }
}

#[cfg(windows)]
fn external_path(path: &Path) -> OsString {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    let units = path.as_os_str().encode_wide().collect::<Vec<_>>();
    OsString::from_wide(&windows_cli_units(&units))
}
#[cfg(not(windows))]
fn external_path(path: &Path) -> OsString {
    path.as_os_str().to_owned()
}

struct Options {
    command: String,
    platform: String,
    root: PathBuf,
    node: Option<PathBuf>,
    zig: Option<PathBuf>,
}

fn options(args: &[OsString]) -> Result<Options> {
    let command = args
        .first()
        .and_then(|a| a.to_str())
        .ok_or("Missing command")?;
    let (platform, mut index) = match command {
        "build" | "check-tools" | "plan" => (
            args.get(1)
                .and_then(|a| a.to_str())
                .ok_or("Expected native, vercel, or cloudflare")?,
            2,
        ),
        "start" | "preview" => ("native", 1),
        _ => return Err(format!("Unknown command {command}")),
    };
    if !["native", "vercel", "cloudflare"].contains(&platform) {
        return Err(format!("Unknown platform {platform}"));
    }
    let mut root = None;
    let mut node = None;
    let mut zig = None;
    while index < args.len() {
        let name = args[index].to_str().ok_or("Invalid option")?;
        let value = args
            .get(index + 1)
            .ok_or_else(|| format!("Missing value for {name}"))?;
        let field = match name {
            "--source" => &mut root,
            "--node" if platform != "native" => &mut node,
            "--zig" if platform == "vercel" => &mut zig,
            _ => return Err(format!("Unknown option {name}")),
        };
        if field.replace(PathBuf::from(value)).is_some() {
            return Err(format!("Duplicate option {name}"));
        }
        index += 2;
    }
    let root = fs::canonicalize(root.unwrap_or_else(|| ".".into())).map_err(|e| e.to_string())?;
    if !root.join("rust/default-build/Cargo.toml").is_file() {
        return Err("Source is not the KRDS workspace".into());
    }
    Ok(Options {
        command: command.into(),
        platform: platform.into(),
        root,
        node,
        zig,
    })
}

pub fn run(args: &[OsString]) -> Result<i32> {
    if args.is_empty() || args == [OsString::from("--help")] {
        println!(
            "krds-default-build build|check-tools|plan <native|vercel|cloudflare> [--source ROOT] [--node PATH] [--zig PATH]\nkrds-default-build start|preview [--source ROOT]\nBuilds use fresh owned runs; start/preview require a successfully selected native release."
        );
        return Ok(0);
    }
    let options = options(args)?;
    match options.command.as_str() {
        "start" | "preview" => launch(&options),
        "check-tools" => {
            println!(
                "{}",
                serde_json::to_string_pretty(&tools::check(
                    &options.root,
                    &options.platform,
                    options.node.as_deref(),
                    options.zig.as_deref()
                )?)
                .map_err(|e| e.to_string())?
            );
            Ok(0)
        }
        "plan" => {
            println!(
                "{}",
                json!({
                    "platform":options.platform,
                    "source":external_path(&options.root).to_string_lossy(),
                    "output": match options.platform.as_str() {
                        "native" => "rust/build/default-native/runs/<fresh>/product, selected by immutable JSON records",
                        "vercel" => "rust/default-build/.vercel/output",
                        _ => "rust/build/default-cloudflare/project",
                    },
                    "tools":"rust/default-build/README.md",
                    "accountCalls":0,
                    "productionVercel":options.platform == "vercel",
                })
            );
            Ok(0)
        }
        _ => build(&options),
    }
}

fn execute(command: &mut Command, label: &str) -> Result<()> {
    eprintln!("Building Rust product: {label}");
    let status = command
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("{label}: {e}"))?;
    if !status.success() {
        return Err(format!(
            "{label} failed: {status}; previous selection was retained"
        ));
    }
    Ok(())
}

fn cargo(root: &Path, args: Vec<OsString>, label: &str) -> Result<()> {
    execute(&mut tools::command(OsStr::new("cargo"), &args, root), label)
}

fn site(root: &Path, run: &Path) -> Result<PathBuf> {
    let target = run.join("cargo-target");
    cargo(
        root,
        vec![
            "+1.99.1".into(),
            "build".into(),
            "--locked".into(),
            "--release".into(),
            "--lib".into(),
            "--manifest-path".into(),
            external_path(&root.join("rust/web/Cargo.toml")),
            "--target".into(),
            "wasm32-unknown-unknown".into(),
            "--target-dir".into(),
            external_path(&target),
        ],
        "locked integrated website WASM",
    )?;
    let pkg = run.join("wasm-pkg");
    let args = vec![
        external_path(&target.join("wasm32-unknown-unknown/release/krds_web.wasm")),
        "--target".into(),
        "web".into(),
        "--out-name".into(),
        "krds_web".into(),
        "--out-dir".into(),
        external_path(&pkg),
        "--no-typescript".into(),
    ];
    execute(
        &mut tools::command(OsStr::new("wasm-bindgen"), &args, root),
        "pinned website bindings",
    )?;
    let site = run.join("site");
    krds_package::build(root, &pkg, &site, false)?;
    krds_package::verify_site(&site)?;
    Ok(site)
}

fn build(options: &Options) -> Result<i32> {
    let root = &options.root;
    let tools = tools::check(
        root,
        &options.platform,
        options.node.as_deref(),
        options.zig.as_deref(),
    )?;
    let store = storage::Store::open(root, &options.platform)?;
    let run = store.fresh_run()?;
    fs::write(
        run.join("tools.json"),
        serde_json::to_vec_pretty(&tools).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let receipt = if options.platform == "native" {
        let product = run.join("product");
        cargo(
            root,
            vec![
                "+1.99.1".into(),
                "run".into(),
                "--locked".into(),
                "--release".into(),
                "--manifest-path".into(),
                external_path(&root.join("rust/release/Cargo.toml")),
                "--".into(),
                "build".into(),
                "--source".into(),
                external_path(root),
                "--out".into(),
                external_path(&product),
            ],
            "audited native release",
        )?;
        if document(&product.join("release-manifest.json"))?["schema"] != "krds/native-release@1"
            || !product.join(executable("krds-server")).is_file()
            || !product.join(executable("krds-preview")).is_file()
        {
            return Err("Native release is incomplete; no selection was promoted".into());
        }
        store.native(root, &product)?
    } else {
        let site = site(root, &run)?;
        let project = run.join("project");
        let target = if options.platform == "vercel" {
            krds_platform_assembly::Target::Vercel
        } else {
            krds_platform_assembly::Target::Cloudflare
        };
        krds_platform_assembly::assemble(target, root, &site, &project)?;
        let site_hash = hash(&read(&site.join("rust-assets.json"))?);
        if options.platform == "vercel" {
            let output = run.join("vercel-output");
            let node = tools::node(root, options.node.as_deref())?;
            let zig = tools::zig(root, options.zig.as_deref())?;
            let args = vec![
                external_path(&root.join("rust/research/platform-runner/build-vercel.mjs")),
                external_path(&project),
                external_path(&output),
            ];
            let mut command = tools::command(&external_path(&node), &args, root);
            command.env("KRDS_ZIG_BINARY", external_path(&zig));
            execute(
                &mut command,
                "official production Vercel executable and Build Output API",
            )?;
            let payload = output.join(".vercel/output");
            verify_vercel(&payload, &output)?;
            store.publish(
                root,
                &payload,
                &root.join("rust/default-build/.vercel/output"),
                site_hash,
            )?
        } else {
            let lock = hash(&read(&project.join("Cargo.lock"))?);
            let mut command = tools::command(
                OsStr::new("worker-build"),
                &["--release".into(), "--locked".into()],
                &project,
            );
            command.env(
                "CARGO_TARGET_DIR",
                external_path(&run.join("cloudflare-target")),
            );
            execute(&mut command, "official Cloudflare worker-build")?;
            if hash(&read(&project.join("Cargo.lock"))?) != lock {
                return Err("worker-build changed the locked source project".into());
            }
            verify_cloudflare(&project, &site)?;
            store.publish(root, &project, &store.base.join("project"), site_hash)?
        }
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&receipt).map_err(|e| e.to_string())?
    );
    Ok(0)
}

fn verify_vercel(payload: &Path, output: &Path) -> Result<()> {
    krds_package::verify_site(&payload.join("static/public"))?;
    let config = document(&payload.join("config.json"))?;
    let function = document(&payload.join("functions/api/generate.func/.vc-config.json"))?;
    let info = document(&output.join("build-info.json"))?;
    let bytes = read(&payload.join("functions/api/generate.func/executable"))?;
    let routes = config["routes"].as_array().ok_or("Missing Vercel routes")?;
    let has_headers = routes.iter().any(|route| {
        krds_platform_assembly::SECURITY_HEADERS
            .iter()
            .all(|(name, value)| route["headers"][*name] == *value)
    });
    if config["version"] != 3
        || !config["routes"].is_array()
        || !has_headers
        || !routes.iter().any(|route| route["dest"] == "/api/generate")
        || config["overrides"]["public/wasm/krds_web_bg.wasm"]["contentType"] != "application/wasm"
        || function["runtime"] != "executable"
        || function["handler"] != "executable"
        || function["runtimeLanguage"] != "rust"
        || function["architecture"] != "x86_64"
        || function["supportsResponseStreaming"] != true
        || info["deployable"] != true
        || info["sha256"] != hash(&bytes)
        || bytes.len() < 20
        || !bytes.starts_with(b"\x7fELF")
        || bytes[4] != 2
        || bytes[5] != 1
        || bytes[18..20] != [62, 0]
    {
        return Err("Vercel output is not the official production x86-64 Rust executable".into());
    }
    let functions = storage::tree(&payload.join("functions"))?;
    if functions
        .keys()
        .filter(|name| !functions[*name].directory)
        .cloned()
        .collect::<Vec<_>>()
        != [
            "api/generate.func/.vc-config.json",
            "api/generate.func/executable",
        ]
    {
        return Err("Unexpected Vercel function payload".into());
    }
    Ok(())
}

fn verify_cloudflare(project: &Path, site: &Path) -> Result<()> {
    krds_package::verify_site(site)?;
    let mut expected = storage::tree(site)?;
    let mut headers = "/*\n".to_owned();
    for (name, value) in krds_platform_assembly::SECURITY_HEADERS {
        headers.push_str(&format!("  {name}: {value}\n"));
    }
    headers.push_str("\n/wasm/*.wasm\n  Content-Type: application/wasm\n");
    expected.insert(
        "_headers".into(),
        storage::Entry {
            directory: false,
            bytes: headers.len() as u64,
            sha256: hash(headers.as_bytes()),
            mode: storage::mode(&project.join("public/_headers"))?,
        },
    );
    if storage::tree(&project.join("public"))? != expected
        || read(&project.join("build/index.js"))?.is_empty()
    {
        return Err("Cloudflare public assets or official worker loader differ".into());
    }
    let build = storage::tree(&project.join("build"))?;
    let mut wasm = 0;
    for (name, entry) in build {
        if !entry.directory && name.ends_with(".wasm") {
            if !read(&project.join("build").join(name))?.starts_with(b"\0asm\x01\0\0\0") {
                return Err("Invalid Cloudflare worker WASM".into());
            }
            wasm += 1;
        }
    }
    if wasm == 0 {
        return Err("Cloudflare worker-build produced no WASM".into());
    }
    Ok(())
}

fn executable(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.into()
    }
}

fn launch(options: &Options) -> Result<i32> {
    let product = storage::selected_native(&options.root)?;
    let binary = product.join(executable(if options.command == "preview" {
        "krds-preview"
    } else {
        "krds-server"
    }));
    if !binary.is_file() {
        return Err(format!("Missing packaged executable: {}", binary.display()));
    }
    let mut command = Command::new(&binary);
    command
        .current_dir(&options.root)
        .env("KRDS_ASSET_ROOT", product.join("site"));
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(format!("Start packaged Rust product: {}", command.exec()))
    }
    #[cfg(not(unix))]
    {
        command
            .status()
            .map(|status| status.code().unwrap_or(1))
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests;
