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
    let signature = output_json(&runner.run(
        "Microsoft signed runtime Authenticode verification",
        "pwsh",
        &[
            "-NoProfile".into(),
            "-File".into(),
            files::p(&source.join("rust/pipeline/infrastructure/webview2-signature.ps1"))?,
            "-Path".into(),
            files::p(&installer)?,
        ],
        source,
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
        let package_dir = runner.out.join("windows-package");
        let packaged = output_json(&runner.run(
            "existing supported Windows EXE ZIP packager",
            "pwsh",
            &[
                "-NoProfile".into(),
                "-File".into(),
                files::p(&source.join("rust/desktop/package-windows.ps1"))?,
                "-AssetsDirectory".into(),
                files::p(&assets)?,
                "-OutputDirectory".into(),
                files::p(&package_dir)?,
                "-PrebuiltExecutable".into(),
                files::p(&binary)?,
                "-Toolchain".into(),
                "1.99.1".into(),
            ],
            source,
        )?)?;
        let executable = packaged["binary"]
            .as_str()
            .ok_or("Windows packager omitted binary")?;
        let smoke_dir = runner.out.join("windows-smoke");
        runner.run(
            "actual packaged Windows WebView2 GUI smoke",
            "pwsh",
            &[
                "-NoProfile".into(),
                "-File".into(),
                files::p(&source.join("rust/desktop/smoke-windows.ps1"))?,
                "-Executable".into(),
                executable.into(),
                "-OutputDirectory".into(),
                files::p(&smoke_dir)?,
            ],
            source,
        )?;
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
        let output = runner.run(
            "actual packaged ARM64 WKWebView smoke",
            &files::p(&executable)?,
            &["--smoke".into()],
            source,
        )?;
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
        "binary_sha256":files::hash(&files::read(&binary)?),"asset_inputs":files::tree(&assets)?,
        "package":package,"runtime":runtime,"smoke":smoke,"records_sources_locks_unchanged":true});
    files::json(&runner.out.join("desktop.json"), &report)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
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
