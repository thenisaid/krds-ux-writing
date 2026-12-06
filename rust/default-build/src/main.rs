#![forbid(unsafe_code)]

fn main() {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    match krds_default_build::run(&args) {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
