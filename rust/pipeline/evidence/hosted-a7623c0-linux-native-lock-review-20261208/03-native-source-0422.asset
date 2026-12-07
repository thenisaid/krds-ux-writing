//! Faithful shared generation utilities; JavaScript UTF-16 string semantics.
#![forbid(unsafe_code)]
use crate::js;
use serde_json::{Value, json};
use url::Url;
fn missing() -> Value {
    js::undefined()
}
fn property(value: &Value, key: &str) -> Value {
    if let Some(map) = value.as_object() {
        return map.get(key).cloned().unwrap_or_else(missing);
    }
    if let Some(array) = value.as_array() {
        if key == "length" {
            return Value::from(array.len());
        }
        return key
            .parse::<usize>()
            .ok()
            .and_then(|i| array.get(i))
            .cloned()
            .unwrap_or_else(missing);
    }
    if let Some(units) = js::string_units(value) {
        if key == "length" {
            return Value::from(units.len());
        }
        return key
            .parse::<usize>()
            .ok()
            .and_then(|i| units.get(i))
            .map(|u| js::utf16_string(&[*u]))
            .unwrap_or_else(missing);
    }
    missing()
}
fn truthy(value: &Value) -> bool {
    if value.is_null() || js::is_undefined(value) {
        return false;
    }
    if let Some(n) = js::as_number(value) {
        return n != 0.0 && !n.is_nan();
    }
    if let Some(s) = js::string_units(value) {
        return !s.is_empty();
    }
    !matches!(value, Value::Bool(false))
}
fn units(value: &Value) -> Vec<u16> {
    if let Some(s) = js::string_units(value) {
        return s;
    }
    let text = if js::is_undefined(value) {
        "undefined".into()
    } else if let Some(n) = js::as_number(value) {
        js::number_to_string(n)
    } else {
        match value {
            Value::Null => "null".into(),
            Value::Bool(b) => b.to_string(),
            Value::Array(a) => {
                let mut out = Vec::new();
                for (i, v) in a.iter().enumerate() {
                    if i > 0 {
                        out.push(44);
                    }
                    if !v.is_null() && !js::is_undefined(v) {
                        out.extend(units(v));
                    }
                }
                return out;
            }
            _ => "[object Object]".into(), // recorded-literal: ECMAScript Object.prototype.toString default, invoked by original String().
        }
    };
    text.encode_utf16().collect()
}
fn is_space(u: u16) -> bool {
    matches!(u, 0x0009..=0x000d | 0x0020 | 0x00a0 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 | 0xfeff)
}
fn trimmed(s: &[u16]) -> &[u16] {
    let start = s.iter().position(|u| !is_space(*u)).unwrap_or(s.len());
    let end = s
        .iter()
        .rposition(|u| !is_space(*u))
        .map_or(start, |i| i + 1);
    &s[start..end]
}
fn text(value: &Value) -> String {
    String::from_utf16_lossy(&units(value))
}
fn number(value: &Value) -> f64 {
    if let Some(n) = js::as_number(value) {
        return n;
    }
    if value.is_null() {
        return 0.0;
    }
    if js::is_undefined(value) {
        return f64::NAN;
    }
    if let Value::Bool(b) = value {
        return if *b { 1.0 } else { 0.0 };
    }
    let s = units(value);
    let s = String::from_utf16_lossy(trimmed(&s));
    if s.is_empty() {
        return 0.0;
    }
    for prefix in ["0x", "0X", "0b", "0B", "0o", "0O"] {
        if let Some(rest) = s.strip_prefix(prefix) {
            let radix = match prefix.as_bytes()[1] {
                b'x' | b'X' => 16,
                b'b' | b'B' => 2,
                _ => 8,
            };
            return u64::from_str_radix(rest, radix).map_or(f64::NAN, |n| n as f64);
        }
    }
    s.parse().unwrap_or(f64::NAN)
}
fn string_trim(value: &Value, label: &str) -> Result<Vec<u16>, String> {
    js::string_units(value)
        .map(|s| trimmed(&s).to_vec())
        .ok_or_else(|| format!("TypeError: {label}.trim is not a function"))
}
fn join(parts: &[Vec<u16>], separator: &str) -> Vec<u16> {
    let mut out = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            out.extend(separator.encode_utf16());
        }
        out.extend(part);
    }
    out
}
fn line(prefix: &str, value: &Value) -> Vec<u16> {
    let mut out: Vec<_> = prefix.encode_utf16().collect();
    out.extend(units(value));
    out
}
fn loopback(url: &Url) -> bool {
    matches!(
        url.host_str(),
        Some("localhost" | "127.0.0.1" | "::1" | "[::1]")
    )
}
pub fn build_api_endpoint(base_url: Value) -> Result<Value, String> {
    let raw = if truthy(&base_url) {
        units(&base_url)
    } else {
        units(&Value::from("https://api.anthropic.com/v1"))
    };
    let fallback = "https://api.anthropic.com/v1/messages";
    let Ok(mut url) = Url::parse(&String::from_utf16_lossy(trimmed(&raw))) else {
        return Ok(Value::from(fallback));
    };
    let path = url.path().trim_end_matches('/').to_owned();
    let suffix = path.to_ascii_lowercase();
    let path = if path.is_empty() || path == "/" {
        "/v1/messages".to_owned()
    } else if suffix.ends_with("/messages") {
        path
    } else if suffix.ends_with("/v1") {
        format!("{path}/messages")
    } else {
        format!("{path}/v1/messages")
    };
    // URL.pathname ignores assignments for opaque (non-hierarchical) URLs in JS.
    if !url.cannot_be_a_base() {
        url.set_path(&path);
    }
    Ok(Value::from(url.to_string()))
}
pub fn get_anthropic_api_key(base_url: Value, api_key: Value) -> Result<Value, String> {
    let key = if truthy(&api_key) {
        units(&api_key)
    } else {
        Vec::new()
    };
    let key = trimmed(&key);
    if !key.is_empty() {
        return Ok(js::utf16_string(key));
    }
    let raw = if truthy(&base_url) {
        units(&base_url)
    } else {
        units(&Value::from("https://api.anthropic.com/v1"))
    };
    let local =
        Url::parse(&String::from_utf16_lossy(trimmed(&raw))).is_ok_and(|url| loopback(&url));
    Ok(Value::from(if local { "local-llm" } else { "" }))
}
pub fn read_optional_string_field(
    body: Value,
    key: Value,
    max_length: Value,
) -> Result<Value, String> {
    if body.is_null() || js::is_undefined(&body) {
        return Err("TypeError: Cannot convert undefined or null to object".into());
    }
    let key = text(&key);
    let value = property(&body, &key);
    if js::is_undefined(&value) || value.is_null() || value == "" {
        return Ok(json!({"ok":true,"value":""}));
    }
    let Some(s) = js::string_units(&value) else {
        return Ok(json!({"ok":false,"error":format!("{key} 값이 올바르지 않습니다.")}));
    };
    let s = trimmed(&s);
    if s.len() as f64 > number(&max_length) {
        return Ok(json!({"ok":false,"error":format!("{key} 값이 너무 깁니다.")}));
    }
    Ok(json!({"ok":true,"value":js::utf16_string(s)}))
}
pub fn build_user_message(input: Value) -> Result<Value, String> {
    if input.is_null() || js::is_undefined(&input) {
        return Err("TypeError: Cannot read properties of null or undefined".into());
    }
    let mode = text(&property(&input, "mode"));
    let label = match mode.as_str() {
        "rewrite" => "문장 재작성",
        "message-pack" => "상태 메시지 개선",
        "tone-adjust" => "톤 조정",
        "derivative-guide" => "Layer 3 파생 가이드 초안",
        _ => "기관 가이드 초안",
    };
    let instruction = match mode.as_str() {
        "guide-draft" => {
            "샘플을 분석해 기관 전체 UX Writing 기준과 즉시 적용 체크리스트를 작성하세요."
        }
        "rewrite" => {
            "샘플 문장을 KRDS 기준으로 다시 쓰고, 최종 권장 문안만 별도 섹션에 다시 모아 주세요."
        }
        "message-pack" => {
            "오류·완료·빈 상태·로딩·탐색 메시지를 묶음으로 제안하고, 필요한 유형은 새 예시도 보완하세요."
        }
        "tone-adjust" => {
            "샘플 문장의 내용은 유지하되 목표 톤에 맞게 조정하고, 달라진 점을 짧게 설명하세요."
        }
        "derivative-guide" => {
            "기관별 Layer 3 파생 가이드 초안을 작성하세요. 서비스 흐름, 전문용어 사전, 톤 기준, 오류 시나리오, 체크리스트를 모두 포함하세요."
        }
        _ => "샘플을 분석해 기관 전체 UX Writing 기준을 작성하세요.",
    };
    let name = string_trim(&property(&input, "agencyName"), "input.agencyName")?;
    let mut agency: Vec<u16> = "기관: ".encode_utf16().collect();
    agency.extend(name);
    agency.extend(" (".encode_utf16());
    agency.extend(units(&property(&input, "agencyType")));
    agency.push(41);
    let mut sections = vec![
        format!("[작업 모드] {label}").encode_utf16().collect(),
        agency,
    ];
    for (key, prefix) in [
        ("screenType", "화면 맥락: "),
        ("toneTarget", "목표 톤: "),
        ("taskBrief", "추가 요청: "),
    ] {
        let value = property(&input, key);
        if truthy(&value) {
            sections.push(line(prefix, &value));
        }
    }
    sections.push("[입력 샘플]".encode_utf16().collect());
    let samples = property(&input, "samples");
    let Some(samples) = samples.as_array() else {
        return Err("TypeError: input.samples.map is not a function".into());
    };
    let mut sample_lines = Vec::new();
    for (i, sample) in samples.iter().enumerate() {
        let mut line: Vec<u16> = format!("샘플 텍스트 {}: ", i + 1).encode_utf16().collect();
        line.extend(string_trim(sample, "sample")?);
        sample_lines.push(line);
    }
    let samples = join(&sample_lines, "\n");
    if !samples.is_empty() {
        sections.push(samples);
    }
    sections.extend(
        [
            "[요청]",
            instruction,
            "출력은 작업 모드에 맞는 마크다운 구조와 KRDS 품질 게이트 섹션을 반드시 포함하세요.",
        ]
        .map(|s| s.encode_utf16().collect()),
    );
    Ok(js::utf16_string(&join(&sections, "\n")))
}
pub fn build_ontology_message(arg0: Value) -> Result<Value, String> {
    if arg0.is_null() || js::is_undefined(&arg0) {
        return Err(
            "TypeError: Cannot destructure property 'question' of null or undefined".into(),
        );
    }
    let mut out: Vec<u16> = "[온톨로지 질문]\n".encode_utf16().collect();
    out.extend(units(&property(&arg0, "question")));
    out.extend("\n\n[온톨로지 컨텍스트 (요약)]\n".encode_utf16());
    out.extend(units(&property(&arg0, "ontologyContext")));
    Ok(js::utf16_string(&out))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn utf16_optional_length_and_js_whitespace() {
        assert_eq!(
            read_optional_string_field(
                json!({"screen":"\u{feff}😀한\u{85} "}),
                json!("screen"),
                json!(4)
            )
            .unwrap(),
            json!({"ok":true,"value":"😀한\u{85}"})
        );
        assert_eq!(
            read_optional_string_field(json!({"screen":"😀한"}), json!("screen"), json!(2))
                .unwrap(),
            json!({"ok":false,"error":"screen 값이 너무 깁니다."})
        );
    }
    #[test]
    fn localhost_urls() {
        assert_eq!(
            build_api_endpoint(json!("http://[::1]:8200/krds/?q=x")).unwrap(),
            json!("http://[::1]:8200/krds/v1/messages?q=x")
        );
        assert_eq!(
            get_anthropic_api_key(json!("http://localhost:8200"), json!(" ")).unwrap(),
            json!("local-llm")
        );
        assert_eq!(
            get_anthropic_api_key(json!("https://example.test"), json!(0)).unwrap(),
            json!("")
        );
    }
    #[test]
    fn optional_wrong_type_and_null_object() {
        assert!(read_optional_string_field(Value::Null, json!("a"), json!(40)).is_err());
        assert_eq!(
            read_optional_string_field(json!({"a":false}), json!("a"), json!(40)).unwrap(),
            json!({"ok":false,"error":"a 값이 올바르지 않습니다."})
        );
    }
    #[test]
    fn ontology_template_coercions() {
        assert_eq!(
            build_ontology_message(json!({"question":[1,null,2],"ontologyContext":false})).unwrap(),
            json!("[온톨로지 질문]\n1,,2\n\n[온톨로지 컨텍스트 (요약)]\nfalse")
        );
        assert!(build_ontology_message(missing()).is_err());
    }
}
