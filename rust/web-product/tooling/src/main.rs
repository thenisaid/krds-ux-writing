use std::{
    io::{self, Write},
    path::PathBuf,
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
    let mut args = raw_args
        .into_iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    let name = if args.is_empty() {
        "--help".to_owned()
    } else {
        args.remove(0)
    };
    let result = if name == "--help" {
        krds_product_tooling::run_tool("build-offline-app", &["--help".into()], &root)
    } else {
        krds_product_tooling::run_tool(&name, &args, &root)
    };
    match result {
        Ok((stdout, stderr, code)) => {
            let _ = io::stdout().write_all(stdout.as_bytes());
            let _ = io::stderr().write_all(stderr.as_bytes());
            std::process::exit(code);
        }
        Err(error) => {
            let _ = writeln!(io::stderr(), "Error: {error}");
            std::process::exit(1);
        }
    }
}
