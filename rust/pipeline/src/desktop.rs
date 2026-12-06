use crate::{
    Result, files, products,
    runner::{Runner, last_json, output_json, require_complete},
    stage,
};
use serde_json::{Value, json};
use std::{fs, path::Path};

fn runtime_version(text: &str) -> Option<&str> {
    text.lines().find_map(|line| {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.len() == 3
            && fields[0] == "pv"
            && fields[1] == "REG_SZ"
            && fields[2]
                .split('.')
                .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            && fields[2].bytes().any(|b| matches!(b, b'1'..=b'9'))
        {
            Some(fields[2])
        } else {
            None
        }
    })
}

pub fn webview2(source: &Path, runner: &mut Runner) -> Result<Value> {
    let guid = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
    let mut versions = Vec::new();
    for prefix in [
        r"HKLM\SOFTWARE\WOW6432Node",
        r"HKLM\SOFTWARE",
        r"HKCU\SOFTWARE",
    ] {
        let key = format!(r"{prefix}\Microsoft\EdgeUpdate\Clients\{guid}");
        let mut command = runner.command(
            "reg.exe",
            &["query".into(), key, "/v".into(), "pv".into()],
            source,
        )?;
        let output = runner.observe(
            "official WebView2 runtime version registry value",
            &mut command,
        )?;
        if output.exit_code == Some(0) {
            if let Some(version) = output.stdout.utf8.as_deref().and_then(runtime_version) {
                versions.push(version.to_owned());
            }
        } else if output.exit_code != Some(1) || output.timed_out {
            return Err("unexpected registry query failure".into());
        }
    }
    if !versions.is_empty() {
        return Ok(json!({"installed":true,"versions":versions,"installation_required":false}));
    }
    let installer = runner.out.join("MicrosoftEdgeWebview2Setup.exe");
    runner.run(
        "Microsoft official missing-runtime installer download",
        "curl.exe",
        &[
            "--fail".into(),
            "--location".into(),
            "--proto".into(),
            "=https".into(),
            "--tlsv1.2".into(),
            "--output".into(),
            files::p(&installer)?,
            "https://go.microsoft.com/fwlink/p/?LinkId=2124703".into(),
        ],
        source,
    )?;
    let command = powershell_command(
        runner,
        source,
        &source.join("rust/pipeline/infrastructure/webview2-signature.ps1"),
        &[("-Path", &installer)],
        &[],
    )?;
    let signature = output_json(&runner.run_command(
        "Microsoft signed runtime Authenticode verification",
        command,
    )?)?;
    if signature["status"] != "Valid" || signature["microsoft"] != true {
        return Err("WebView2 installer lacks a valid Microsoft signature".into());
    }
    runner.run(
        "install signed official WebView2 only when absent",
        &files::p(&installer)?,
        &["/silent".into(), "/install".into()],
        source,
    )?;
    // The existing smoke script independently rechecks the registry and live
    // WebView2 version. Never substitute an install exit code for GUI proof.
    Ok(
        json!({"installed":true,"installation_required":true,"signature":signature,"installer_sha256":files::hash(&files::read(&installer)?)}),
    )
}

fn powershell_command(
    runner: &Runner,
    source: &Path,
    script: &Path,
    paths: &[(&str, &Path)],
    trailing: &[&str],
) -> Result<std::process::Command> {
    // Retain the machine/process execution policy. Canonical verbatim paths
    // are converted only at PowerShell's script/parameter argument boundary.
    let mut command = runner.command("pwsh", &["-NoProfile".into()], source)?;
    command
        .arg("-File")
        .arg(files::external_path_argument(script));
    for (option, path) in paths {
        command.arg(option).arg(files::external_path_argument(path));
    }
    command.args(trailing);
    Ok(command)
}

#[cfg(windows)]
fn qualify_powershell_paths(source: &Path, runner: &mut Runner) -> Result<Value> {
    let directory = runner.out.join("powershell-경로-😀");
    fs::create_dir(&directory).map_err(|e| e.to_string())?;
    let script = directory.join("probe-한글.ps1");
    let input = directory.join("입력-😀.txt");
    let payload = "한글😀 경로\n";
    files::create(&input, payload.as_bytes())?;
    files::create(
        &script,
        br#"#Requires -Version 7.0
[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$InputPath)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$bytes = [IO.File]::ReadAllBytes($InputPath)
[ordered]@{
    passed = $true
    inputBytes = [Convert]::ToBase64String($bytes)
    inputName = [IO.Path]::GetFileName($InputPath)
    powershellVersion = $PSVersionTable.PSVersion.ToString()
    executionPolicy = (Get-ExecutionPolicy).ToString()
    processPolicy = (Get-ExecutionPolicy -Scope Process).ToString()
} | ConvertTo-Json -Compress
"#,
    )?;
    let script = fs::canonicalize(script).map_err(|e| e.to_string())?;
    let input = fs::canonicalize(input).map_err(|e| e.to_string())?;
    // Keep the original spelling as a controlled observation. Either outcome
    // is retained; only the production argument form must execute correctly.
    let mut original = runner.command("pwsh", &["-NoProfile".into()], source)?;
    original
        .arg("-File")
        .arg(&script)
        .arg("-InputPath")
        .arg(&input);
    let original = runner.observe(
        "Windows controlled verbatim PowerShell script path",
        &mut original,
    )?;
    let command = powershell_command(runner, source, &script, &[("-InputPath", &input)], &[])?;
    let normalized = runner.run_command(
        "Windows native PowerShell paths with Unicode input and unchanged policy",
        command,
    )?;
    let observed = output_json(&normalized)?;
    use base64::Engine;
    let expected = base64::engine::general_purpose::STANDARD.encode(payload);
    if observed["passed"] != true
        || observed["inputBytes"] != expected
        || observed["inputName"] != "입력-😀.txt"
        || observed["powershellVersion"]
            .as_str()
            .is_none_or(str::is_empty)
        || observed["executionPolicy"]
            .as_str()
            .is_none_or(str::is_empty)
        || observed["processPolicy"].as_str().is_none_or(str::is_empty)
        || files::read(&input)? != payload.as_bytes()
    {
        return Err("Windows PowerShell native path/payload qualification failed".into());
    }
    let report = json!({"schema":"krds/powershell-path-boundary@1","passed":true,
        "verbatim":{"exit_code":original.exit_code,"timed_out":original.timed_out,
            "stdout_sha256":original.stdout.sha256,"stderr_sha256":original.stderr.sha256},
        "native_argument":observed,"policy_override":false,
        "script_sha256":files::hash(&files::read(&script)?),
        "input_sha256":files::hash(payload.as_bytes())});
    files::json(&runner.out.join("powershell-path-boundary.json"), &report)?;
    Ok(report)
}

pub fn run(source: &Path, platform: &str, runner: &mut Runner) -> Result<Value> {
    let target = match platform {
        "macos" if std::env::consts::OS == "macos" && std::env::consts::ARCH == "aarch64" => {
            "aarch64-apple-darwin"
        }
        "windows" if std::env::consts::OS == "windows" && std::env::consts::ARCH == "x86_64" => {
            "x86_64-pc-windows-msvc"
        }
        _ => {
            return Err(format!(
                "{platform} desktop qualification requires its actual runner and specified architecture"
            ));
        }
    };
    let before = stage::guarded(source)?;
    #[cfg(windows)]
    let path_boundary = qualify_powershell_paths(source, runner)?;
    #[cfg(not(windows))]
    let path_boundary = Value::Null;
    let assets = products::offline(source, runner)?;
    let manifest = source.join("rust/desktop/Cargo.toml");
    runner.cargo("desktop fmt", &manifest, &["fmt", "--", "--check"], source)?;
    for (name, operation, extra) in [
        (
            "actual desktop strict checks",
            "clippy",
            vec!["--all-targets", "--", "-D", "warnings"],
        ),
        ("actual desktop native tests", "test", vec![]),
        (
            "locked actual desktop release executable",
            "build",
            vec!["--release", "--bin", "krds-offline"],
        ),
    ] {
        let mut args = vec![
            "+1.99.1".into(),
            operation.into(),
            "--manifest-path".into(),
            files::p(&manifest)?,
            "--locked".into(),
            "--target".into(),
            target.into(),
        ];
        args.extend(extra.into_iter().map(str::to_owned));
        let mut command = runner.command("cargo", &args, source)?;
        command.env("KRDS_DESKTOP_ASSETS_DIR", &assets);
        if platform == "windows" {
            command.env(
                "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS",
                "-C target-feature=+crt-static",
            );
        }
        runner.run_command(name, command)?;
    }
    let binary = runner
        .out
        .join("cargo-target")
        .join(target)
        .join("release")
        .join(if platform == "windows" {
            "krds-offline.exe"
        } else {
            "krds-offline"
        });
    let archives = runner.out.join("archives");
    fs::create_dir(&archives).map_err(|e| e.to_string())?;
    let (package, smoke, runtime) = if platform == "windows" {
        let runtime = webview2(source, runner)?;
        let command = powershell_command(
            runner,
            source,
            &source.join("rust/desktop/tests/windows-smoke-report.ps1"),
            &[],
            &[],
        )?;
        runner.run_command(
            "actual denied-favicon report and strict rejection controls",
            command,
        )?;
        let package_dir = runner.out.join("windows-package");
        let command = powershell_command(
            runner,
            source,
            &source.join("rust/desktop/package-windows.ps1"),
            &[
                ("-AssetsDirectory", &assets),
                ("-OutputDirectory", &package_dir),
                ("-PrebuiltExecutable", &binary),
            ],
            &["-Toolchain", "1.99.1"],
        )?;
        let packaged = output_json(
            &runner.run_command("existing supported Windows EXE ZIP packager", command)?,
        )?;
        let executable = packaged["binary"]
            .as_str()
            .ok_or("Windows packager omitted binary")?;
        let smoke_dir = runner.out.join("windows-smoke");
        let command = powershell_command(
            runner,
            source,
            &source.join("rust/desktop/smoke-windows.ps1"),
            &[
                ("-Executable", Path::new(executable)),
                ("-OutputDirectory", &smoke_dir),
            ],
            &[],
        )?;
        runner.run_command("actual packaged Windows WebView2 GUI smoke", command)?;
        let smoke: Value =
            serde_json::from_slice(&files::read(&smoke_dir.join("windows-smoke.json"))?)
                .map_err(|e| e.to_string())?;
        let artifact = Path::new(packaged["artifact"].as_str().ok_or("Windows ZIP missing")?);
        files::copy(artifact, &archives.join("krds-offline-windows-x64.zip"))?;
        (packaged, smoke, runtime)
    } else {
        let app = runner.out.join("KRDS Offline.app");
        let contents = app.join("Contents");
        fs::create_dir_all(contents.join("MacOS")).map_err(|e| e.to_string())?;
        let executable = contents.join("MacOS/krds-offline");
        files::copy(&binary, &executable)?;
        files::copy(
            &source.join("rust/desktop/assets/Info.plist"),
            &contents.join("Info.plist"),
        )?;
        runner.run(
            "actual packaged ARM64 binary format",
            "file",
            &[files::p(&executable)?],
            source,
        )?;
        let version = runner.run("actual macOS platform version", "sw_vers", &[], source)?;
        let archive = files::archive(&app, &archives.join("krds-offline-macos-arm64.tar.gz"))?;
        files::json(
            &runner.out.join("desktop-package.json"),
            &json!({
            "platform":"macos","target":target,"package":archive,
            "sw_vers":version.stdout.utf8,
            "qualification":"package captured before GUI; desktop.json is emitted only after the unchanged smoke passes"}),
        )?;
        #[cfg(target_os = "macos")]
        let mut display = crate::macos_display::HostedDisplay::prepare(source, runner)?;
        let mut command = runner.command(&files::p(&executable)?, &["--smoke".into()], source)?;
        command.env("KRDS_DESKTOP_DIAGNOSTICS", "geometry");
        let output = runner.run_command("actual packaged ARM64 WKWebView smoke", command);
        #[cfg(target_os = "macos")]
        let restoration = display
            .as_mut()
            .map(|d| d.restore(source, runner))
            .transpose();
        let output = output?;
        #[cfg(target_os = "macos")]
        restoration?;
        let smoke = last_json(&output)?;
        (archive, smoke, json!({"sw_vers":version.stdout.utf8}))
    };
    require_complete(&smoke, "packaged native desktop GUI smoke")?;
    if smoke["platform"] != platform || smoke["webviewVersion"].as_str().is_none_or(str::is_empty) {
        return Err("desktop smoke did not qualify the actual requested platform engine".into());
    }
    files::json(&runner.out.join("desktop-smoke.json"), &smoke)?;
    if before != stage::guarded(source)? {
        return Err("desktop build changed sources/locks/records/assertions".into());
    }
    let report = json!({"schema":"krds/pipeline-desktop@1","passed":true,"platform":platform,"target":target,
        "powershell_path_boundary":path_boundary,
        "binary_sha256":files::hash(&files::read(&binary)?),"asset_inputs":files::tree(&assets)?,
        "package":package,"runtime":runtime,"smoke":smoke,"records_sources_locks_unchanged":true});
    files::json(&runner.out.join("desktop.json"), &report)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    #[test]
    fn native_powershell_paths_read_unicode_files_with_the_runner_policy() {
        let temporary = tempfile::tempdir().unwrap();
        let source = fs::canonicalize(temporary.path()).unwrap();
        let mut runner = Runner::new(&source.join("out"), None).unwrap();
        let report = qualify_powershell_paths(&source, &mut runner).unwrap();
        assert_eq!(report["passed"], true);
        assert_eq!(report["policy_override"], false);
        assert_eq!(report["native_argument"]["inputName"], "입력-😀.txt");
    }

    #[test]
    fn only_a_real_nonzero_official_version_counts_as_installed() {
        assert_eq!(
            runtime_version("    pv    REG_SZ    145.0.1.2\r\n"),
            Some("145.0.1.2")
        );
        for text in [
            "pv REG_SZ 0.0.0.0",
            "pv REG_BINARY 145.1",
            "pv REG_SZ token",
            "path REG_SZ 145.1",
            "pv REG_SZ 145..1",
        ] {
            assert!(runtime_version(text).is_none());
        }
    }
}
