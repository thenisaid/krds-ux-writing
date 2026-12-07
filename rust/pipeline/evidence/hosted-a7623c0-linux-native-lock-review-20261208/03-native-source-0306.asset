use std::{io::Write, path::PathBuf};

fn main() {
    let mut raw_args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let mut root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if raw_args.first().map(|arg| arg.as_os_str()) == Some(std::ffi::OsStr::new("--root"))
        && raw_args.len() >= 2
    {
        root = PathBuf::from(raw_args.remove(1));
        raw_args.remove(0);
    }
    // OWL and Chrome ignore extra argv. The switch only recognizes ASCII
    // local/cloud and its rejected mode is never interpolated into the output.
    let mut args = raw_args
        .into_iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    if args.is_empty() {
        eprintln!(
            "Usage: krds-native-support [--root ROOT] <export-owl|switch-ai-mode|verify-real-chrome> [args]"
        );
        std::process::exit(1);
    }
    let name = args.remove(0);
    match native_support::port::run_tool(&name, &args, &root) {
        Ok((stdout, stderr, status)) => {
            let _ = std::io::stdout().write_all(stdout.as_bytes());
            let _ = std::io::stderr().write_all(stderr.as_bytes());
            std::process::exit(status);
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
