use crate::{get, output, read, text, trim};
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;

fn exists(files: &Map<String, Value>, file: &str) -> bool {
    files.contains_key(file)
        || files
            .keys()
            .any(|path| path.starts_with(&format!("{}/", file.trim_end_matches('/'))))
        || file == "."
}
fn collect(files: &Map<String, Value>, dir: &str, result: &mut Vec<String>) {
    if !exists(files, dir) {
        return;
    }
    let prefix = if dir == "." {
        String::new()
    } else {
        format!("{dir}/")
    };
    let names = files
        .keys()
        .filter_map(|file| file.strip_prefix(&prefix))
        .filter_map(|file| file.split('/').next())
        .map(|name| name.encode_utf16().collect::<Vec<_>>())
        .collect::<BTreeSet<_>>();
    for units in names {
        let name = String::from_utf16_lossy(&units);
        if ["node_modules", ".git", "lint.html"]
            .iter()
            .any(|ignore| name.contains(ignore))
        {
            continue;
        }
        let full = if dir == "." {
            name
        } else {
            format!("{dir}/{name}")
        };
        if files
            .keys()
            .any(|file| file.starts_with(&format!("{full}/")))
        {
            collect(files, &full, result);
        } else if [".md", ".txt", ".html"]
            .iter()
            .any(|extension| full.ends_with(extension))
        {
            result.push(full);
        }
    }
}
fn plain(input: &str) -> Result<Value, String> {
    let units = input.encode_utf16().collect::<Vec<_>>();
    let regex = regress::Regex::new("<[^>]+>").map_err(|e| e.to_string())?;
    let mut output = Vec::new();
    let mut last = 0;
    for item in regex.find_from_ucs2(&units, 0) {
        output.extend_from_slice(&units[last..item.start()]);
        output.push(32);
        last = item.end();
    }
    output.extend_from_slice(&units[last..]);
    let mut collapsed = Vec::new();
    let mut previous = false;
    for unit in output {
        if domain_core::port::values::is_js_space(unit) {
            if !previous {
                collapsed.push(32);
            }
            previous = true;
        } else {
            collapsed.push(unit);
            previous = false;
        }
    }
    Ok(domain_core::js::utf16_string(&collapsed))
}
pub fn scenario(input: &Value) -> Result<Value, String> {
    let env = get(input, "env");
    let target = trim(&crate::or(get(&env, "TARGET_FILE"), json!("")))?;
    let data = get(input, "files");
    let empty = Map::new();
    let files = data.as_object().unwrap_or(&empty);
    if !target.is_empty() && !exists(files, &target) {
        return Ok(output(
            String::new(),
            format!("❌ 대상 파일을 찾을 수 없습니다: {target}\n"),
            1,
            json!({}),
            json!([]),
        ));
    }
    let mut selected = Vec::new();
    if target.is_empty() {
        collect(files, ".", &mut selected);
    } else {
        selected.push(target.clone());
    }
    let mut stdout = String::new();
    let mut errors = 0;
    let mut warnings = 0;
    let mut issue_files = 0;
    for file in &selected {
        let result = files
            .get(file)
            .ok_or_else(|| "missing file".to_owned())
            .and_then(read)
            .and_then(|text| plain(&text))
            .and_then(|text| domain::port::lint(text, json!({"$undefined":true})));
        let Ok(result) = result else {
            continue;
        };
        if get(&get(&result, "summary"), "total").as_u64().unwrap_or(0) == 0 {
            continue;
        }
        let summary = get(&result, "summary");
        let file_errors = get(&summary, "errors").as_u64().unwrap_or(0);
        let file_warnings = get(&summary, "warnings").as_u64().unwrap_or(0);
        errors += file_errors;
        warnings += file_warnings;
        issue_files += 1;
        stdout.push_str(&format!(
            "\n📄 {file} — 점수: {}/100 (오류 {file_errors}, 경고 {file_warnings})\n",
            text(&get(&result, "score"))
        ));
        if let Some(issues) = get(&result, "issues").as_array() {
            for issue in issues.iter().take(10) {
                let icon = match get(issue, "severity").as_str() {
                    Some("error") => "❌",
                    Some("warning") => "⚠️",
                    Some("info") => "ℹ️",
                    _ => "undefined",
                };
                stdout.push_str(&format!(
                    "  {icon} [{}줄] [{}] \"{}\" → {}\n",
                    text(&get(issue, "line")),
                    text(&get(issue, "category")),
                    text(&get(issue, "match")),
                    text(&get(issue, "suggestion"))
                ));
            }
            if issues.len() > 10 {
                stdout.push_str(&format!("  ... 외 {}건\n", issues.len() - 10));
            }
        }
    }
    let mode = if target.is_empty() {
        "전체 저장소".into()
    } else {
        format!("단일 파일 ({target})")
    };
    stdout.push_str(&format!("\n{}\nKRDS UX 라이팅 린팅 완료\n검사 모드: {mode}\n검사 파일: {}개\n이슈 발생 파일: {issue_files}개\n총 오류: {errors}건 / 총 경고: {warnings}건\n","═".repeat(60),selected.len()));
    let mut writes = Map::new();
    if domain_core::port::values::truthy(&get(&env, "GITHUB_OUTPUT")) {
        writes.insert(
            text(&get(&env, "GITHUB_OUTPUT")),
            json!(format!(
                "total_errors={errors}\ntotal_warnings={warnings}\nissue_files={issue_files}\n"
            )),
        );
    }
    let stderr = if errors > 50 {
        format!("\n❌ 오류 {errors}건 초과 (임계값: 50). 검사를 실패로 처리합니다.\n")
    } else {
        String::new()
    };
    Ok(output(
        stdout,
        stderr,
        i32::from(errors > 50),
        Value::Object(writes),
        json!([]),
    ))
}
