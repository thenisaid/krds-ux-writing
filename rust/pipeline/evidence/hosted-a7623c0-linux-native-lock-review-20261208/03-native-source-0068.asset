//! Thin proof bridge to the real native CLI implementation.

#![forbid(unsafe_code)]

/// Port of `runCli` (`api.js:6`).
pub fn run_cli(input: serde_json::Value) -> Result<serde_json::Value, String> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let args = input["args"]
        .as_array()
        .ok_or("TypeError: input.args is not iterable")?
        .iter()
        .map(|a| {
            a.as_str()
                .map(str::to_owned)
                .ok_or("TypeError: argv must contain strings".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let cwd = input["cwd"]
        .as_str()
        .ok_or("TypeError: cwd must be a string")?;
    let stdin = STANDARD
        .decode(
            input["stdinBase64"]
                .as_str()
                .ok_or("TypeError: stdinBase64 must be a string")?,
        )
        .map_err(|e| format!("TypeError: {e}"))?;
    let output = krds_cli::port::run(&args, &stdin, false, std::path::Path::new(cwd));
    Ok(serde_json::json!({"status":output.exit_code,"stdout":output.stdout,"stderr":output.stderr}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bridge_runs_native_help() {
        let result = run_cli(serde_json::json!({"args":["--help"],"cwd":"/","stdinBase64":""}));
        assert!(result.is_ok());
        if let Ok(result) = result {
            assert_eq!(result["status"], 0);
            assert!(
                result["stdout"]
                    .as_str()
                    .is_some_and(|s| s.contains("KRDS UX Writing 린터"))
            );
        }
    }
}
