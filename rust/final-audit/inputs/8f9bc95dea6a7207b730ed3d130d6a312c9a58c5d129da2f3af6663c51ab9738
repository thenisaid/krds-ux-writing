//! Proof bridge to the actual Rust domain, with the recording tool's clock.
#![forbid(unsafe_code)]
mod pinned;
use domain::tool;
use serde_json::{Value, json};

pub fn parse(md: Value) -> Result<Value, String> {
    tool::parse(md)
}
pub fn merge_entries(entries: Value) -> Result<Value, String> {
    tool::merge_entries(entries)
}
pub fn build_output(options: Value) -> Result<Value, String> {
    tool::build_output(options, &tool::utc_date_from_millis(pinned::now_ms())?)
}
pub fn build_browser_bundle(output: Value) -> Result<Value, String> {
    tool::build_browser_bundle(output)
}

pub fn run_extract_case(input: Value) -> Result<Value, String> {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .ok_or("Error: missing fixture root")?
        .join("domain-reference/extract/source");
    let output_path = input["outputPath"].as_str().map_or_else(
        || source.join("jargon-dictionary.json"),
        std::path::PathBuf::from,
    );
    let browser_path = input["browserOutputPath"].as_str().map_or_else(
        || source.join("jargon-dictionary.js"),
        std::path::PathBuf::from,
    );
    let date = tool::utc_date_from_millis(pinned::now_ms())?;
    let mut stdout = String::new();
    let mut stderr = String::new();
    let mut writes = Vec::new();
    let mut events = Vec::new();
    let run = (|| -> Result<Value, String> {
        let plan = tool::sync_plan(
            &input,
            &date,
            &output_path.to_string_lossy(),
            &browser_path.to_string_lossy(),
            tool::native::read_existing_output(&output_path),
            tool::native::read_existing_text(&browser_path),
        )?;
        if plan.dry_run {
            stdout = plan.json.clone() + "\n";
            events.push(json!(["stdout", stdout]));
        } else {
            for (changed, path, contents) in [
                (plan.json_changed, &plan.output_path, &plan.json),
                (plan.browser_changed, &plan.browser_path, &plan.browser),
            ] {
                if changed {
                    events.push(json!(["write", path, "utf8"]));
                    if input["writeErrorAt"].as_u64() == Some(writes.len() as u64 + 1) {
                        let value = &input["writeError"];
                        let message = if domain_core::port::values::truthy(value) {
                            String::from_utf16_lossy(&domain_core::port::values::string_units(
                                value,
                            )?)
                        } else {
                            "쓰기 실패 😀".to_owned()
                        };
                        return Err(format!("Error: {message}"));
                    }
                    writes.push(json!({"filePath":path,"contents":contents,"encoding":"utf8"}));
                }
            }
        }
        for line in plan.logs()? {
            stderr.push_str(&line);
            events.push(json!(["stderr", line]));
        }
        Ok(plan.result)
    })();
    Ok(match run {
        Ok(result) => {
            json!({"result":result,"stdout":stdout,"stderr":stderr,"writes":writes,"events":events})
        }
        Err(error) => {
            json!({"error":error,"stdout":stdout,"stderr":stderr,"writes":writes,"events":events})
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bridge_uses_the_domain_and_recording_clock() {
        let output = build_output(json!({"entries":[]}));
        assert!(output.is_ok());
        if let Ok(output) = output {
            assert!(output["generated"].as_str().is_some_and(|s| s.len() == 10));
        }
        let merged = merge_entries(
            json!([{"banned":"~귀하","alt":"AB"},{"banned":"귀하","alt":"😀","context":"맥락"}]),
        );
        assert!(merged.is_ok());
        if let Ok(merged) = merged {
            assert_eq!(merged[0]["alt"], "😀");
        }
    }
}
