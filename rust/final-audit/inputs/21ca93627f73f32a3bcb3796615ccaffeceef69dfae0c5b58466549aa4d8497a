use std::{io::Write, path::PathBuf};
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let name = args.first().map(String::as_str).unwrap_or("");
    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    match krds_web_common_tooling::run_tool(name, args.get(1..).unwrap_or(&[]), &root) {
        Ok((out, err, code)) => {
            let _ = std::io::stdout().write_all(out.as_bytes());
            let _ = std::io::stderr().write_all(err.as_bytes());
            std::process::exit(code);
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
