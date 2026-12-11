use krds_desktop_diagnostic::{Options, run};
use std::process::ExitCode;

fn main() -> ExitCode {
    let result = Options::parse(std::env::args_os().collect()).and_then(|options| {
        let Some(options) = options else {
            println!("Usage: krds-desktop-diagnostic --binary <already-built executable> --out <fresh directory> [--cwd <launch directory>] [--tool-bin <pipeline tool directory>]");
            return Ok(true);
        };
        let report = run(&options)?;
        println!("Native launch diagnostic: completed={}, initial_passed={:?}, all_conditions_passed={}; exact evidence in the requested output directory",
            report.completed, report.initial_passed, report.all_conditions_passed);
        Ok(report.completed && report.initial_passed == Some(true) && report.all_conditions_passed)
    });
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("Native launch diagnostic error: {error}");
            ExitCode::from(2)
        }
    }
}
