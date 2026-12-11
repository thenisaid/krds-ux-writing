use std::io::{self, IsTerminal, Read, Write};

fn main() {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let is_tty = io::stdin().is_terminal();
    let has_inputs = args.iter().any(|a| !a.starts_with("--"));
    let help = args.iter().any(|a| a == "--help" || a == "-h");
    let mut stdin = Vec::new();
    if !help
        && !has_inputs
        && !is_tty
        && let Err(error) = io::stdin().read_to_end(&mut stdin)
    {
        let _ = writeln!(io::stderr(), "내부 오류: {error}");
        std::process::exit(1);
    }
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(error) => {
            let _ = writeln!(io::stderr(), "내부 오류: {error}");
            std::process::exit(1);
        }
    };
    let result = krds_cli::port::run(&args, &stdin, is_tty, &cwd);
    let written = io::stdout()
        .write_all(result.stdout.as_bytes())
        .and_then(|()| io::stderr().write_all(result.stderr.as_bytes()));
    std::process::exit(if written.is_ok() { result.exit_code } else { 1 });
}
