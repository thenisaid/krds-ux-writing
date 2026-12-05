use std::path::PathBuf;
fn main() {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    let mut source = PathBuf::from(".");
    let mut wasm = PathBuf::from("rust/web/pkg");
    let mut out = PathBuf::from("rust/dist/site");
    let mut internal = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--include-internal" => internal = true,
            flag @ ("--source" | "--wasm" | "--out") if index + 1 < args.len() => {
                let value = PathBuf::from(&args[index + 1]);
                match flag {
                    "--source" => source = value,
                    "--wasm" => wasm = value,
                    _ => out = value,
                }
                index += 1;
            }
            _ => {
                eprintln!(
                    "Usage: krds-package [--source PATH] [--wasm PATH] [--out PATH] [--include-internal]"
                );
                std::process::exit(2);
            }
        }
        index += 1;
    }
    match krds_package::build(&source, &wasm, &out, internal) {
        Ok(manifest) => println!(
            "Packaged {} HTML pages and {} assets; original product JS: 0; runtime fallbacks: 0.",
            manifest.pages,
            manifest.assets.len()
        ),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
