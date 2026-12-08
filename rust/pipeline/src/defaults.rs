//! Exercise the published default launch and provider build entry points.
use crate::{
    Result, files,
    runner::{Runner, require_complete},
    stage,
};
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::Path,
    thread,
    time::{Duration, Instant},
};

fn npm_dependencies(source: &Path, runner: &mut Runner, relative: &str) -> Result<()> {
    let directory = source.join(relative);
    runner.run(
        &format!("locked default-delivery validation dependencies {relative}"),
        "npm",
        &["ci".into(), "--no-audit".into(), "--no-fund".into()],
        &directory,
    )?;
    Ok(())
}

pub fn platforms(source: &Path, zig: &Path, runner: &mut Runner) -> Result<Value> {
    if std::env::consts::OS != "linux" || std::env::consts::ARCH != "x86_64" {
        return Err(
            "default production provider qualification requires actual Linux x86-64".into(),
        );
    }
    let before = stage::guarded(source)?;
    npm_dependencies(source, runner, "rust/research/platform-runner")?;
    npm_dependencies(source, runner, "rust/pipeline/default-tools")?;
    let vercel_source = runner.out.join("default-vercel-source");
    let vercel_report = runner.out.join("default-vercel-outer.json");
    let mut command = runner.command(
        "node",
        &[
            files::p(&source.join("rust/pipeline/default-tools/build-outer-vercel.mjs"))?,
            files::p(source)?,
            files::p(&vercel_source)?,
            files::p(&vercel_report)?,
        ],
        source,
    )?;
    command.env(
        "KRDS_ZIG_BINARY",
        fs::canonicalize(zig).map_err(|e| e.to_string())?,
    );
    runner.run_command(
        "actual pinned outer Vercel default entry and production Rust build",
        command,
    )?;
    let outer: Value =
        serde_json::from_slice(&files::read(&vercel_report)?).map_err(|e| e.to_string())?;
    require_complete(&outer, "default outer Vercel build")?;
    let archives = runner.out.join("archives");
    fs::create_dir(&archives).map_err(|e| e.to_string())?;
    let vercel_archive = files::archive(
        &vercel_source.join("rust/default-build/.vercel/output"),
        &archives.join("default-vercel-output.tar.gz"),
    )?;
    runner.run(
        "unchanged complete runtime verifier on default production Vercel ELF",
        "node",
        &[
            files::p(&source.join("rust/research/platform-runner/verify-vercel.mjs"))?,
            files::p(&vercel_source.join("rust/default-build"))?,
            files::p(&runner.out.join("default-vercel-runtime.json"))?,
            "--timeouts".into(),
        ],
        source,
    )?;
    let vercel: Value = serde_json::from_slice(&files::read(
        &runner.out.join("default-vercel-runtime.json"),
    )?)
    .map_err(|e| e.to_string())?;
    let vercel = crate::platform::qualify_current(source, &vercel, "vercel")?;
    let cloudflare_output = runner.out.join("default-cloudflare-dry-run");
    runner.run(
        "root Wrangler custom build hook and actual final WASM packaging",
        "node",
        &[
            files::p(
                &source.join("rust/research/platform-runner/node_modules/wrangler/bin/wrangler.js"),
            )?,
            "deploy".into(),
            "--dry-run".into(),
            "--config".into(),
            files::p(&source.join("wrangler.toml"))?,
            "--outdir".into(),
            files::p(&cloudflare_output)?,
            "--outfile".into(),
            files::p(&runner.out.join("default-cloudflare-upload.form"))?,
        ],
        source,
    )?;
    let cloudflare_project = source.join("rust/build/default-cloudflare/project");
    let cloudflare_source_archive = files::archive(
        &cloudflare_project,
        &archives.join("default-cloudflare-source.tar.gz"),
    )?;
    let cloudflare_output_archive = files::archive(
        &cloudflare_output,
        &archives.join("default-cloudflare-dry-run.tar.gz"),
    )?;
    runner.run(
        "unchanged complete workerd verifier on root Wrangler default output",
        "node",
        &[
            files::p(&source.join("rust/research/platform-runner/verify-cloudflare.mjs"))?,
            files::p(&cloudflare_project)?,
            files::p(&runner.out.join("default-cloudflare-runtime.json"))?,
            "--timeouts".into(),
            format!("--worker-root={}", files::p(&cloudflare_output)?),
        ],
        source,
    )?;
    let cloudflare: Value = serde_json::from_slice(&files::read(
        &runner.out.join("default-cloudflare-runtime.json"),
    )?)
    .map_err(|e| e.to_string())?;
    let cloudflare = crate::platform::qualify_current(source, &cloudflare, "cloudflare")?;
    let captured = [
        vercel_archive,
        cloudflare_source_archive,
        cloudflare_output_archive,
    ];
    if before != stage::guarded(source)? {
        return Err(
            "default provider qualification changed source, locks, records or assertions".into(),
        );
    }
    let report = json!({"schema":"krds/default-provider-qualification@1","passed":true,
        "outer":outer,"vercel":vercel,"cloudflare":cloudflare,"archives":captured,
        "sources_locks_records_assertions_unchanged":true});
    files::json(&runner.out.join("defaults.json"), &report)?;
    Ok(report)
}

fn request(address: SocketAddr, path: &str) -> Result<(u16, Vec<u8>)> {
    let mut stream =
        TcpStream::connect_timeout(&address, Duration::from_secs(5)).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|e| e.to_string())?;
    stream
        .write_all(
            format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .as_bytes(),
        )
        .map_err(|e| e.to_string())?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).map_err(|e| e.to_string())?;
    let boundary = raw
        .windows(4)
        .position(|b| b == b"\r\n\r\n")
        .ok_or("HTTP header boundary missing")?;
    let headers = std::str::from_utf8(&raw[..boundary]).map_err(|e| e.to_string())?;
    let status = headers
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .ok_or("HTTP status missing")?
        .parse::<u16>()
        .map_err(|e| e.to_string())?;
    let mut body = raw[boundary + 4..].to_vec();
    if headers
        .lines()
        .any(|line| line.eq_ignore_ascii_case("transfer-encoding: chunked"))
    {
        let mut position = 0;
        let mut decoded = Vec::new();
        loop {
            let ending = body[position..]
                .windows(2)
                .position(|b| b == b"\r\n")
                .ok_or("chunk size missing")?
                + position;
            let size = usize::from_str_radix(
                std::str::from_utf8(&body[position..ending])
                    .map_err(|e| e.to_string())?
                    .split(';')
                    .next()
                    .ok_or("chunk size missing")?,
                16,
            )
            .map_err(|e| e.to_string())?;
            position = ending + 2;
            if size == 0 {
                break;
            }
            let end = position.checked_add(size).ok_or("chunk size overflow")?;
            decoded.extend_from_slice(body.get(position..end).ok_or("chunk data missing")?);
            if body.get(end..end + 2) != Some(&b"\r\n"[..]) {
                return Err("chunk boundary missing".into());
            }
            position = end + 2;
        }
        body = decoded;
    }
    Ok((status, body))
}

pub fn native(source: &Path, runner: &mut Runner) -> Result<Value> {
    if std::env::consts::OS != "linux" {
        return Err("default native process qualification requires Linux".into());
    }
    let before = stage::guarded(source)?;
    runner.run(
        "actual root npm Rust build default",
        "npm",
        &["run".into(), "build:rust".into()],
        source,
    )?;
    let mut selections = fs::read_dir(source.join("rust/build/default-native/selections"))
        .map_err(|e| e.to_string())?
        .map(|entry| entry.map(|e| e.path()).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>>>()?;
    selections.sort();
    let selected = selections
        .last()
        .ok_or("native default selection missing")?;
    let selection: Value =
        serde_json::from_slice(&files::read(selected)?).map_err(|e| e.to_string())?;
    let product = source.join(
        selection["payload"]
            .as_str()
            .ok_or("native selection payload missing")?,
    );
    let index = files::read(&product.join("site/index.html"))?;
    let helper = runner.out.join("cargo-target/release/krds-default-build");
    let mut launches = Vec::new();
    for name in ["start", "preview"] {
        let reservation = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|e| e.to_string())?;
        let address = reservation.local_addr().map_err(|e| e.to_string())?;
        let mut command = runner.command(
            &files::p(&helper)?,
            &[name.into(), "--source".into(), files::p(source)?],
            source,
        )?;
        command
            .env("PATH", "")
            .env("PORT", address.port().to_string());
        drop(reservation);
        let mut running = krds_release::process::Running::spawn(&mut command)?;
        let verification = (|| -> Result<Vec<Value>> {
            let deadline = Instant::now() + Duration::from_secs(10);
            loop {
                if running.has_exited()? {
                    return Err(format!("default {name} exited before binding"));
                }
                if TcpStream::connect_timeout(&address, Duration::from_millis(100)).is_ok() {
                    break;
                }
                if Instant::now() >= deadline {
                    return Err(format!("default {name} did not bind its owned local port"));
                }
                thread::sleep(Duration::from_millis(20));
            }
            let mut requests = Vec::new();
            for path in ["/index.html", "/generator/app.js", "/krds-lint.js"] {
                let (status, body) = request(address, path)?;
                if path == "/index.html" {
                    if status != 200 || body != index {
                        return Err(format!(
                            "default {name} did not serve its selected sealed index"
                        ));
                    }
                } else if status != 404 {
                    return Err(format!(
                        "default {name} restored a legacy runtime path {path}"
                    ));
                }
                requests.push(
                json!({"path":path,"status":status,"bytes":body.len(),"sha256":files::hash(&body)}),
            );
            }
            Ok(requests)
        })();
        let output = running.finish(Duration::from_secs(5), true)?;
        files::create(
            &runner.out.join(format!("default-{name}.stdout")),
            &output.stdout.decode()?,
        )?;
        files::create(
            &runner.out.join(format!("default-{name}.stderr")),
            &output.stderr.decode()?,
        )?;
        files::json(
            &runner.out.join(format!("default-{name}.json")),
            &json!({
            "command":name,"passed":verification.is_ok(),"requests":verification.as_ref().ok(),
            "error":verification.as_ref().err(),"interpreter_path":"empty","intentional_stop":true,
            "output":output}),
        )?;
        let requests = verification?;
        launches.push(json!({"command":name,"interpreter_path":"empty","requests":requests,"intentional_stop":true,"output":output}));
    }
    if before != stage::guarded(source)? {
        return Err("native defaults changed source, locks, records or assertions".into());
    }
    let report = json!({"schema":"krds/default-native-qualification@1","passed":true,"selection":selection,
        "launches":launches,"source_locks_records_assertions_unchanged":true});
    files::json(&runner.out.join("defaults-native.json"), &report)?;
    Ok(report)
}
