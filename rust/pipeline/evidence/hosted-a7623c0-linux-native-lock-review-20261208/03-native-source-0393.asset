#![forbid(unsafe_code)]
use std::io::Write;
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let (stdout, stderr, code) = match krds_release::cli::run(&args) {
        Ok(output) => output,
        Err(error) => (String::new(), format!("krds-release: {error}\n"), 2),
    };
    let _ = std::io::stdout().write_all(stdout.as_bytes());
    let _ = std::io::stderr().write_all(stderr.as_bytes());
    std::process::exit(code);
}
