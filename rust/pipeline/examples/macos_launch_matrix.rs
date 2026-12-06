//! Controlled same-binary launch observations; never inherit account settings.
use krds_pipeline::{
    Result, files,
    runner::{Runner, last_json},
};
use serde_json::{Value, json};
use std::{path::Path, time::Instant};

fn run() -> Result<Value> {
    if std::env::consts::OS != "macos" {
        return Err("macOS launch observations require macOS".into());
    }
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 4 {
        return Err("usage: macos_launch_matrix EXECUTABLE CWD PRIVATE_HOME NEW_OUT".into());
    }
    let executable = std::fs::canonicalize(&args[0]).map_err(|e| e.to_string())?;
    let cwd = std::fs::canonicalize(&args[1]).map_err(|e| e.to_string())?;
    let home = std::fs::canonicalize(&args[2]).map_err(|e| e.to_string())?;
    let mut runner = Runner::new(Path::new(&args[3]), None)?;
    let identity = ["USER", "LOGNAME", "__CF_USER_TEXT_ENCODING"];
    let context = [
        "XPC_SERVICE_NAME",
        "XPC_FLAGS",
        "__CFBundleIdentifier",
        "COMMAND_MODE",
    ];
    let both: Vec<_> = identity.iter().chain(context.iter()).copied().collect();
    let modes: [(&str, &[&str]); 5] = [
        ("cleared-first", &[]),
        ("identity-encoding", &identity),
        ("xpc-context", &context),
        ("identity-and-context", &both),
        ("cleared-last", &[]),
    ];
    let mut observations = Vec::new();
    for (name, keys) in modes {
        let mut command = runner.command(&files::p(&executable)?, &["--smoke".into()], &cwd)?;
        for key in ["HOME", "USERPROFILE", "TMPDIR", "TMP", "TEMP"] {
            command.env(key, &home);
        }
        let mut retained = Vec::new();
        for key in keys {
            if let Some(value) = std::env::var_os(key) {
                let value = value.to_str().ok_or("safe launch field is not Unicode")?;
                if value.len() > 256
                    || !value
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"._:-/".contains(&b))
                {
                    return Err("safe macOS launch field has an unexpected shape".into());
                }
                command.env(key, value);
                retained.push(json!({"name":key,"value_sha256":files::hash(value.as_bytes())}));
            }
        }
        let start = Instant::now();
        let output = runner.observe(name, &mut command)?;
        let smoke = last_json(&output).ok();
        let passed = output.exit_code == Some(0)
            && !output.timed_out
            && smoke.as_ref().is_some_and(|v| v["passed"] == true);
        observations.push(json!({"name":name,"passed":passed,"elapsed_ms":start.elapsed().as_millis(),
            "exit_code":output.exit_code,"stdout":output.stdout,"stderr":output.stderr,"smoke":smoke,
            "retained_launch_fields":retained,"original_gui_deadline_seconds":20}));
        files::json(
            &runner
                .out
                .join(format!("observation-{}.json", observations.len())),
            observations.last().ok_or("missing launch observation")?,
        )?;
    }
    let report = json!({"schema":"krds/macos-launch-observations@1","executable":executable,
        "executable_sha256":files::hash(&files::read(&executable)?),"cwd":cwd,"private_home":home,
        "environment":"same cleared runner environment; only explicit safe identity/XPC candidates varied; values represented by hashes",
        "observations":observations});
    files::json(&runner.out.join("launch-matrix.json"), &report)?;
    Ok(report)
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(report) => {
            println!("{report}");
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::from(2)
        }
    }
}
