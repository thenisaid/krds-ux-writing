use crate::{
    Result, files, products,
    runner::{Runner, require_complete},
    stage,
};
use krds_platform_assembly::Target;
use serde_json::{Value, json};
use std::{fs, path::Path};

pub fn qualify(value: &Value, platform: &str) -> Result<Value> {
    require_complete(value, platform)?;
    let cases = value["cases"]
        .as_array()
        .ok_or("platform report omitted cases")?;
    let requests: u64 = cases
        .iter()
        .map(|c| {
            c["requests"]
                .as_u64()
                .ok_or_else(|| "case omitted request count".to_owned())
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .sum();
    let routes = value["routes"]
        .as_array()
        .ok_or("platform report omitted routes")?;
    let skipped = value["skipped"]
        .as_array()
        .ok_or("platform report omitted explicit skips")?;
    if cases.len() != 253
        || requests != 344
        || skipped.len() != 24
        || routes.len() != if platform == "vercel" { 27 } else { 25 }
    {
        return Err(format!(
            "{platform} full immutable fixture/request/skip/route counts differ"
        ));
    }
    if skipped
        .iter()
        .any(|s| s["reason"].as_str().is_none_or(str::is_empty))
    {
        return Err("platform report omitted an authored skip reason".into());
    }
    Ok(
        json!({"platform":platform,"passed":true,"fixtures":cases.len(),"requests":requests,
        "routes":routes.len(),"explicit_skips":skipped,"recording":value["records"]}),
    )
}

pub fn qualify_current(source: &Path, value: &Value, platform: &str) -> Result<Value> {
    let original = qualify(value, platform)?;
    let upstream = crate::upstream_platform::qualify(source, value, platform)?;
    Ok(json!({"platform":platform,"passed":true,"original":original,"upstream":upstream}))
}

pub fn run(source: &Path, zig: &Path, host_vercel: bool, runner: &mut Runner) -> Result<Value> {
    if !host_vercel && (std::env::consts::OS != "linux" || std::env::consts::ARCH != "x86_64") {
        return Err("production Linux ELF qualification requires real Linux x86-64; --host-vercel explicitly qualifies only the host development executable".into());
    }
    let before = stage::guarded(source)?;
    for (program, expected) in [("worker-build", "0.9.0"), ("cargo-zigbuild", "0.24.1")] {
        let version = runner.run(
            &format!("pinned {program}"),
            program,
            &["--version".into()],
            source,
        )?;
        if !version
            .stdout
            .utf8
            .as_deref()
            .unwrap_or("")
            .contains(expected)
        {
            return Err(format!("wrong {program} version"));
        }
    }
    let zig = fs::canonicalize(zig).map_err(|e| e.to_string())?;
    let version = runner.run(
        "native Zig 0.15.2",
        &files::p(&zig)?,
        &["version".into()],
        source,
    )?;
    if version.stdout.utf8.as_deref().map(str::trim) != Some("0.15.2") {
        return Err("wrong native Zig version".into());
    }
    let site_report = products::site(source, runner)?;
    let site = source.join("rust/dist/site");
    fs::create_dir_all(site.parent().ok_or("site parent missing")?).map_err(|e| e.to_string())?;
    files::copy_tree(&runner.out.join("site"), &site)?;
    let archives = runner.out.join("archives");
    fs::create_dir(&archives).map_err(|e| e.to_string())?;
    files::archive(&site, &archives.join("site.tar.gz"))?;
    let mut assemblies = Vec::new();
    for (name, target) in [
        ("vercel", Target::Vercel),
        ("cloudflare", Target::Cloudflare),
    ] {
        let parent = source.join(format!("rust/{name}/dist"));
        fs::create_dir_all(&parent).map_err(|e| e.to_string())?;
        for variant in ["project-final", "project-repro"] {
            let output = parent.join(variant);
            let report = krds_platform_assembly::assemble(target, source, &site, &output)?;
            files::json(&runner.out.join(format!("{name}-{variant}.json")), &report)?;
            if variant == "project-final" {
                files::archive(&output, &archives.join(format!("{name}-source.tar.gz")))?;
            }
            assemblies.push(report);
        }
    }
    let tooling = source.join("rust/research/platform-runner");
    runner.run(
        "exact official builder/runtime dependencies",
        "npm",
        &["ci".into(), "--no-audit".into(), "--no-fund".into()],
        &tooling,
    )?;
    let vercel = source.join("rust/vercel/dist/project-final");
    let output = source.join("rust/vercel/dist/build-output-final");
    let mut args = vec![
        files::p(&tooling.join("build-vercel.mjs"))?,
        files::p(&vercel)?,
        files::p(&output)?,
    ];
    if host_vercel {
        args.push("--dev".into());
    }
    let mut command = runner.command("node", &args, &tooling)?;
    command.env("KRDS_ZIG_BINARY", &zig);
    runner.run_command("actual official Vercel executable builder", command)?;
    let vercel_report = runner.out.join("vercel-runtime.json");
    runner.run(
        "full actual Vercel native executable comparison including real 30-second aborts",
        "node",
        &[
            files::p(&tooling.join("verify-vercel.mjs"))?,
            files::p(&output)?,
            files::p(&vercel_report)?,
            "--timeouts".into(),
        ],
        &tooling,
    )?;
    let vercel_value: Value =
        serde_json::from_slice(&files::read(&vercel_report)?).map_err(|e| e.to_string())?;
    let v = qualify_current(source, &vercel_value, "vercel")?;
    let cloudflare = source.join("rust/cloudflare/dist/project-final");
    let mut command = runner.command(
        "worker-build",
        &["--release".into(), "--locked".into()],
        &cloudflare,
    )?;
    if let Some(bin) = &runner.tool_bin {
        command.env(
            "WASM_BINDGEN_BIN",
            bin.join(if cfg!(windows) {
                "wasm-bindgen.exe"
            } else {
                "wasm-bindgen"
            }),
        );
    }
    runner.run_command("actual pinned official worker-build WASM", command)?;
    let dry_run = source.join("rust/cloudflare/dist/dry-run-output");
    let upload = source.join("rust/cloudflare/dist/worker-upload.form");
    runner.run(
        "official Wrangler dry-run upload only",
        "node",
        &[
            files::p(&tooling.join("node_modules/wrangler/bin/wrangler.js"))?,
            "deploy".into(),
            "--dry-run".into(),
            "--config".into(),
            "wrangler.toml".into(),
            "--outdir".into(),
            files::p(&dry_run)?,
            "--outfile".into(),
            files::p(&upload)?,
        ],
        &cloudflare,
    )?;
    let cf_report = runner.out.join("cloudflare-runtime.json");
    runner.run(
        "full actual final Wrangler WASM in workerd including real 30-second aborts",
        "node",
        &[
            files::p(&tooling.join("verify-cloudflare.mjs"))?,
            files::p(&cloudflare)?,
            files::p(&cf_report)?,
            format!("--worker-root={}", files::p(&dry_run)?),
            "--timeouts".into(),
        ],
        &tooling,
    )?;
    let cf_value: Value =
        serde_json::from_slice(&files::read(&cf_report)?).map_err(|e| e.to_string())?;
    let c = qualify_current(source, &cf_value, "cloudflare")?;
    let audit = audit(source, runner)?;
    let vercel_payload = output.join(".vercel/output");
    let v_archive = files::archive(
        &vercel_payload,
        &archives.join("vercel-build-output.tar.gz"),
    )?;
    let c_archive = files::archive(&dry_run, &archives.join("cloudflare-dry-run.tar.gz"))?;
    files::copy(&upload, &archives.join("worker-upload.form"))?;
    if before != stage::guarded(source)? {
        return Err(
            "official platform verification changed source, locks, assertions or immutable records"
                .into(),
        );
    }
    let report = json!({"schema":"krds/pipeline-official-platforms@1","passed":true,
        "qualification":if host_vercel {"actual host dev executable plus actual final workerd; production Linux ELF execution remains separate"} else {"actual production Linux ELF plus actual final workerd"},
        "host":{"os":std::env::consts::OS,"architecture":std::env::consts::ARCH},"zig_sha256":files::hash(&files::read(&zig)?),
        "site":site_report,"assemblies":assemblies,"vercel":v,"cloudflare":c,
        "audit":audit,"archives":[v_archive,c_archive],"sources_records_and_locks_unchanged":true});
    files::json(&runner.out.join("platform.json"), &report)?;
    Ok(report)
}

pub fn audit(source: &Path, runner: &mut Runner) -> Result<Value> {
    let source = fs::canonicalize(source).map_err(|e| e.to_string())?;
    let tooling = source.join("rust/research/platform-runner");
    // Staging deliberately excludes earlier evidence. The unchanged auditor
    // writes this file but does not create its parent directory.
    fs::create_dir_all(tooling.join("evidence")).map_err(|e| e.to_string())?;
    runner.run(
        "existing exhaustive official source/upload/JS/routing byte audit",
        "node",
        &[files::p(&tooling.join("audit-artifacts.mjs"))?],
        &tooling,
    )?;
    let audit_path = tooling.join("evidence/artifact-audit.json");
    let audit: Value =
        serde_json::from_slice(&files::read(&audit_path)?).map_err(|e| e.to_string())?;
    if audit["platforms"].as_object().is_none_or(|p| p.len() != 2)
        || ["vercel", "cloudflare"].iter().any(|name| {
            let value = &audit["platforms"][*name];
            value["assemblyByteReproducible"] != true
                || value["sourceFiles"].as_u64().is_none_or(|n| n == 0)
                || value["runtimeJavascript"]
                    .as_array()
                    .is_none_or(Vec::is_empty)
        })
    {
        return Err("official audit omitted real nonempty source/runtime inventories".into());
    }
    files::copy(&audit_path, &runner.out.join("artifact-audit.json"))?;
    Ok(audit)
}
