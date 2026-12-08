use std::path::PathBuf;

fn main() {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let source = if args.len() == 2 && args[0] == "--source" {
        Ok(PathBuf::from(&args[1]))
    } else if args.is_empty() {
        std::env::current_dir().map_err(|error| error.to_string())
    } else {
        Err("krds-npm-prepare [--source <complete Rust source>]".into())
    };
    let result = source.and_then(|source| krds_upstream_qualification::packaging::prepare(&source));
    match result {
        Ok(_) => {}
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
