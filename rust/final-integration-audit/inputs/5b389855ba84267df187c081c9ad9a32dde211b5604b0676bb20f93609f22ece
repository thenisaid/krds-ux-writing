use std::io::Write;
fn main() {
    let mut args: Vec<_> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    if args.is_empty() {
        eprintln!("사용법: krds-tools <도구명> [옵션]");
        std::process::exit(2);
    }
    let name = args.remove(0);
    let root = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    let result = krds_tools_core::run_tool(&name, &args, &root);
    match result {
        Ok((stdout, stderr, code)) => {
            let _ = std::io::stdout().write_all(stdout.as_bytes());
            let _ = std::io::stderr().write_all(stderr.as_bytes());
            std::process::exit(code);
        }
        Err(error) => {
            let tool = std::path::Path::new(&name)
                .file_stem()
                .and_then(|name| name.to_str())
                .unwrap_or(&name);
            let diagnostic = krds_tools_core::diagnostics::uncaught(tool, &root, &error);
            let _ = std::io::stderr().write_all(diagnostic.as_bytes());
            std::process::exit(1);
        }
    }
}
