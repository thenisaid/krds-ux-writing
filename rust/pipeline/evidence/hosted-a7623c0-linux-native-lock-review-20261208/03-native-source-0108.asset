#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args_os().skip(1).any(|arg| arg == "--smoke") {
        return krds_desktop::smoke::run();
    }
    krds_desktop::shell::run()
}
