use crate::{checked_get, get, or, output, text, trim_units};
use domain_core::port::values::{string_units, truthy, value_string};
use serde_json::{Value, json};

pub fn parse_int(value: &Value) -> f64 {
    let value = or(value.clone(), json!("0"));
    let raw = text(&value);
    let raw = raw.trim_start_matches(|c: char| domain_core::port::values::is_js_space(c as u16));
    let (sign, raw) = if let Some(rest) = raw.strip_prefix('-') {
        (-1.0, rest)
    } else {
        (1.0, raw.strip_prefix('+').unwrap_or(raw))
    };
    if raw.starts_with("0x") || raw.starts_with("0X") {
        let mut result = 0.0;
        let mut any = false;
        for c in raw[2..].chars() {
            let Some(digit) = c.to_digit(16) else { break };
            result = result * 16.0 + f64::from(digit);
            any = true;
        }
        return if any { result * sign } else { f64::NAN };
    }
    let end = raw.bytes().take_while(u8::is_ascii_digit).count();
    if end == 0 {
        return f64::NAN;
    }
    raw[..end].parse::<f64>().unwrap_or(f64::INFINITY) * sign
}
fn number(value: f64) -> String {
    domain_core::js::number_to_string(value)
}

pub fn body(env: &Value) -> Result<Value, String> {
    let new = parse_int(&get(env, "LINT_NEW_ERRORS"));
    let existing = parse_int(&get(env, "LINT_EXISTING_ERRORS"));
    let warnings = parse_int(&get(env, "LINT_TOTAL_WARNINGS"));
    let fail = parse_int(&get(env, "LINT_FAIL_COUNT"));
    let files = parse_int(&get(env, "LINT_FILE_COUNT"));
    let crashed = get(env, "LINT_OUTCOME") == "failure" && new == 0.0;
    let icon = if new > 0.0 || crashed {
        "❌"
    } else if warnings > 0.0 {
        "⚠️"
    } else {
        "✅"
    };
    let status = if crashed {
        "린트 단계가 비정상 종료되어 판정할 수 없음 — 워크플로 로그 확인 필요".into()
    } else if new > 0.0 {
        format!(
            "이 PR 이 새로 만든 오류 **{}건** — 머지 전 수정 필요",
            number(new)
        )
    } else if warnings > 0.0 {
        format!(
            "신규 오류 없음 (경고 **{}건** — 검토 권장)",
            number(warnings)
        )
    } else {
        "신규 오류 없음".into()
    };
    let mut lines = vec![
        format!("## {icon} KRDS UX 라이팅 린팅 결과"),
        String::new(),
        "| 항목 | 결과 |".into(),
        "|------|------|".into(),
        format!("| 검사 파일 수 | {}개 |", number(files)),
        format!(
            "| 신규 오류 (이 PR 이 만든 것, 게이트 기준) | {}건 |",
            number(new)
        ),
        format!(
            "| 기존 오류 (base 에 이미 있음, 참고) | {}건 |",
            number(existing)
        ),
        format!("| 경고 | {}건 |", number(warnings)),
    ];
    if fail > 0.0 {
        lines.push(format!("| 비교 불가(FAIL) 파일 | {}개 |", number(fail)));
    }
    lines.push(format!("| 상태 | {status} |"));
    lines.push(String::new());
    let report = or(get(env, "LINT_REPORT"), json!(""));
    if truthy(&report) && domain_core::js::string_units(&report).is_none() {
        return Err("TypeError: report.trim is not a function".into());
    }
    let mut report = string_units(&report)?;
    if report.len() > 50000 {
        report.truncate(50000);
        report.extend("\n\n... (길이 제한으로 이하 생략)".encode_utf16());
    }
    let report = trim_units(&value_string(&report))?;
    let mut units = lines.join("\n").encode_utf16().collect::<Vec<_>>();
    units.push(10);
    if !report.is_empty() {
        units.extend("<details>\n<summary>📋 상세 결과 펼치기 (파일별 기존/신규, 신규 오류만 나열)</summary>\n\n".encode_utf16());
        units.extend(report);
        units.extend("\n\n</details>\n\n".encode_utf16());
    }
    units.extend("> 📖 [KRDS UX 라이팅 가이드](https://thenisaid.github.io/krds-ux-writing/) · [린터 도구](https://thenisaid.github.io/krds-ux-writing/lint.html)\n> 🤖 \u{0060}@krds/cli\u{0060} (bin/krds-lint) — 파일별 base 대비 신규 오류만 게이트합니다. [IND-182](/IND/issues/IND-182)".encode_utf16());
    let mut full = "<!-- krds-lint-comment -->\n"
        .encode_utf16()
        .collect::<Vec<_>>();
    full.extend(units);
    Ok(value_string(&full))
}

pub fn scenario(input: &Value) -> Result<Value, String> {
    let body = body(&get(input, "env"))?;
    let context = or(
        get(input, "context"),
        json!({"repo":{"owner":"owner","repo":"krds"},"issue":{"number":42}}),
    );
    let repo = checked_get(&context, "repo")?;
    let owner = checked_get(&repo, "owner")?;
    let name = checked_get(&repo, "repo")?;
    let issue = checked_get(&checked_get(&context, "issue")?, "number")?;
    let mut effects =
        vec![json!({"op":"listComments","args":{"owner":owner,"repo":name,"issue_number":issue}})];
    let comments = or(get(input, "comments"), json!([]));
    let comments = comments
        .as_array()
        .ok_or("TypeError: comments.find is not a function")?;
    let mut existing = None;
    for comment in comments {
        let user = checked_get(comment, "user")?;
        if checked_get(&user, "type")? == "Bot" {
            let previous = get(comment, "body");
            if domain_core::port::values::is_nullish(&previous) {
                return checked_get(&previous, "includes").map(|_| Value::Null);
            }
            let previous = previous
                .as_str()
                .ok_or("TypeError: c.body.includes is not a function")?;
            if previous.contains("<!-- krds-lint-comment -->") {
                existing = Some(comment);
                break;
            }
        }
    }
    let stdout = if let Some(existing) = existing {
        effects.push(json!({"op":"updateComment","args":{"owner":owner,"repo":name,"comment_id":get(existing,"id"),"body":body}}));
        "기존 KRDS 린팅 코멘트를 업데이트했습니다.\n"
    } else {
        effects.push(json!({"op":"createComment","args":{"owner":owner,"repo":name,"issue_number":issue,"body":body}}));
        "새 KRDS 린팅 코멘트를 게시했습니다.\n"
    };
    Ok(output(
        stdout.into(),
        String::new(),
        0,
        json!({}),
        json!(effects),
    ))
}
