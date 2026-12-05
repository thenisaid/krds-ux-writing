//! Product behavior, independent of the browser. Offsets are UTF-16 code units.
use regex::Regex;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const HISTORY_TTL_MS: f64 = 30.0 * 24.0 * 60.0 * 60.0 * 1000.0;

pub fn js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n'
            | '\u{000b}'
            | '\u{000c}'
            | '\r'
            | ' '
            | '\u{00a0}'
            | '\u{1680}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    ) || ('\u{2000}'..='\u{200a}').contains(&c)
}
pub fn trim(s: &str) -> &str {
    s.trim_matches(js_space)
}
pub fn len(s: &str) -> usize {
    s.encode_utf16().count()
}
pub fn slice(s: &str, start: isize, end: Option<isize>) -> String {
    let units: Vec<_> = s.encode_utf16().collect();
    let n = units.len() as isize;
    let index = |v: isize| if v < 0 { (n + v).max(0) } else { v.min(n) } as usize;
    let a = index(start);
    let b = index(end.unwrap_or(n));
    String::from_utf16_lossy(&units[a..b.max(a)])
}
pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
pub fn escape_html(s: &str) -> String {
    escape(s).replace('"', "&quot;")
}
pub fn escape_generator(s: &str) -> String {
    escape_html(s).replace('\'', "&#39;")
}
pub fn escape_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
pub fn string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|v| {
                if v.is_null() {
                    String::new()
                } else {
                    string(v)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
        _ => v.to_string(),
    }
}
pub fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty(),
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        _ => true,
    }
}
pub fn number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => {
            let s = trim(s);
            if s.is_empty() {
                return 0.0;
            }
            if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
                return u64::from_str_radix(h, 16).map_or(f64::NAN, |n| n as f64);
            }
            s.parse().unwrap_or(f64::NAN)
        }
        Some(Value::Array(a)) => number(Some(&Value::String(string(&Value::Array(a.clone()))))),
        _ => f64::NAN,
    }
}
pub fn numeric(n: f64) -> Value {
    if n.is_finite() && n.fract() == 0.0 && n >= i64::MIN as f64 && n < i64::MAX as f64 {
        json!(n as i64)
    } else {
        json!(n)
    }
}
pub fn issues(result: &Value) -> &[Value] {
    result
        .get("issues")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}
pub fn effective_issues(all: &[Value], exceptions: &[Value]) -> Vec<Value> {
    all.iter()
        .filter(|i| !exceptions.iter().any(|e| e.get("term") == i.get("match")))
        .cloned()
        .collect()
}
pub fn summary(all: &[Value]) -> Value {
    json!({"total":all.len(), "errors":all.iter().filter(|v| text(v,"severity")=="error").count(), "warnings":all.iter().filter(|v| text(v,"severity")=="warning").count(), "infos":all.iter().filter(|v| text(v,"severity")=="info").count()})
}
pub fn effective_result(result: &Value, all: &[Value]) -> Value {
    json!({"score":result.get("score").cloned().unwrap_or(Value::Null),"summary":summary(all),"issues":all})
}
pub fn pick_primary(s: &str) -> String {
    let s = if let Some(t) = s.strip_prefix('→') {
        t.trim_start_matches(js_space)
    } else {
        s
    };
    let s = trim(s);
    let mut depth = 0usize;
    for (idx, ch) in s.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            '/' | ',' if depth == 0 => return trim(&s[..idx]).to_owned(),
            _ => {}
        }
    }
    s.to_owned()
}
pub fn particle(s: &str, p: &str) -> String {
    let last = s.chars().rev().find(|c| ('가'..='힣').contains(c));
    let Some(c) = last else { return p.into() };
    let jong = (c as u32 - '가' as u32) % 28;
    let result = if matches!(p, "로" | "으로") {
        if jong == 0 || jong == 8 {
            "로"
        } else {
            "으로"
        }
    } else if jong != 0 {
        match p {
            "가" => "이",
            "를" => "을",
            "는" => "은",
            "와" => "과",
            _ => p,
        }
    } else {
        match p {
            "이" => "가",
            "을" => "를",
            "은" => "는",
            "과" => "와",
            _ => p,
        }
    };
    result.into()
}
pub fn trailing_particle(text: &str, start: isize) -> String {
    let source = slice(text, start, None);
    ["으로", "가", "를", "는", "로", "와", "이", "을", "은", "과"]
        .into_iter()
        .find(|p| source.starts_with(p))
        .unwrap_or("")
        .into()
}
pub fn improve(text_source: &str, all: &[Value]) -> (String, bool) {
    let jargon: Vec<_> = all
        .iter()
        .filter(|i| {
            text(i, "type") == "admin-jargon"
                && !text(i, "match").is_empty()
                && !text(i, "suggestion").is_empty()
        })
        .collect();
    if jargon.is_empty() {
        return (String::new(), false);
    }
    let mut lines: Vec<_> = text_source.split('\n').map(str::to_owned).collect();
    let mut by_line: BTreeMap<usize, Vec<(usize, String, String)>> = BTreeMap::new();
    for i in jargon {
        let line = number(i.get("line"));
        let col = number(i.get("col"));
        let matched = text(i, "match");
        let replacement = pick_primary(text(i, "suggestion"));
        if !line.is_finite()
            || !col.is_finite()
            || line < 1.0
            || col < 1.0
            || matched.is_empty()
            || replacement.is_empty()
        {
            continue;
        }
        if line.fract() != 0.0 {
            continue;
        }
        by_line.entry(line as usize - 1).or_default().push((
            col as usize - 1,
            matched.into(),
            replacement,
        ));
    }
    for (line, mut changes) in by_line {
        let Some(target) = lines.get_mut(line) else {
            continue;
        };
        changes.sort_by_key(|change| std::cmp::Reverse(change.0));
        for (start, matched, replacement) in changes {
            if start > len(target)
                || slice(
                    target,
                    start as isize,
                    Some((start + len(&matched)) as isize),
                ) != matched
            {
                continue;
            }
            let p = trailing_particle(target, (start + len(&matched)) as isize);
            let fixed = particle(&replacement, &p);
            *target = slice(target, 0, Some(start as isize))
                + &replacement
                + &fixed
                + &slice(target, (start + len(&matched) + len(&p)) as isize, None);
        }
    }
    (lines.join("\n"), true)
}
pub fn highlighted(source: &str, all: &[Value]) -> String {
    source
        .split('\n')
        .enumerate()
        .map(|(idx, line)| {
            let mut selected: Vec<_> = all
                .iter()
                .filter(|i| number(i.get("line")) == (idx + 1) as f64)
                .collect();
            selected.sort_by(|a, b| number(a.get("col")).total_cmp(&number(b.get("col"))));
            let mut result = String::new();
            let mut pos = 0isize;
            for i in selected {
                let start = number(i.get("col")) as isize - 1;
                let end = start + len(text(i, "match")) as isize;
                if start < pos {
                    continue;
                }
                result.push_str(&escape_html(&slice(line, pos, Some(start))));
                result.push_str(&format!(
                    "<mark class=\"hl-{}\" title=\"{}\">{}</mark>",
                    text(i, "severity"),
                    escape_attr(text(i, "message")),
                    escape_html(&slice(line, start, Some(end)))
                ));
                pos = end;
            }
            result.push_str(&escape_html(&slice(line, pos, None)));
            result
        })
        .collect::<Vec<_>>()
        .join("\n")
}
pub fn csv(all: &[Value]) -> String {
    let mut rows = vec![
        ["줄", "열", "심각도", "카테고리", "메시지", "검출어", "제안"]
            .map(str::to_owned)
            .to_vec(),
    ];
    for i in all {
        rows.push(
            [
                "line",
                "col",
                "severity",
                "category",
                "message",
                "match",
                "suggestion",
            ]
            .map(|key| i.get(key).map_or("undefined".into(), string))
            .to_vec(),
        );
    }
    "\u{feff}".to_owned()
        + &rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|c| format!("\"{}\"", c.replace('"', "\"\"")))
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .collect::<Vec<_>>()
            .join("\n")
}
pub fn cli_fallback(result: &Value) -> String {
    if !result.is_object() && !result.is_array() {
        return String::new();
    }
    let n = |v: Option<&Value>| {
        numeric(if v.is_some_and(truthy) {
            number(v)
        } else {
            0.0
        })
        .to_string()
    };
    let sum = &result["summary"];
    let all = issues(result);
    let mut lines = vec![
        "KRDS UX Writing 검사 결과".into(),
        format!("품질 점수: {}/100", n(result.get("score"))),
        format!(
            "오류: {} / 경고: {} / 안내: {}",
            n(sum.get("errors")),
            n(sum.get("warnings")),
            n(sum.get("infos"))
        ),
        String::new(),
    ];
    if all.is_empty() {
        lines.push("이슈 없음".into());
        return lines.join("\n");
    }
    for (idx, i) in all.iter().enumerate() {
        if !i.is_object() && !i.is_array() {
            continue;
        }
        let severity = if truthy(&i["severity"]) {
            string(&i["severity"])
        } else {
            "info".into()
        };
        lines.push(format!(
            "{}. [{}] {}줄 {}열",
            idx + 1,
            severity,
            n(i.get("line")),
            n(i.get("col"))
        ));
        for (label, key) in [
            ("카테고리", "category"),
            ("메시지", "message"),
            ("검출어", "match"),
            ("제안", "suggestion"),
        ] {
            lines.push(format!(
                "{label}: {}",
                if truthy(&i[key]) {
                    string(&i[key])
                } else {
                    String::new()
                }
            ));
        }
        lines.push(String::new());
    }
    let joined = lines.join("\n");
    trim(&joined).to_owned()
}
pub fn history(entries: &Value, now: f64) -> (Value, bool) {
    let Some(all) = entries.as_array() else {
        return (json!([]), false);
    };
    let mut dirty = false;
    let mut out = Vec::new();
    for e in all {
        if !e.is_object() && !e.is_array() {
            dirty = true;
            continue;
        }
        let full = e
            .get("fullText")
            .and_then(Value::as_str)
            .or_else(|| e.get("text").and_then(Value::as_str))
            .unwrap_or("");
        if full.is_empty() {
            dirty = true;
            continue;
        }
        let mut saved = number(e.get("savedAt"));
        if !saved.is_finite() {
            saved = now;
            dirty = true;
        }
        if now - saved > HISTORY_TTL_MS {
            dirty = true;
            continue;
        }
        let preview = e
            .get("text")
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| slice(full, 0, Some(80)));
        let score = number(e.get("score"));
        let count = number(e.get("issueCount"));
        out.push(json!({"date":text(e,"date"),"savedAt":numeric(saved),"score":numeric(if score.is_finite(){score}else{0.0}),"text":preview,"fullText":full,"issueCount":numeric(if count.is_finite(){count}else{0.0})}));
    }
    out.truncate(5);
    (Value::Array(out), dirty)
}
pub fn modes() -> Value {
    serde_json::from_str(include_str!("../assets/modes.json")).unwrap_or(Value::Null)
}
pub fn agency_samples() -> Value {
    serde_json::from_str(include_str!("../assets/agency-samples.json")).unwrap_or(Value::Null)
}
pub fn mode_config(mode: &str) -> Value {
    let all = modes();
    all.get(mode)
        .or_else(|| all.get("guide-draft"))
        .cloned()
        .unwrap_or(Value::Null)
}
pub fn output_heading(agency: &str, mode: &str) -> String {
    format!(
        "{} {}",
        if agency.is_empty() { "기관" } else { agency },
        text(&mode_config(mode), "outputSuffix")
    )
}
pub fn mode_samples(mode: &str, agency: &str) -> Value {
    match mode {
        "rewrite" => json!([
            "귀하의 신청서가 정상적으로 접수되었음을 알려드립니다.",
            "상기 내용을 확인 후 다음 단계로 진행하시기 바랍니다.",
            "처리 결과는 추후 별도 통지 예정입니다."
        ]),
        "message-pack" => json!([
            "ERROR 4023: 인증 실패. 다시 시도해 주세요.",
            "신청이 완료되었습니다. 감사합니다!",
            "검색 결과가 없습니다."
        ]),
        "tone-adjust" => json!([
            "반드시 확인하여야 합니다.",
            "빠르게 처리해 드리겠습니다.",
            "감사합니다! 잘하셨습니다."
        ]),
        _ => {
            let all = agency_samples();
            if matches!(mode, "guide-draft" | "derivative-guide") {
                all.get(agency)
                    .or_else(|| all.get("기타공공기관"))
                    .cloned()
                    .unwrap_or(json!([]))
            } else {
                all["기타공공기관"].clone()
            }
        }
    }
}
fn re(pattern: &str) -> Option<Regex> {
    Regex::new(pattern).ok()
}
fn matches(pattern: &str, source: &str) -> bool {
    re(pattern).is_some_and(|r| r.is_match(source))
}
fn replace(pattern: &str, source: &str, to: &str) -> String {
    re(pattern).map_or_else(|| source.into(), |r| r.replace_all(source, to).into_owned())
}
const WS: &str = r"[\t\n\x0B\x0C\r \u{00A0}\u{1680}\u{2000}-\u{200A}\u{2028}\u{2029}\u{202F}\u{205F}\u{3000}\u{FEFF}]";
pub fn review_text(source: &str) -> String {
    let source = replace(r"```[\s\S]*?```", source, "\n");
    let mut out = Vec::new();
    for line in source.split('\n') {
        let t = trim(line);
        if t.is_empty()
            || t.starts_with("```")
            || t.starts_with('🚫')
            || matches(&format!(r"^(샘플 텍스트|원문 텍스트){WS}*[0-9]+{WS}*:"), t)
            || matches(&format!(r"^[-*]{WS}*(현재|원문|문제){WS}*:"), t)
            || matches(&format!(r"^\|[-:|{}]+\|$", &WS[1..WS.len() - 1]), t)
        {
            continue;
        }
        if t.starts_with('✅') {
            out.push(replace(&format!(r"^✅{WS}*(개선:?)?{WS}*"), t, ""));
            continue;
        }
        if t.starts_with('|') {
            let mut cells: Vec<_> = t.split('|').map(trim).filter(|s| !s.is_empty()).collect();
            if cells.is_empty() {
                continue;
            }
            if matches(
                &format!(r"^(현재|원문|문제|(?i-u:before)|(?i-u:b){WS}*\(현재\))"),
                cells[0],
            ) || cells.len() >= 3
            {
                cells.remove(0);
            }
            if !cells.is_empty() {
                out.push(cells.join(" "));
            }
            continue;
        }
        let mut normalized = t.to_owned();
        for pattern in [
            format!(r"^#+{WS}*"),
            format!(r"^\*\*구조:\*\*{WS}*"),
            format!(r"^개선:{WS}*"),
            format!(r"^권장{WS}*문안:{WS}*"),
            format!(r"^추천{WS}*문안:{WS}*"),
            format!(r"^최종{WS}*문안:{WS}*"),
            format!(r"^-{WS}*"),
        ] {
            normalized = replace(&pattern, &normalized, "");
        }
        if normalized.is_empty() || matches(r"^(현재 표현|원문|문제|샘플 텍스트)", &normalized)
        {
            continue;
        }
        out.push(normalized);
    }
    trim(&out.join("\n")).to_owned()
}
pub fn long_sentences(source: &str) -> usize {
    source
        .split(['.', '!', '?', '\n'])
        .map(|s| replace(&format!("{WS}+"), s, " "))
        .filter(|s| len(trim(s)) > 72)
        .count()
}
pub fn quality_gates(result: &Value, source: &str, mode: &str) -> Value {
    quality_gates_with_long(result, source, mode, long_sentences(source))
}
pub fn quality_gates_with_long(result: &Value, source: &str, mode: &str, long: usize) -> Value {
    let all = issues(result);
    let count = |types: &[&str]| {
        all.iter()
            .filter(|i| types.contains(&text(i, "type")))
            .count()
    };
    let jargon = count(&["admin-jargon"]);
    let distilled = count(&["double-passive", "subjective-adverb", "noun-chain"]);
    let safety = count(&["standalone-error-retry", "error-code-standalone"]);
    let voice = count(&["excessive-honorific", "forbidden-char-excl"]);
    let action = matches(
        r"(확인해 주세요|입력해 주세요|다시 .* 주세요|문의해 주세요|선택해 주세요|눌러 주세요|이용해 주세요)",
        source,
    );
    let structure = matches("(상황|이유|다음 행동)", source);
    let emoji = source
        .chars()
        .filter(|c| ('\u{1f300}'..='\u{1faff}').contains(c))
        .count();
    json!([
      {"label":"무번역","status":if jargon==0{"통과"}else{"보완 필요"},"description":if jargon==0{"행정어·금지 표현이 자동 검사에서 잡히지 않았습니다.".to_owned()}else{format!("행정어·금지 표현이 {jargon}건 남아 있습니다.")},"action":"기관 내부 용어도 가능한 한 일상어로 다시 풀어 쓰세요."},
      {"label":"정보핵심화","status":if distilled==0&&long==0{"통과"}else if distilled<=2&&long<=1{"주의"}else{"보완 필요"},"description":if distilled==0&&long==0{"장문·군더더기 표현 위험이 크지 않습니다.".to_owned()}else{format!("군더더기 패턴 {distilled}건, 긴 문장 {long}개가 보입니다.")},"action":"결론을 앞에 두고, 한 문장에 한 판단만 남기세요."},
      {"label":"심리적 안전망","status":if safety==0&&(action||structure||matches!(mode,"rewrite"|"tone-adjust")){"통과"}else if safety==0{"주의"}else{"보완 필요"},"description":if safety==0{if action||structure{"다음 행동 신호가 포함되어 있습니다.".to_owned()}else{"직접적인 오류 구조 표지는 적지만 재시도형 금지 패턴은 없습니다.".to_owned()}}else{format!("상황·행동이 부족한 오류 패턴이 {safety}건 있습니다.")},"action":"오류·완료 문구에는 상황, 이유, 다음 행동을 분리해 적으세요."},
      {"label":"보이스·톤","status":if voice==0&&emoji==0{"통과"}else if voice<=1&&emoji==0{"주의"}else{"보완 필요"},"description":if voice==0&&emoji==0{"과잉 존칭, 과도한 감탄 표현이 자동 검사에서 보이지 않습니다.".to_owned()}else{format!("톤 일관성을 해치는 표현이 감지됐습니다. (과잉 존칭 {voice}건, 이모지 {emoji}개)")},"action":"기관 보이스는 유지하되 과잉 존칭, 감탄, 칭찬 표현은 줄이세요."}
    ])
}
pub fn sse_data(line: &str) -> Option<String> {
    trim(line)
        .strip_prefix("data:")
        .map(|s| s.strip_prefix(' ').unwrap_or(s).into())
}
pub fn fallback_markdown(agency: &str, mode: &str) -> String {
    let (title, body) = match mode {
        "rewrite" => (
            "UX Writing 재작성안",
            "## 1. 재작성 대상 요약\n\n- 현재 문장을 KRDS 기준으로 다시 정리해야 합니다.\n\n## 2. Before / After\n\n| 원문 | 권장 문안 | 적용 원칙 |\n|---|---|---|\n| ... | ... | 무번역 / 정보핵심화 |\n\n## 3. 최종 권장 문안\n\n- ...\n",
        ),
        "message-pack" => (
            "상태 메시지 개선안",
            "## 1. 오류 메시지\n\n- 상황: ...\n- 이유: ...\n- 다음 행동: ...\n\n## 2. 완료 메시지\n\n- 완료 사실: ...\n- 다음 일정: ...\n\n## 3. 빈 상태 / 로딩\n\n- 빈 상태: ...\n- 로딩: ...\n",
        ),
        "tone-adjust" => (
            "톤 조정안",
            "## 1. 현재 톤 진단\n\n- 현재 문장의 어조를 짧게 설명합니다.\n\n## 2. 조정 방향\n\n- 유지할 요소: ...\n- 바꿀 요소: ...\n\n## 3. 권장 문안\n\n- ...\n",
        ),
        "derivative-guide" => (
            "Layer 3 파생 가이드 초안",
            "## 1. 핵심 서비스 흐름\n\n- 흐름 1: ...\n- 흐름 2: ...\n- 흐름 3: ...\n\n## 2. 전문용어 추가 사전\n\n| 원어 | 대체어 | 맥락 |\n|---|---|---|\n| ... | ... | ... |\n\n## 3. 톤 기준 / 오류 시나리오 / 체크리스트\n\n- ...\n",
        ),
        _ => (
            "UX Writing 기본 가이드라인",
            "## 1. 무번역 원칙\n\n- [ ] 행정 용어를 시민 언어로 전환했는가?\n\n## 2. 정보핵심화 원칙\n\n- [ ] 불필요한 수식어를 제거했는가?\n\n## 3. 심리적 안전망 원칙\n\n- [ ] 오류 메시지에 다음 행동을 명시했는가?\n",
        ),
    };
    format!("# {agency} {title} (기본 양식)\n\n{body}")
}
pub fn plaintext(source: &str) -> String {
    format!(
        "<pre style=\"white-space:pre-wrap;word-break:break-word;\">{}</pre>",
        escape_generator(source)
    )
}

#[derive(Debug)]
struct Unwrapped;
impl markdown_it::NodeValue for Unwrapped {
    fn render(&self, node: &markdown_it::Node, renderer: &mut dyn markdown_it::Renderer) {
        renderer.contents(&node.children);
    }
}
struct JsInlineWhitespace;
impl markdown_it::parser::core::CoreRule for JsInlineWhitespace {
    fn run(root: &mut markdown_it::Node, _: &markdown_it::MarkdownIt) {
        root.walk_mut(|node, _| {
            if let Some(inline) = node.cast_mut::<markdown_it::parser::inline::InlineRoot>() {
                let source = std::mem::take(&mut inline.content);
                let left = source.len() - source.trim_start_matches(js_space).len();
                inline.content = trim(&source).to_owned();
                // Source maps are not emitted, but retain valid byte positions
                // when JS whitespace precedes an inline block.
                for (offset, original) in &mut inline.mapping {
                    if *offset < left {
                        *original += left - *offset;
                        *offset = 0;
                    } else {
                        *offset -= left;
                    }
                }
            }
        });
    }
}
pub fn markdown(source: &str) -> String {
    use markdown_it::plugins::{cmark, extra};
    let mut parser = markdown_it::MarkdownIt::new();
    cmark::add(&mut parser);
    extra::tables::add(&mut parser);
    extra::strikethrough::add(&mut parser);
    parser
        .add_rule::<JsInlineWhitespace>()
        .after::<markdown_it::parser::block::builtin::BlockParserRule>()
        .before::<markdown_it::parser::inline::builtin::InlineParserRule>();
    // html:false and linkify:false: no HTML or linkify plugins are registered.
    let mut root = parser.parse(source);
    root.walk_mut(|node, _| {
        if node.is::<cmark::inline::newline::Softbreak>() {
            node.replace(cmark::inline::newline::Hardbreak);
        } else if node.is::<cmark::inline::link::Link>()
            || node.is::<extra::strikethrough::Strikethrough>()
        {
            node.replace(Unwrapped);
        } else if node.is::<cmark::inline::image::Image>() {
            node.children.clear();
            node.replace(Unwrapped);
        }
    });
    root.render()
}
pub fn standalone_html(agency: &str, mode: &str, content: &str, date: &str) -> String {
    include_str!("../assets/standalone.html")
        .trim_end_matches('\n')
        .replace(
            "__TITLE__",
            &escape_generator(&output_heading(agency, mode)),
        )
        .replace("__DATE__", date)
        .replace("__CONTENT__", content)
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct DomNode {
    #[serde(rename = "className")]
    pub class_name: String,
    pub text: String,
    #[serde(skip)]
    pub units: Option<Vec<u16>>,
    pub html: String,
    pub children: Vec<DomNode>,
    #[serde(skip)]
    pub tag: String,
}
impl DomNode {
    pub fn new(tag: &str, class: &str, text: &str) -> Self {
        Self {
            tag: tag.into(),
            class_name: class.into(),
            text: text.into(),
            units: None,
            html: String::new(),
            children: Vec::new(),
        }
    }
    pub fn child(&mut self, tag: &str, class: &str, text: &str) {
        self.children.push(Self::new(tag, class, text));
    }
    pub fn child_units(&mut self, tag: &str, class: &str, units: Vec<u16>) {
        let mut node = Self::new(tag, class, "");
        match String::from_utf16(&units) {
            Ok(text) => node.text = text,
            Err(_) => node.units = Some(units),
        }
        self.children.push(node);
    }
}
pub fn offline_result(result: &Value, exceptions: &[Value]) -> DomNode {
    let mut panel = DomNode::new("div", "", "");
    let all = issues(result);
    let visible = effective_issues(all, exceptions);
    let exempt = all.len() - visible.len();
    let counts = summary(&visible);
    let mut sum = DomNode::new("div", "summary", "");
    sum.child(
        "div",
        "score",
        &format!(
            "품질 점수 {}/100{}",
            string(&result["score"]),
            if exempt > 0 {
                " (예외 적용 전 원본 값)"
            } else {
                ""
            }
        ),
    );
    sum.child(
        "div",
        "counts",
        &format!(
            "총 {}건 (오류 {} · 경고 {} · 안내 {}){}",
            visible.len(),
            counts["errors"],
            counts["warnings"],
            counts["infos"],
            if exempt > 0 {
                format!(" · 기관 승인 예외 {exempt}건 제외")
            } else {
                String::new()
            }
        ),
    );
    panel.children.push(sum);
    if all.is_empty() {
        panel.child("p", "empty-state", "발견된 이슈가 없습니다.");
        return panel;
    }
    let mut list = DomNode::new("ul", "issue-list", "");
    for issue in all {
        let severity = text(issue, "severity");
        let exception = exceptions
            .iter()
            .rev()
            .find(|e| e.get("term") == issue.get("match"));
        let mut item = DomNode::new(
            "li",
            &format!(
                "issue issue-{severity}{}",
                if exception.is_some() {
                    " issue-exempt"
                } else {
                    ""
                }
            ),
            "",
        );
        let label = match severity {
            "error" => "오류",
            "warning" => "경고",
            "info" => "안내",
            s => s,
        };
        item.child(
            "span",
            if exception.is_some() {
                "badge badge-exempt"
            } else {
                "badge"
            },
            if exception.is_some() {
                "기관 승인 예외"
            } else {
                label
            },
        );
        item.child(
            "span",
            "loc",
            &format!("{}행 {}열", string(&issue["line"]), string(&issue["col"])),
        );
        item.child("span", "category", text(issue, "category"));
        item.child_units("p", "message", crate::text::field(issue, "message"));
        if let Some(e) = exception {
            item.child_units(
                "p",
                "suggestion exempt-note",
                crate::text::format(
                    "승인 근거: {} ({} · {}, 재검토일 {})",
                    &[
                        crate::text::field(e, "rationale"),
                        crate::text::field(e, "agencyName"),
                        crate::text::field(e, "approver"),
                        crate::text::field(e, "reviewDate"),
                    ],
                ),
            );
        } else if !crate::text::field(issue, "suggestion").is_empty() {
            item.child_units("p", "suggestion", crate::text::field(issue, "suggestion"));
        }
        list.children.push(item);
    }
    panel.children.push(list);
    panel
}
pub fn rulepack_status(result: &Value, offline: bool) -> DomNode {
    let mut panel = DomNode::new("div", "", "");
    if result["valid"].as_bool() == Some(true) {
        let d = &result["data"];
        panel.child_units(
            "p",
            if offline {
                "success"
            } else {
                "rulepack-status-success"
            },
            crate::text::format(
                "적용됨: {} Rule Pack (버전 {}, 승인 예외 용어 {}건)",
                &[
                    crate::text::field(d, "agencyName"),
                    crate::text::string(&d["version"]),
                    crate::text::units(&d["entries"].as_array().map_or(0, Vec::len).to_string()),
                ],
            ),
        );
        return panel;
    }
    panel.child(
        "p",
        if offline {
            "error"
        } else {
            "rulepack-status-error"
        },
        "Rule Pack 적용 실패:",
    );
    let mut list = DomNode::new("ul", if offline { "" } else { "rulepack-status-list" }, "");
    for error in result["errors"].as_array().map_or(&[][..], Vec::as_slice) {
        list.child_units("li", "", crate::text::from_value(error).unwrap_or_default());
    }
    panel.children.push(list);
    panel
}
pub fn characterize_offline(input: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(input).map_err(|e| format!("SyntaxError: {e}"))?;
    let result = match text(&v, "fn") {
        "renderResult" => offline_result(
            &v["args"][0],
            v["exceptions"].as_array().map_or(&[][..], Vec::as_slice),
        ),
        "renderEmpty" => {
            let mut node = DomNode::new("div", "", "");
            node.child("p", "empty-state", v["args"][0].as_str().unwrap_or(""));
            node
        }
        "renderRulePackStatus" => rulepack_status(&v["args"][0], true),
        _ => return Err("TypeError: unknown reference function".into()),
    };
    serde_json::to_string(&result).map_err(|e| e.to_string())
}

pub fn characterize_generator(input: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(input).map_err(|e| format!("SyntaxError: {e}"))?;
    let a = &v["args"];
    let result = match text(&v, "fn") {
        "escapeHtml" => json!(escape_generator(&string(&a[0]))),
        "getOutputHeading" => json!(output_heading(
            a[0].as_str().unwrap_or(""),
            a[1].as_str().unwrap_or("")
        )),
        "getModeSamples" => mode_samples(text_arg(a, 0), text_arg(a, 1)),
        "extractReviewText" => json!(review_text(text_arg(a, 0))),
        "countLongSentences" => json!(long_sentences(text_arg(a, 0))),
        "evaluateQualityGates" => quality_gates(&a[0], text_arg(a, 1), text_arg(a, 2)),
        "getFallbackMarkdown" => json!(fallback_markdown(text_arg(a, 0), text_arg(a, 1))),
        "getSseDataPayload" => json!(sse_data(text_arg(a, 0))),
        "modes" => modes(),
        "types" => agency_samples(),
        _ => {
            return Err(format!(
                "TypeError: unknown reference function {}",
                text(&v, "fn")
            ));
        }
    };
    serde_json::to_string(&result).map_err(|e| e.to_string())
}
fn text_arg(args: &Value, index: usize) -> &str {
    args.get(index).and_then(Value::as_str).unwrap_or("")
}
pub fn characterize_lint(input: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(input).map_err(|e| format!("SyntaxError: {e}"))?;
    let a = &v["args"];
    let result = match text(&v, "fn") {
        "escapeHtml" => json!(escape_html(&string(&a[0]))),
        "escapeAttr" => json!(escape_attr(&string(&a[0]))),
        "pickPrimarySuggestion" => json!(pick_primary(text_arg(a, 0))),
        "correctParticleForReplacement" => json!(particle(text_arg(a, 0), text_arg(a, 1))),
        "readTrailingParticle" => {
            json!(trailing_particle(text_arg(a, 0), number(a.get(1)) as isize))
        }
        "renderImproved" => {
            let (s, shown) = improve(text_arg(a, 0), a[1].as_array().map_or(&[], Vec::as_slice));
            json!({"text":s,"display":if shown{"block"}else{"none"}})
        }
        "renderHighlight" => {
            let all: &[Value] = a[1].as_array().map_or(&[], Vec::as_slice);
            json!({"html":if all.is_empty(){String::new()}else{highlighted(text_arg(a,0),all)},"display":if all.is_empty(){"none"}else{"block"}})
        }
        "buildCliFallback" => json!(cli_fallback(&a[0])),
        "buildEffectiveResult" => {
            effective_result(&a[0], a[1].as_array().map_or(&[], Vec::as_slice))
        }
        "readHistory" => history(&a[0], number(a.get(1))).0,
        _ => {
            return Err(format!(
                "TypeError: unknown reference function {}",
                text(&v, "fn")
            ));
        }
    };
    serde_json::to_string(&result).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn korean_emoji_offsets_and_exact_match_guard() {
        let issue = json!({"type":"admin-jargon","match":"귀하","suggestion":"→ 신청자 / 사용자","line":1,"col":4});
        assert_eq!(
            improve("😀 귀하가 신청합니다.", std::slice::from_ref(&issue)).0,
            "😀 신청자가 신청합니다."
        );
        assert_eq!(
            improve("😀 변경가 신청합니다.", &[issue]).0,
            "😀 변경가 신청합니다."
        );
        assert_eq!(len("😀가"), 3);
    }
    #[test]
    fn particles_and_bracketed_alternatives() {
        assert_eq!(
            pick_primary("→ 신청자(민원, 신청) / 사용자"),
            "신청자(민원, 신청)"
        );
        assert_eq!(particle("서울", "으로"), "로");
        assert_eq!(particle("기록", "로"), "으로");
        assert_eq!(particle("😀test", "은"), "은");
    }
    #[test]
    fn streaming_lines_and_js_whitespace() {
        assert_eq!(
            sse_data("\r data:{\"type\":\"done\"}\r"),
            Some("{\"type\":\"done\"}".into())
        );
        assert_eq!(sse_data(":keepalive"), None);
        assert_eq!(trim("\u{0085}가\u{0085}"), "\u{0085}가\u{0085}");
    }
    #[test]
    fn history_expiry_is_strict_and_invalid_record_does_not_survive() {
        let now = HISTORY_TTL_MS + 10.0;
        let (h, dirty) = history(
            &json!([{"fullText":"한글😀","savedAt":10,"score":80}, {"fullText":"기한 초과","savedAt":9},null]),
            now,
        );
        assert_eq!(h.as_array().map(Vec::len), Some(1));
        assert!(dirty);
    }
    #[test]
    fn review_discards_sources_and_code_fences() {
        assert_eq!(
            review_text(
                "# 제목\n🚫 나쁜 문장\n```js\n귀하\n```\n| 원문 | 신청자 | 원칙 |\n✅ 개선: 확인해 주세요"
            ),
            "제목\n신청자 원칙\n확인해 주세요"
        );
    }
}
