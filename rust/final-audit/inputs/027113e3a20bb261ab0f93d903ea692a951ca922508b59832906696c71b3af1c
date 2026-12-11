//! Temporary proof bindings; production callers use native_support directly.

#![forbid(unsafe_code)]

/// Port of `switchAi` (`api-switch.js:5`).
pub fn switch_ai(input: serde_json::Value) -> Result<serde_json::Value, String> {
    // The reference facade invokes bash through spawnSync. Keep the OS argv
    // failure at this temporary boundary; the production tool never spawns bash.
    let limits: serde_json::Value =
        serde_json::from_str(include_str!("../../../assets/process-limits.json"))
            .map_err(|e| e.to_string())?;
    let limit = limits["arg_max"].as_u64().ok_or("ARG_MAX asset missing")? as usize;
    for step in input["steps"].as_array().into_iter().flatten() {
        let bytes: usize = step
            .as_array()
            .into_iter()
            .flatten()
            .map(|arg| arg.as_str().map(|s| s.len() + 1).unwrap_or(0))
            .sum();
        if bytes > limit {
            return Err("spawnSync bash E2BIG".into());
        }
    }
    native_support::port::switch_ai(&input)
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_original_process_record_including_launcher_error_matches() {
        let records = include_str!("../cases.jsonl");
        assert!(!records.is_empty());
        for (index, line) in records.lines().enumerate() {
            let record: serde_json::Value = serde_json::from_str(line).unwrap();
            let actual = super::switch_ai(record["args"][0].clone());
            if let Some(error) = record["error"].as_str() {
                assert_eq!(actual.unwrap_err(), error, "case {index}");
            } else {
                assert_eq!(
                    actual.unwrap().to_string(),
                    record["ok"].to_string(),
                    "case {index}"
                );
            }
        }
    }
}
