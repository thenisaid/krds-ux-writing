//! Source mapping: scripts/sync-prompts.js.
use crate::js::{self, SPACE};
use serde_json::{Value, json};
use std::path::Path;

const PRINCIPLES: [(&str, &str); 3] = [
    ("no-translation", "principles/no-translation/index.html"),
    ("core-info", "principles/core-info/index.html"),
    ("safety-net", "principles/safety-net/index.html"),
];

pub fn extract_snippets(library_html: &str, id: &str) -> Result<Vec<String>, String> {
    let pattern = format!(
        r#"<([A-Za-z0-9_]+)[^>]*{SPACE}data-principle="{}"[^>]*>(?s:.*?)</\1>"#,
        regex::escape(id)
    );
    let re = fancy_regex::Regex::new(&pattern).map_err(|error| format!("SyntaxError: {error}"))?;
    re.find_iter(library_html)
        .map(|found| {
            found
                .map(|m| m.as_str().to_owned())
                .map_err(|error| error.to_string())
        })
        .collect()
}
fn normalized_block(block: &str) -> String {
    js::re("<!-- auto-updated: [0-9]{4}-[0-9]{2}-[0-9]{2} -->")
        .replace_all(&block.replace("\r\n", "\n"), "<!-- auto-updated: DATE -->")
        .into_owned()
}
fn replace_dollars(replacement: &str, whole: &str, prefix: &str, suffix: &str) -> String {
    let mut result = String::new();
    let mut chars = replacement.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '$' {
            result.push(ch);
            continue;
        }
        match chars.peek() {
            Some('$') => {
                chars.next();
                result.push('$');
            }
            Some('&') => {
                chars.next();
                result.push_str(whole);
            }
            Some('`') => {
                chars.next();
                result.push_str(prefix);
            }
            Some('\'') => {
                chars.next();
                result.push_str(suffix);
            }
            _ => result.push('$'),
        }
    }
    result
}
pub fn replace_sync_block(
    target_html: &str,
    id: &str,
    snippets: &[String],
    date: &str,
) -> Result<Value, String> {
    let start = format!("<!-- sync:{id}:start -->");
    let end = format!("<!-- sync:{id}:end -->");
    let unchanged = |reason| json!({"html":target_html,"changed":false,"reason":reason});
    if !target_html.contains(&start) || !target_html.contains(&end) {
        return Ok(unchanged("missing-markers"));
    }
    let replacement = format!(
        "{start}\n      <!-- auto-updated: {date} -->\n      {}\n      {end}",
        snippets.join("\n      ")
    );
    let re = js::re(&format!(
        "{}(?s:.*?){}",
        regex::escape(&start),
        regex::escape(&end)
    ));
    let Some(current) = re.find(target_html) else {
        return Ok(unchanged("missing-markers"));
    };
    if normalized_block(current.as_str()) == normalized_block(&replacement) {
        return Ok(unchanged("no-change"));
    }
    let prefix = &target_html[..current.start()];
    let suffix = &target_html[current.end()..];
    let html = format!(
        "{prefix}{}{suffix}",
        replace_dollars(&replacement, current.as_str(), prefix, suffix)
    );
    Ok(json!({"html":html,"changed":true,"reason":"updated"}))
}
pub fn sync_prompt_files(options: &Value, root: &Path) -> Result<(usize, String, String), String> {
    let html = options
        .get("libraryHtml")
        .map(js::string)
        .unwrap_or_else(|| "undefined".into());
    let date = options
        .get("date")
        .map(js::string)
        .unwrap_or_else(|| chrono::Utc::now().format("%Y-%m-%d").to_string());
    let defaults = PRINCIPLES
        .iter()
        .map(|(id, file)| json!({"id":id,"file":file}))
        .collect::<Vec<_>>();
    let principles = options
        .get("principles")
        .and_then(Value::as_array)
        .unwrap_or(&defaults);
    let mut logs = Vec::new();
    let mut warns = Vec::new();
    let mut updated = 0;
    for principle in principles {
        let id = js::required_string(principle.get("id"), "value", "replace")?;
        let file = principle
            .get("file")
            .map(js::string)
            .unwrap_or_else(|| "undefined".into());
        let target = js::resolve(root, &file);
        let snippets = extract_snippets(&html, id)?;
        if !target.exists() {
            warns.push(format!("[{id}] target missing: {file} — skipping"));
            continue;
        }
        let target_html = js::read(&target)?;
        let result = replace_sync_block(&target_html, id, &snippets, &date)?;
        if result["reason"] == "missing-markers" {
            warns.push(format!("[{id}] sync markers missing in {file} — skipping"));
            continue;
        }
        if result["changed"] != true {
            logs.push(format!("[{id}] no change"));
            continue;
        }
        js::write(&target, result["html"].as_str().unwrap_or(""))?;
        if snippets.is_empty() {
            logs.push(format!("[{id}] cleared synced snippets in {file}"));
        } else {
            logs.push(format!(
                "[{id}] updated {file} ({} snippet{})",
                snippets.len(),
                if snippets.len() > 1 { "s" } else { "" }
            ));
        }
        updated += 1;
    }
    logs.push(format!("\nSync complete. {updated} file(s) updated."));
    Ok((
        updated,
        logs.join("\n") + "\n",
        if warns.is_empty() {
            String::new()
        } else {
            warns.join("\n") + "\n"
        },
    ))
}
pub fn run(root: &Path) -> Result<(String, String, i32), String> {
    run_with_date(root, None)
}

/// Execute with an explicit UTC date when a caller controls the clock, such as a recording replay.
/// Ordinary CLI execution delegates here without a date and uses the current UTC clock.
pub fn run_with_date(root: &Path, date: Option<&str>) -> Result<(String, String, i32), String> {
    let library = root.join("prompt-library.html");
    if !library.exists() {
        return Ok((
            "prompt-library.html not found — nothing to sync\n".into(),
            String::new(),
            0,
        ));
    }
    let html = js::read(&library)?;
    let mut options = json!({"libraryHtml":html});
    if let Some(date) = date {
        options["date"] = json!(date);
    }
    let (_, stdout, stderr) = sync_prompt_files(&options, root)?;
    Ok((stdout, stderr, 0))
}

/// Dynamic API adapter for recording the original function contracts.
pub fn api(name: &str, args: &[Value], root: &Path) -> Result<Value, String> {
    match name {
        "extractSnippets" => {
            let html = args
                .first()
                .map(js::string)
                .unwrap_or_else(|| "undefined".into());
            let id = js::required_string(args.get(1), "value", "replace")?;
            Ok(json!(extract_snippets(&html, id)?))
        }
        "replaceSyncBlock" => {
            let html = js::required_string(args.first(), "targetHtml", "includes")?;
            let options = args.get(1).unwrap_or(&Value::Null);
            let id = options
                .get("id")
                .map(js::string)
                .unwrap_or_else(|| "undefined".into());
            let start = format!("<!-- sync:{id}:start -->");
            let end = format!("<!-- sync:{id}:end -->");
            if !html.contains(&start) || !html.contains(&end) {
                return Ok(json!({"html":html,"changed":false,"reason":"missing-markers"}));
            }
            let snippets = options
                .get("snippets")
                .and_then(Value::as_array)
                .ok_or_else(|| {
                    if options.get("snippets").is_some_and(Value::is_null) {
                        "TypeError: Cannot read properties of null (reading 'join')".to_owned()
                    } else {
                        "TypeError: snippets.join is not a function".to_owned()
                    }
                })?;
            let snippets = snippets
                .iter()
                .map(|v| {
                    if v.is_null() {
                        String::new()
                    } else {
                        js::string(v)
                    }
                })
                .collect::<Vec<_>>();
            let date = options
                .get("date")
                .map(js::string)
                .unwrap_or_else(|| "undefined".into());
            replace_sync_block(html, &id, &snippets, &date)
        }
        "syncPromptFiles" => {
            let (updated, stdout, stderr) =
                sync_prompt_files(args.first().unwrap_or(&Value::Null), root)?;
            Ok(json!({"updated":updated,"stdout":stdout,"stderr":stderr}))
        }
        _ => Err(format!("unknown prompt function: {name}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matching_keeps_ascii_tags_backreferences_and_literal_ids() {
        let html = "<div data-principle=\"a.b\">한국😀</div><div data-principle=\"axb\">skip</div><ſ data-principle=\"a.b\">skip</ſ>";
        assert_eq!(
            extract_snippets(html, "a.b").unwrap(),
            ["<div data-principle=\"a.b\">한국😀</div>"]
        );
    }
    #[test]
    fn date_only_changes_keep_exact_crlf_bytes() {
        let html = "<!-- sync:a:start -->\r\n      <!-- auto-updated: 2000-01-01 -->\r\n      한국😀\r\n      <!-- sync:a:end -->";
        let result = replace_sync_block(html, "a", &["한국😀".into()], "2031-02-03").unwrap();
        assert_eq!(result["html"], html);
        assert_eq!(result["reason"], "no-change");
        assert_eq!(result["changed"], false);
    }
    #[test]
    fn replacement_expands_source_javascript_dollar_tokens() {
        let html = "head<!-- sync:a:start -->old<!-- sync:a:end -->tail";
        let result = replace_sync_block(html, "a", &["$& $` $' $$ $1".into()], "x").unwrap();
        assert_eq!(
            result["html"],
            "head<!-- sync:a:start -->\n      <!-- auto-updated: x -->\n      <!-- sync:a:start -->old<!-- sync:a:end --> head tail $ $1\n      <!-- sync:a:end -->tail"
        );
    }

    fn clock_fixture(label: &str) -> std::path::PathBuf {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target/clock-replay-tests")
            .join(format!(
                "{}-{label}-{}",
                std::process::id(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
        std::fs::create_dir_all(root.join("principles/no-translation")).unwrap();
        std::fs::write(
            root.join("prompt-library.html"),
            "<div data-principle=\"no-translation\">한국😀</div>",
        )
        .unwrap();
        std::fs::write(
            root.join("principles/no-translation/index.html"),
            "<!-- sync:no-translation:start -->old<!-- sync:no-translation:end -->",
        )
        .unwrap();
        root
    }

    #[test]
    fn explicit_replay_clock_changes_the_generated_date_without_changing_streams() {
        let mut previous = None;
        for date in ["2000-02-29", "2031-08-09"] {
            let root = clock_fixture(date);
            let result = super::run_with_date(&root, Some(date)).unwrap();
            let html =
                std::fs::read_to_string(root.join("principles/no-translation/index.html")).unwrap();
            assert!(html.contains(&format!("<!-- auto-updated: {date} -->")));
            assert!(html.contains("한국😀"));
            if let Some(previous) = &previous {
                assert_eq!(&result, previous);
            }
            previous = Some(result);
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn ordinary_cli_uses_the_current_utc_date() {
        let root = clock_fixture("current");
        let before = chrono::Utc::now().format("%Y-%m-%d").to_string();
        let (_, _, code) = super::run(&root).unwrap();
        let after = chrono::Utc::now().format("%Y-%m-%d").to_string();
        let html =
            std::fs::read_to_string(root.join("principles/no-translation/index.html")).unwrap();
        assert_eq!(code, 0);
        assert!(
            html.contains(&format!("<!-- auto-updated: {before} -->"))
                || html.contains(&format!("<!-- auto-updated: {after} -->"))
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
