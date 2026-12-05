#![forbid(unsafe_code)]
use krds_platform_assembly::{Target, assemble};
use std::path::PathBuf;

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "Usage: krds-platform-assembly <vercel|cloudflare> --root <workspace> --site <Rust site bundle> --out <empty directory>";
    let target = match args.first().map(String::as_str) {
        Some("vercel") => Target::Vercel,
        Some("cloudflare") => Target::Cloudflare,
        _ => return Err(usage.into()),
    };
    let mut root = None;
    let mut site = None;
    let mut out = None;
    let (options, remainder) = args[1..].as_chunks::<2>();
    for pair in options {
        match pair[0].as_str() {
            "--root" => root = Some(PathBuf::from(&pair[1])),
            "--site" => site = Some(PathBuf::from(&pair[1])),
            "--out" => out = Some(PathBuf::from(&pair[1])),
            _ => return Err(usage.into()),
        }
    }
    if !remainder.is_empty() {
        return Err(usage.into());
    }
    let report = assemble(
        target,
        &root.ok_or(usage)?,
        &site.ok_or(usage)?,
        &out.ok_or(usage)?,
    )?;
    println!(
        "{}",
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}
