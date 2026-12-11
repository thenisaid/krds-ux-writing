//! The original fail-closed multiset comparison and PR formatting.
use crate::{get, js_text, number, sanitize, truthy};
use domain_core::port::values::{string_units, value_string};
use indexmap::IndexMap;
use serde_json::{Value, json};

fn invalid(reason: Value) -> Value {
    json!({"ok":false,"reason":reason})
}
pub fn parse_result(text: &Value, exit: &Value) -> Result<Value, String> {
    let parsed = match crate::json::parse(text) {
        Ok(parsed) => parsed,
        Err(error) => {
            let mut reason: Vec<_> = "린트 결과(JSON) 파싱 실패 또는 출력 절단 — SyntaxError: "
                .encode_utf16()
                .collect();
            reason.extend(error.into_iter().take(80));
            return Ok(invalid(value_string(&reason)));
        }
    };
    let summary = get(&parsed, "summary");
    let errors = get(&summary, "errors");
    let warnings = get(&summary, "warnings");
    let issues = get(&parsed, "issues");
    let integer = |v: &Value| {
        domain_core::js::as_number(v).is_some_and(|n| n.is_finite() && n.fract() == 0.0)
    };
    if !truthy(&summary) || !integer(&errors) || !integer(&warnings) || !issues.is_array() {
        return Ok(invalid(json!(
            "린트 결과에 summary/issues 가 없거나 형식이 다릅니다"
        )));
    }
    let error_issues: Vec<_> = issues
        .as_array()
        .into_iter()
        .flatten()
        .filter(|issue| get(issue, "severity") == "error")
        .cloned()
        .collect();
    if error_issues.len() as f64 != number(&errors) {
        return Ok(invalid(json!(format!(
            "린트 결과 불일치 — summary 오류 {}건, issues 오류 {}건",
            js_text(&errors),
            error_issues.len()
        ))));
    }
    if let Some(exit) = domain_core::js::as_number(exit) {
        if exit > 1.0 {
            return Ok(invalid(json!(format!(
                "린터 비정상 종료 (exit {})",
                domain_core::js::number_to_string(exit)
            ))));
        }
        if exit == 1.0 && number(&errors) == 0.0 {
            return Ok(invalid(json!(
                "린터 exit 1 이지만 오류 0건으로 보고됨 (결과 불일치)"
            )));
        }
        if exit == 0.0 && number(&errors) > 0.0 {
            return Ok(invalid(json!(format!(
                "린터 exit 0 이지만 오류 {}건으로 보고됨 (결과 불일치)",
                js_text(&errors)
            ))));
        }
    }
    let score = get(&parsed, "score");
    Ok(
        json!({"ok":true,"errorIssues":error_issues,"warnings":warnings,"score":if domain_core::js::is_undefined(&score){json!(100)}else{score}}),
    )
}
pub fn issue_key(issue: &Value) -> Result<Value, String> {
    let mut key = string_units(&get(issue, "category"))?;
    key.push(0);
    key.extend(string_units(&get(issue, "match"))?);
    Ok(value_string(&key))
}
pub fn diff(base: &Value, pr: &Value) -> Result<Value, String> {
    let base = base
        .as_array()
        .ok_or_else(|| "TypeError: baseErrors.forEach is not a function".to_owned())?;
    let pr = pr
        .as_array()
        .ok_or_else(|| "TypeError: prErrors.forEach is not a function".to_owned())?;
    let mut counts: IndexMap<Vec<u16>, usize> = IndexMap::new();
    let mut lists: IndexMap<Vec<u16>, Vec<Value>> = IndexMap::new();
    for issue in base {
        *counts.entry(string_units(&issue_key(issue)?)?).or_default() += 1;
    }
    for issue in pr {
        lists
            .entry(string_units(&issue_key(issue)?)?)
            .or_default()
            .push(issue.clone());
    }
    let mut new_issues = Vec::new();
    for (key, list) in &lists {
        let count = counts.get(key).copied().unwrap_or(0);
        if list.len() > count {
            new_issues.extend_from_slice(&list[count..]);
        }
    }
    let fixed: usize = counts
        .iter()
        .map(|(key, count)| count.saturating_sub(lists.get(key).map_or(0, Vec::len)))
        .sum();
    domain_core::js::sort(&mut new_issues, |a, b| {
        let delta = number(&get(a, "line")) - number(&get(b, "line"));
        if delta != 0.0 && !delta.is_nan() {
            delta
        } else {
            number(&get(a, "col")) - number(&get(b, "col"))
        }
    });
    let new_errors = new_issues.len();
    Ok(
        json!({"newIssues":new_issues,"newErrors":new_errors,"existingErrors":pr.len()-new_errors,"fixedErrors":fixed}),
    )
}
pub fn fail(reason: Value) -> Value {
    json!({"status":"FAIL","reason":reason,"newErrors":1,"existingErrors":0,"fixedErrors":0,"errors":1,"warnings":0,"score":0,"newIssues":[]})
}
pub fn evaluate(input: &Value) -> Result<Value, String> {
    let pr = parse_result(&get(input, "prText"), &get(input, "prExit"))?;
    if get(&pr, "ok") != true {
        return Ok(fail(json!(format!(
            "PR 쪽 {}",
            js_text(&get(&pr, "reason"))
        ))));
    }
    let mut base = json!([]);
    if !truthy(&get(input, "isNewFile")) {
        let parsed = parse_result(&get(input, "baseText"), &get(input, "baseExit"))?;
        if get(&parsed, "ok") != true {
            return Ok(fail(json!(format!(
                "base 쪽 비교 불가 — {}",
                js_text(&get(&parsed, "reason"))
            ))));
        }
        base = get(&parsed, "errorIssues");
    }
    let issues = get(&pr, "errorIssues");
    let mut result = diff(&base, &issues)?;
    let mut out = json!({"status":"OK","reason":"","newErrors":get(&result,"newErrors"),"existingErrors":get(&result,"existingErrors"),"fixedErrors":get(&result,"fixedErrors"),"errors":issues.as_array().map_or(0,Vec::len),"warnings":get(&pr,"warnings"),"score":get(&pr,"score")});
    out["newIssues"] = result["newIssues"].take();
    Ok(out)
}
pub fn format_detail(file: &Value, result: &Value) -> Result<Value, String> {
    if get(result, "status") == "FAIL" {
        return Ok(json!(format!(
            "### `{}`\n> ❌ {}\n\n",
            sanitize(file),
            sanitize(&get(result, "reason"))
        )));
    }
    if get(result, "newErrors") == 0 {
        return Ok(json!(""));
    }
    let mut lines = vec![format!(
        "### `{}` — 신규 오류 {}건 (기존 {}건)",
        sanitize(file),
        js_text(&get(result, "newErrors")),
        js_text(&get(result, "existingErrors"))
    )];
    let issues = get(result, "newIssues");
    let issues = issues
        .as_array()
        .ok_or_else(|| "TypeError: result.newIssues.slice is not a function".to_owned())?;
    for issue in issues.iter().take(15) {
        let line = get(issue, "line");
        lines.push(format!(
            "❌ [{}줄] [{}] `{}` {}",
            if truthy(&line) {
                js_text(&line)
            } else {
                "-".into()
            },
            sanitize(&get(issue, "category")),
            sanitize(&get(issue, "match")),
            sanitize(&get(issue, "suggestion"))
        ));
    }
    if issues.len() > 15 {
        lines.push(format!("... 외 {}건 더", issues.len() - 15));
    }
    Ok(json!(lines.join("\n") + "\n\n"))
}
pub fn format_line(result: &Value) -> String {
    ["status", "newErrors", "existingErrors", "warnings", "score"]
        .iter()
        .map(|key| {
            let v = get(result, key);
            if v.is_null() || domain_core::js::is_undefined(&v) {
                String::new()
            } else {
                js_text(&v)
            }
        })
        .chain(std::iter::once(sanitize(&get(result, "reason"))))
        .collect::<Vec<_>>()
        .join("|")
}
pub fn run(
    args: &[String],
    state: &mut crate::ScriptState,
) -> Result<(String, String, i32), String> {
    let mut opts = serde_json::Map::new();
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--new-file" {
            opts.insert("newFile".into(), json!(true));
        } else if [
            "--pr",
            "--pr-exit",
            "--base",
            "--base-exit",
            "--file",
            "--md-out",
        ]
        .contains(&args[index].as_str())
            && index + 1 < args.len()
        {
            let key = match args[index].as_str() {
                "--pr-exit" => "prExit",
                "--base-exit" => "baseExit",
                "--md-out" => "mdOut",
                other => &other[2..],
            };
            opts.insert(key.into(), json!(args[index + 1]));
            index += 1;
        } else {
            return Ok(usage());
        }
        index += 1;
    }
    let opts = Value::Object(opts);
    let pr = get(&opts, "pr");
    let base = get(&opts, "base");
    let new_file = truthy(&get(&opts, "newFile"));
    if !truthy(&pr) || (!new_file && !truthy(&base)) {
        return Ok(usage());
    }
    let result = match state.read_text(&js_text(&pr)) {
        Ok(pr) => {
            let exit = |v: &Value| {
                let n = number(v);
                if !domain_core::js::is_undefined(v) && v != "" && n.is_finite() && n.fract() == 0.0
                {
                    domain_core::js::number(n)
                } else {
                    domain_core::js::undefined()
                }
            };
            evaluate(
                &json!({"prText":pr,"prExit":exit(&get(&opts,"prExit")),"isNewFile":new_file,"baseText":if new_file{Value::Null}else{state.read_text(&js_text(&base)).map(Value::String).unwrap_or(Value::Null)},"baseExit":exit(&get(&opts,"baseExit"))}),
            )?
        }
        Err(_) => fail(json!("PR 쪽 린트 결과 파일을 읽지 못했습니다")),
    };
    let md = get(&opts, "mdOut");
    if truthy(&md) {
        let file = get(&opts, "file");
        let detail = format_detail(&if truthy(&file) { file } else { pr }, &result)?;
        if detail != "" {
            state.append(&js_text(&md), &js_text(&detail))?;
        }
    }
    Ok((format_line(&result) + "\n", String::new(), 0))
}
fn usage() -> (String, String, i32) {
    (String::new(),"사용법: lint-delta.js --pr <json> --pr-exit <n> (--base <json> --base-exit <n> | --new-file) [--file <경로>] [--md-out <파일>]\n".into(),2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn errors_are_not_cancelled_between_multiset_keys() {
        let old = json!([{ "category":"A","match":"귀하"},{"category":"A","match":"귀하"}]);
        let new = json!([{ "category":"A","match":"귀하"},{"category":"B","match":"금일"}]);
        let result = diff(&old, &new);
        assert!(result.is_ok());
        let result = result.unwrap_or(Value::Null);
        assert_eq!(result["newErrors"], 1);
        assert_eq!(result["fixedErrors"], 1);
    }
}
