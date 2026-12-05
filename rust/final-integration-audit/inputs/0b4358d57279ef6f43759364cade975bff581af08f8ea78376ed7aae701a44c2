//! One native command replaces every authored maintenance script.
#![forbid(unsafe_code)]
use std::{
    io::Write,
    path::{Path, PathBuf},
};

fn main() {
    let mut raw_args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let mut root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if raw_args.first().map(|arg| arg.as_os_str()) == Some(std::ffi::OsStr::new("--root"))
        && raw_args.len() >= 2
    {
        root = PathBuf::from(raw_args.remove(1));
        raw_args.remove(0);
    }
    // Node decodes invalid UTF-8 argv with replacement. The two Python tools
    // ignore argv; the shell mode only compares fixed ASCII names and never
    // prints the rejected value. Preserve that behavior without env::args panic.
    let mut args = raw_args
        .into_iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    if args.is_empty() {
        eprintln!("사용법: krds-tools [--root PATH] <도구명> [옵션]");
        std::process::exit(2);
    }
    let name = args.remove(0);
    let tool = Path::new(&name)
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or(&name);
    if ["ci-summary", "ci-deploy-summary", "ci-deploy-capture"].contains(&tool) {
        let (stdout, stderr, code) = krds_ci_core::run_tool_bytes(tool, &args, &root)
            .unwrap_or_else(|error| {
                (
                    Vec::new(),
                    krds_tools_core::diagnostics::uncaught(tool, &root, &error).into_bytes(),
                    1,
                )
            });
        let _ = std::io::stdout().write_all(&stdout);
        let _ = std::io::stderr().write_all(&stderr);
        std::process::exit(code);
    }
    let output = match tool {
        "principles-lint" => krds_quality_core::run_tool(&args, &root),
        "extract-jargon" => domain::port::run_tool(tool, &args, &root),
        "sync-site-nav" | "sync-prompts" => krds_web_common_tooling::run_tool(tool, &args, &root),
        "build-offline-app" | "verify-offline-app-bundle" | "verify-release-manifest" => {
            krds_product_tooling::run_tool(tool, &args, &root)
        }
        "export-owl" | "switch-ai-mode" | "verify-real-chrome" => {
            native_support::port::run_tool(tool, &args, &root)
        }
        "ci-manual" | "ci-comment" | "lint-delta-run" | "ci-changed-files" | "ci-summary"
        | "ci-sync-commit" | "ci-deploy-capture" | "ci-deploy-summary" => {
            krds_ci_core::run_tool(tool, &args, &root)
        }
        _ => krds_tools_core::run_tool(tool, &args, &root),
    };
    let (stdout, stderr, code) = match output {
        Ok(output) => output,
        Err(error) => (
            String::new(),
            krds_tools_core::diagnostics::uncaught(tool, &root, &error),
            1,
        ),
    };
    let _ = std::io::stdout().write_all(stdout.as_bytes());
    let _ = std::io::stderr().write_all(stderr.as_bytes());
    std::process::exit(code);
}
