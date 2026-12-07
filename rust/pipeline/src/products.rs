use crate::{
    CONTAINER_IMAGE, ORIGINAL_WORKSPACE, Result, checks, files,
    runner::{Runner, output_json, require_complete},
};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

pub fn binary(target: &Path, name: &str) -> PathBuf {
    target.join("release").join(if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_owned()
    })
}

pub fn site(source: &Path, runner: &mut Runner) -> Result<Value> {
    checks::tool_versions(source, runner)?;
    runner.cargo(
        "locked integrated website WASM",
        &source.join("rust/web/Cargo.toml"),
        &[
            "build",
            "--locked",
            "--release",
            "--lib",
            "--target",
            "wasm32-unknown-unknown",
        ],
        source,
    )?;
    let wasm = runner
        .out
        .join("cargo-target/wasm32-unknown-unknown/release/krds_web.wasm");
    let pkg = runner.out.join("site-wasm-pkg");
    runner.run(
        "pinned web bindings for actual integrated website",
        "wasm-bindgen",
        &[
            files::p(&wasm)?,
            "--target".into(),
            "web".into(),
            "--out-name".into(),
            "krds_web".into(),
            "--out-dir".into(),
            files::p(&pkg)?,
            "--no-typescript".into(),
        ],
        source,
    )?;
    let site = runner.out.join("site");
    let manifest = krds_package::build(source, &pkg, &site, false)?;
    let report = json!({"schema":"krds/pipeline-site@1","passed":true,"site":site,
        "raw_wasm_sha256":files::hash(&files::read(&wasm)?),"manifest":manifest,
        "files":files::tree(&site)?});
    files::json(&runner.out.join("site.json"), &report)?;
    Ok(report)
}

pub fn offline(source: &Path, runner: &mut Runner) -> Result<PathBuf> {
    checks::tool_versions(source, runner)?;
    runner.cargo(
        "locked final offline WASM",
        &source.join("rust/web-product/Cargo.toml"),
        &[
            "build",
            "--locked",
            "--release",
            "--lib",
            "--target",
            "wasm32-unknown-unknown",
        ],
        source,
    )?;
    let wasm = runner
        .out
        .join("cargo-target/wasm32-unknown-unknown/release/krds_web_product.wasm");
    let pkg = runner.out.join("wasm-pkg");
    runner.run(
        "pinned no-modules offline bindings",
        "wasm-bindgen",
        &[
            files::p(&wasm)?,
            "--target".into(),
            "no-modules".into(),
            "--no-modules-global".into(),
            "krdsOfflineWasm".into(),
            "--out-name".into(),
            "krds_web_product".into(),
            "--out-dir".into(),
            files::p(&pkg)?,
            "--no-typescript".into(),
        ],
        source,
    )?;
    let output = runner.out.join("offline");
    let args = vec![
        "--wasm-pkg".into(),
        files::p(&pkg)?,
        "--output-dir".into(),
        files::p(&output)?,
    ];
    let built = krds_product_tooling::run_tool("build-offline-app", &args, source)?;
    files::create(&runner.out.join("offline-build.stdout"), built.0.as_bytes())?;
    files::create(&runner.out.join("offline-build.stderr"), built.1.as_bytes())?;
    if built.2 != 0 {
        return Err(format!("native offline assembly exited {}", built.2));
    }
    let verified = krds_product_tooling::run_tool(
        "verify-offline-app-bundle",
        &[
            "--offline-root".into(),
            files::p(&output)?,
            "--manifest".into(),
            files::p(&output.join("release-manifest.json"))?,
        ],
        source,
    )?;
    files::create(
        &runner.out.join("offline-verify.stdout"),
        verified.0.as_bytes(),
    )?;
    files::create(
        &runner.out.join("offline-verify.stderr"),
        verified.1.as_bytes(),
    )?;
    if verified.2 != 0 {
        return Err(format!("native offline verification exited {}", verified.2));
    }
    files::json(
        &runner.out.join("offline.json"),
        &json!({
            "schema":"krds/pipeline-offline@1","passed":true,
            "raw_wasm_sha256":files::hash(&files::read(&wasm)?),
            "assets":files::tree(&output)?,"source":source
        }),
    )?;
    Ok(output)
}

pub fn release(source: &Path, runner: &mut Runner) -> Result<Value> {
    checks::tool_versions(source, runner)?;
    runner.cargo(
        "actual locked release CLI",
        &source.join("rust/release/Cargo.toml"),
        &["build", "--locked", "--release", "--bin", "krds-release"],
        source,
    )?;
    let tool = binary(&runner.out.join("cargo-target"), "krds-release");
    fs::create_dir(runner.out.join("anchors")).map_err(|e| e.to_string())?;
    fs::create_dir(runner.out.join("reports")).map_err(|e| e.to_string())?;
    fs::create_dir(runner.out.join("archives")).map_err(|e| e.to_string())?;
    let mut variants = Vec::new();
    for (name, internal) in [("public", false), ("internal", true)] {
        let out = runner.out.join(name);
        let mut args = vec![
            "build".into(),
            "--source".into(),
            files::p(source)?,
            "--out".into(),
            files::p(&out)?,
        ];
        if internal {
            args.push("--internal".into());
        }
        let built = output_json(&runner.run(
            &format!("actual {name} release assembly"),
            &files::p(&tool)?,
            &args,
            source,
        )?)?;
        let digest = built["manifest_sha256"]
            .as_str()
            .ok_or("build omitted its manifest digest")?;
        let anchor_path = runner.out.join(format!("anchors/{name}.sha256"));
        files::create(&anchor_path, format!("{digest}\n").as_bytes())?;
        let digest = files::anchor(&anchor_path)?;
        let audit_path = runner.out.join(format!("reports/{name}-audit.json"));
        let delivered_tool = out.join("krds-release");
        let audit = output_json(&runner.run(
            &format!("delivered {name} byte audit"),
            &files::p(&delivered_tool)?,
            &[
                "audit".into(),
                "--release".into(),
                files::p(&out)?,
                "--manifest-sha256".into(),
                digest.clone(),
                "--report".into(),
                files::p(&audit_path)?,
            ],
            source,
        )?)?;
        require_complete(&audit, name)?;
        let archive = files::archive(&out, &runner.out.join(format!("archives/{name}.tar.gz")))?;
        variants.push(json!({"name":name,"manifest_sha256":digest,"build":built,
            "audit_report":audit_path,"archive":archive}));
    }
    let report = json!({"schema":"krds/pipeline-release@1","passed":true,"variants":variants});
    files::json(&runner.out.join("release.json"), &report)?;
    Ok(report)
}

pub fn fixture_store(fixtures: &Path, out: &Path) -> Result<Value> {
    fs::create_dir(out).map_err(|e| e.to_string())?;
    let mut selected = vec![
        "app-cases/rust-anything.json".to_owned(),
        "server-rs/cases.jsonl".to_owned(),
        "cli/fixtures/cli-cases.json".to_owned(),
        "cli/fixtures/seed.json".to_owned(),
    ];
    for relative in files::tree(&fixtures.join("app-cases/http"))?.keys() {
        if !["toml", "body", "effects"].contains(
            &Path::new(relative)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or(""),
        ) {
            continue;
        }
        selected.push(format!("app-cases/http/{relative}"));
    }
    for relative in &selected {
        files::copy(&fixtures.join(relative), &out.join(relative))?;
    }
    Ok(json!({"files":files::tree(out)?,"source":fixtures,
        "policy":"byte-exact original recorded data only, no interpreter binaries or source runtimes"}))
}

pub fn interpreter_inventory(root: &Path) -> Result<Value> {
    let mut found = Vec::new();
    for directory in ["bin", "usr/bin", "usr/local/bin", "usr/sbin", "opt/bin"] {
        let path = root.join(directory);
        if !path.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&path).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if interpreter_name(&name) {
                found.push(files::p(&entry.path())?);
            }
        }
    }
    let mut packages = Vec::new();
    let status = root.join("var/lib/dpkg/status");
    if status.is_file() {
        for paragraph in files::text(&status)?.split("\n\n") {
            if !paragraph
                .lines()
                .any(|l| l == "Status: install ok installed")
            {
                continue;
            }
            let name = paragraph
                .lines()
                .find_map(|l| l.strip_prefix("Package: "))
                .ok_or("installed package lacks its name")?;
            let version = paragraph
                .lines()
                .find_map(|l| l.strip_prefix("Version: "))
                .ok_or("installed package lacks its version")?;
            if name.starts_with("python")
                || name.starts_with("libpython")
                || name == "nodejs"
                || name.starts_with("libnode")
                || name == "npm"
            {
                found.push(format!("installed-package:{name}"));
            }
            packages.push(json!({"name":name,"version":version}));
        }
    }
    if !found.is_empty() {
        return Err(format!(
            "Node/Python presence is forbidden in the runtime container: {found:?}"
        ));
    }
    Ok(json!({"schema":"krds/interpreter-absence@1","passed":true,
        "checked_directories":["/bin","/usr/bin","/usr/local/bin","/usr/sbin","/opt/bin"],
        "installed_packages":packages,"interpreter_paths":found}))
}

fn interpreter_name(name: &str) -> bool {
    ["node", "nodejs", "npm", "npx", "python", "pypy", "pypy3"].contains(&name)
        || name
            .strip_prefix("python")
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
}

pub fn native_report(value: &Value) -> Result<()> {
    require_complete(value, "delivered native runtime verifier")?;
    if value["schema"] != "krds/native-release-verification@1"
        || value["complete"] != true
        || value["release_files_unchanged"] != true
    {
        return Err(
            "native runtime report is incomplete or lacks immutable release evidence".into(),
        );
    }
    for (field, count) in [("http", 41), ("fresh_validation", 75), ("live", 12)] {
        let cases = value[field]
            .as_array()
            .ok_or_else(|| format!("native report lacks {field}"))?;
        if cases.len() != count || cases.iter().any(|c| c["passed"] != true) {
            return Err(format!("native {field} comparison count/result differs"));
        }
    }
    let lint = value["lint"]["cases"]
        .as_array()
        .ok_or("native report lacks CLI cases")?;
    if lint.len() != 42
        || lint.iter().any(|c| c["passed"] != true)
        || value["maintenance"]
            .as_array()
            .is_none_or(|a| a.len() != 1 || a[0]["passed"] != true)
        || value["sink_errors"]
            .as_array()
            .is_none_or(|a| !a.is_empty())
        || value["all_local_upstream_effects"]
            .as_array()
            .is_none_or(|a| a.len() != 5)
    {
        return Err("native process or local sink comparison is incomplete".into());
    }
    Ok(())
}

pub fn inside_container(
    release: &Path,
    fixtures: &Path,
    anchor: &Path,
    runner: &mut Runner,
) -> Result<Value> {
    if std::env::consts::OS != "linux" || std::env::consts::ARCH != "x86_64" {
        return Err("runtime container qualification requires a real Linux x86-64 process".into());
    }
    let identity = container_identity(&runner.out)?;
    files::json(&runner.out.join("runtime-user.json"), &identity)?;
    let inventory = interpreter_inventory(Path::new("/"))?;
    files::json(&runner.out.join("interpreter-absence.json"), &inventory)?;
    let mut report = native_runtime(release, fixtures, anchor, runner)?;
    report["runtime_user"] = identity;
    files::json(&runner.out.join("container-runtime.json"), &report)?;
    Ok(report)
}

pub fn native_runtime(
    release: &Path,
    fixtures: &Path,
    anchor: &Path,
    runner: &mut Runner,
) -> Result<Value> {
    let release = fs::canonicalize(release).map_err(|e| e.to_string())?;
    let fixtures = fs::canonicalize(fixtures).map_err(|e| e.to_string())?;
    let digest = files::anchor(anchor)?;
    let report_path = runner.out.join("native-verify.json");
    let mut command = runner.command(
        &files::p(&release.join("krds-release"))?,
        &[
            "verify".into(),
            "--release".into(),
            files::p(&release)?,
            "--fixtures".into(),
            files::p(&fixtures)?,
            "--manifest-sha256".into(),
            digest.clone(),
            "--report".into(),
            files::p(&report_path)?,
        ],
        &runner.out,
    )?;
    command
        .env_clear()
        .env("PATH", "")
        .env("LANG", "C.UTF-8")
        .env("LC_ALL", "C.UTF-8")
        .env("TMPDIR", runner.out.join("home"));
    let output = runner.run_command(
        "actual delivered release verifier without interpreters",
        command,
    )?;
    let value = output_json(&output)?;
    native_report(&value)?;
    let summary = json!({"schema":"krds/pipeline-container-runtime@1","passed":true,
        "manifest_sha256":digest,"native_report":report_path,
        "http":41,"validation":75,"site_preview":12,"cli":42,"maintenance":1,
        "host":{"os":std::env::consts::OS,"architecture":std::env::consts::ARCH},"native_process_path":"empty",
        "interpreter_absence_report":if runner.out.join("interpreter-absence.json").exists() {Some(runner.out.join("interpreter-absence.json"))} else {None}});
    files::json(&runner.out.join("runtime.json"), &summary)?;
    Ok(summary)
}

pub fn container_user(uid: u32, gid: u32) -> Result<String> {
    if uid == 0 || gid == 0 {
        return Err("container scratch owner must have a nonroot UID and GID".into());
    }
    Ok(format!("{uid}:{gid}"))
}

pub fn container_identity(directory: &Path) -> Result<Value> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let metadata = fs::symlink_metadata(directory).map_err(|e| e.to_string())?;
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            return Err("container scratch must be an ordinary directory".into());
        }
        let user = container_user(metadata.uid(), metadata.gid())?;
        Ok(
            json!({"directory":directory,"uid":metadata.uid(),"gid":metadata.gid(),
            "user":user,"mode":metadata.mode() & 0o777,"nonroot":true}),
        )
    }
    #[cfg(not(unix))]
    {
        let _ = directory;
        Err("container scratch ownership requires Unix".into())
    }
}

/// Build the actual Docker invocation from a newly owned scratch directory.
/// Its numeric runtime identity matches that directory without changing any
/// release, fixture, anchor or original-source permission.
pub fn container_arguments(
    release_root: &Path,
    fixture_root: &Path,
    original_cli: &Path,
    executable: &Path,
    output: &Path,
    name: &str,
) -> Result<(Vec<String>, Value)> {
    if !cfg!(unix) {
        return Err("container scratch ownership requires Unix".into());
    }
    if !matches!(name, "public" | "internal") {
        return Err("container payload must be public or internal".into());
    }
    let parent = fs::symlink_metadata(output).map_err(|e| e.to_string())?;
    if !parent.is_dir() || parent.file_type().is_symlink() {
        return Err("container output parent must be an ordinary directory".into());
    }
    let reports = output.join(name);
    let directory = fs::DirBuilder::new();
    #[cfg(unix)]
    let directory = {
        use std::os::unix::fs::DirBuilderExt;
        let mut directory = directory;
        directory.mode(0o700);
        directory
    };
    directory
        .create(&reports)
        .map_err(|e| format!("refusing output collision at {}: {e}", reports.display()))?;
    let identity = container_identity(&reports)?;
    if identity["mode"] != 0o700 {
        return Err("container scratch lacks private owner access".into());
    }
    let mut args = vec![
        "run".into(),
        "--rm".into(),
        "--platform".into(),
        "linux/amd64".into(),
        "--user".into(),
        identity["user"]
            .as_str()
            .ok_or("container user missing")?
            .into(),
        "--network".into(),
        "none".into(),
        "--read-only".into(),
        "--cap-drop".into(),
        "ALL".into(),
        "--security-opt".into(),
        "no-new-privileges".into(),
        "--pids-limit".into(),
        "256".into(),
        "--tmpfs".into(),
        "/tmp:rw,noexec,nosuid,size=128m".into(),
        "--env".into(),
        "PATH=".into(),
        "--env".into(),
        "TMPDIR=/tmp".into(),
        "--entrypoint".into(),
        "/pipeline/krds-pipeline".into(),
    ];
    for (from, to, readonly) in [
        (
            executable.to_path_buf(),
            "/pipeline/krds-pipeline".to_owned(),
            true,
        ),
        (release_root.join(name), "/release".to_owned(), true),
        (release_root.join("anchors"), "/anchors".to_owned(), true),
        (fixture_root.to_path_buf(), "/fixtures".to_owned(), true),
        (
            original_cli.to_path_buf(),
            format!("{ORIGINAL_WORKSPACE}/rust/cli/fixtures/input"),
            true,
        ),
        (reports, "/reports".to_owned(), false),
    ] {
        let from = fs::canonicalize(from).map_err(|e| e.to_string())?;
        args.extend([
            "--mount".into(),
            format!(
                "type=bind,source={},target={to}{}",
                files::p(&from)?,
                if readonly { ",readonly" } else { "" }
            ),
        ]);
    }
    args.extend([
        CONTAINER_IMAGE.into(),
        "inside-container".into(),
        "--release".into(),
        "/release".into(),
        "--fixtures".into(),
        "/fixtures".into(),
        "--anchor".into(),
        format!("/anchors/{name}.sha256"),
        "--out".into(),
        "/reports/qualification".into(),
    ]);
    Ok((args, identity))
}

pub fn container(release_root: &Path, fixtures: &Path, runner: &mut Runner) -> Result<Value> {
    if std::env::consts::OS != "linux" || std::env::consts::ARCH != "x86_64" {
        return Err("Docker runtime qualification must run on the real Linux x86-64 runner".into());
    }
    let fixture_root = runner.out.join("fixtures");
    files::json(
        &runner.out.join("fixture-inputs.json"),
        &fixture_store(fixtures, &fixture_root)?,
    )?;
    let original_cli = runner.out.join("public-cli-fixture");
    let seed: Value =
        serde_json::from_slice(&files::read(&fixtures.join("cli/fixtures/seed.json"))?)
            .map_err(|e| e.to_string())?;
    crate::fixtures::restore(&seed, &original_cli)?;
    let cases: Value =
        serde_json::from_slice(&files::read(&fixtures.join("cli/fixtures/cli-cases.json"))?)
            .map_err(|e| e.to_string())?;
    let before_cli = crate::fixtures::ordered_snapshot(&original_cli, &cases["filesBefore"])?;
    if before_cli != cases["filesBefore"] {
        return Err(
            "public CLI fixture seed does not reproduce the immutable file snapshot".into(),
        );
    }
    runner.run(
        "official immutable minimal Ubuntu 24.04 image pull",
        "docker",
        &[
            "pull".into(),
            "--platform".into(),
            "linux/amd64".into(),
            CONTAINER_IMAGE.into(),
        ],
        &runner.out.clone(),
    )?;
    let inspect = output_json(&runner.run("actual image provenance without environment dump", "docker", &[
        "image".into(),"inspect".into(),"--format".into(),
        r#"{"id":{{json .Id}},"repo_digests":{{json .RepoDigests}},"architecture":{{json .Architecture}},"os":{{json .Os}},"configured_user":{{json .Config.User}}}"#.into(),
        CONTAINER_IMAGE.into()
    ], &runner.out.clone())?)?;
    let digest = CONTAINER_IMAGE
        .split_once('@')
        .ok_or("image digest missing")?
        .1;
    if inspect["architecture"] != "amd64"
        || inspect["os"] != "linux"
        || inspect["repo_digests"].as_array().is_none_or(|a| {
            !a.iter()
                .any(|v| v.as_str().is_some_and(|s| s.ends_with(digest)))
        })
    {
        return Err("actual container provenance differs from the official pinned image".into());
    }
    files::json(&runner.out.join("image-provenance.json"), &inspect)?;
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut results = Vec::new();
    for name in ["public", "internal"] {
        let (args, identity) = container_arguments(
            release_root,
            &fixture_root,
            &original_cli,
            &executable,
            &runner.out,
            name,
        )?;
        files::json(
            &runner.out.join(format!("container-scratch-{name}.json")),
            &identity,
        )?;
        let value = output_json(&runner.run(
            &format!("isolated actual {name} native processes"),
            "docker",
            &args,
            &runner.out.clone(),
        )?)?;
        require_complete(&value, name)?;
        if value["runtime_user"]["uid"] != identity["uid"]
            || value["runtime_user"]["gid"] != identity["gid"]
            || value["runtime_user"]["nonroot"] != true
        {
            return Err(
                "actual container identity differs from its owned scratch directory".into(),
            );
        }
        results.push(value);
    }
    if before_cli != crate::fixtures::ordered_snapshot(&original_cli, &cases["filesBefore"])? {
        return Err("original public CLI fixture tree changed".into());
    }
    let report = json!({"schema":"krds/pipeline-container@1","passed":true,
        "image":inspect,"results":results,"public_cli_fixture_readonly_unchanged":true,
        "network":"none; only owned namespace loopback mocks"});
    files::json(&runner.out.join("container.json"), &report)?;
    Ok(report)
}
