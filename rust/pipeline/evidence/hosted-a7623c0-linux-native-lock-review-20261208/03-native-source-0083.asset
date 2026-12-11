fn main() {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    match krds_default_build::bootstrap::run(&args) {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("Vercel build bootstrap: {error}");
            std::process::exit(1);
        }
    }
}
