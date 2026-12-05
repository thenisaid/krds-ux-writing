fn main() {
    let args: Result<Vec<_>, _> = std::env::args_os()
        .skip(1)
        .map(|a| a.into_string())
        .collect();
    let result = args
        .map_err(|_| "non-UTF-8 validation argument".to_owned())
        .and_then(|args| krds_pipeline::cli::run(&args));
    match result {
        Ok(value) => {
            println!("{value}");
        }
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    }
}
