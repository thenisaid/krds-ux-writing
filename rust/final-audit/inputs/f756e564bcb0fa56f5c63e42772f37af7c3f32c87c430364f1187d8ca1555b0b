use super::values::{self, JsonNode, units, value_string};
use serde_json::{Value, json};

pub const MAX_FILE_SIZE_BYTES: usize = 100 * 1024;
pub const MAX_ENTRIES: usize = 500;
fn invalid(errors: Vec<Value>) -> Value {
    json!({"valid":false,"errors":errors})
}
fn error(errors: &mut Vec<Value>, message: impl Into<String>) {
    errors.push(Value::String(message.into()));
}

pub fn validate(input: Value) -> Result<Value, String> {
    let Some(text) = crate::js::string_units(&input) else {
        return Ok(invalid(vec![json!("입력값이 문자열이 아닙니다.")]));
    };
    let bytes: usize = char::decode_utf16(text.iter().copied())
        .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER).len_utf8())
        .sum();
    if bytes > MAX_FILE_SIZE_BYTES {
        return Ok(invalid(vec![json!(format!(
            "파일 크기가 최대 허용치({}KB)를 초과했습니다.",
            MAX_FILE_SIZE_BYTES / 1024
        ))]));
    }
    let Some(data) = values::parse_json(&text) else {
        return Ok(invalid(vec![json!("유효한 JSON 형식이 아닙니다.")]));
    };
    if !matches!(&data, JsonNode::Object(_)) {
        return Ok(invalid(vec![json!(
            "최상위 값은 객체({ agencyName, version, entries }) 형태여야 합니다."
        )]));
    }
    let mut errors = Vec::new();
    check_string(&data, "agencyName", 50, "", &mut errors);
    match data.get("version") {
        None => error(&mut errors, "'version' 필드가 없습니다."),
        Some(JsonNode::String(_) | JsonNode::Number(_)) => {}
        _ => error(&mut errors, "'version' 필드는 문자열 또는 숫자여야 합니다."),
    }
    match data.get("entries") {
        None => error(&mut errors, "'entries' 필드가 없습니다."),
        Some(JsonNode::Array(entries)) => {
            if entries.len() > MAX_ENTRIES {
                error(
                    &mut errors,
                    format!(
                        "'entries' 배열은 최대 500개까지 허용됩니다. (현재 {}개)",
                        entries.len()
                    ),
                );
            }
            let mut terms: Vec<(Vec<u16>, Vec<usize>)> = Vec::new();
            for (index, entry) in entries.iter().enumerate() {
                validate_entry(entry, index, &mut errors);
                if let Some(JsonNode::String(term)) = entry.get("term") {
                    if let Some((_, indices)) = terms.iter_mut().find(|(key, _)| key == term) {
                        indices.push(index);
                    } else {
                        terms.push((term.clone(), vec![index]));
                    }
                }
            }
            for (term, indices) in terms {
                if indices.len() > 1 {
                    let mut message = units("'term' 값이 중복되었습니다: \"");
                    message.extend(term);
                    message.extend(units(&format!(
                        "\" (entries[{}])",
                        indices
                            .iter()
                            .map(usize::to_string)
                            .collect::<Vec<_>>()
                            .join("], entries[")
                    )));
                    errors.push(value_string(&message));
                }
            }
        }
        _ => error(&mut errors, "'entries' 필드는 배열이어야 합니다."),
    }
    if !errors.is_empty() {
        return Ok(invalid(errors));
    }
    Ok(json!({"valid":true,"data":data.into_value()?}))
}

fn check_string(obj: &JsonNode, field: &str, max: usize, prefix: &str, errors: &mut Vec<Value>) {
    match obj.get(field) {
        None => error(errors, format!("{prefix}'{field}' 필드가 없습니다.")),
        Some(JsonNode::String(value)) if value.is_empty() || value.len() > max => error(
            errors,
            format!("{prefix}'{field}' 필드는 1자 이상 {max}자 이하이어야 합니다."),
        ),
        Some(JsonNode::String(_)) => {}
        _ => error(
            errors,
            format!("{prefix}'{field}' 필드는 문자열이어야 합니다."),
        ),
    }
}

pub fn is_valid_date(text: &[u16]) -> bool {
    if text.len() != 10
        || text[4] != 0x2d
        || text[7] != 0x2d
        || text
            .iter()
            .enumerate()
            .any(|(i, u)| i != 4 && i != 7 && !(0x30..=0x39).contains(u))
    {
        return false;
    }
    let number = |range: std::ops::Range<usize>| {
        text[range]
            .iter()
            .fold(0_u32, |n, u| n * 10 + u32::from(*u - 0x30))
    };
    let (year, month, day) = (number(0..4), number(5..7), number(8..10));
    // Date.UTC maps years 0..99 to 1900..1999 before comparing the year back.
    if year < 100 || !(1..=12).contains(&month) {
        return false;
    }
    let leap = year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100));
    let days = match month {
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    day > 0 && day <= days
}

fn validate_entry(entry: &JsonNode, index: usize, errors: &mut Vec<Value>) {
    let prefix = format!("entries[{index}] ");
    if !matches!(entry, JsonNode::Object(_)) {
        error(errors, format!("{prefix}항목이 객체가 아닙니다."));
        return;
    }
    for (field, max) in [
        ("term", 50),
        ("agencyName", 50),
        ("rationale", 500),
        ("approver", 50),
    ] {
        check_string(entry, field, max, &prefix, errors);
    }
    for field in ["approvedDate", "reviewDate"] {
        match entry.get(field) {
            None => error(errors, format!("{prefix}'{field}' 필드가 없습니다.")),
            Some(JsonNode::String(s)) if is_valid_date(s) => {}
            _ => error(
                errors,
                format!("{prefix}'{field}' 필드는 YYYY-MM-DD 형식의 유효한 날짜여야 합니다."),
            ),
        }
    }
    if let (Some(JsonNode::String(approved)), Some(JsonNode::String(review))) =
        (entry.get("approvedDate"), entry.get("reviewDate"))
        && is_valid_date(approved)
        && is_valid_date(review)
        && review < approved
    {
        error(
            errors,
            format!("{prefix}'reviewDate'는 'approvedDate'보다 이전일 수 없습니다."),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validation_preserves_error_order_and_utf16_lengths() {
        let pack = json!({"agencyName":"😀".repeat(26),"version":false,"entries":[{}]}).to_string();
        let result = validate(json!(pack));
        assert!(result.is_ok());
        if let Ok(result) = result {
            assert_eq!(
                result["errors"][0],
                "'agencyName' 필드는 1자 이상 50자 이하이어야 합니다."
            );
            assert_eq!(
                result["errors"][1],
                "'version' 필드는 문자열 또는 숫자여야 합니다."
            );
            assert_eq!(result["errors"][2], "entries[0] 'term' 필드가 없습니다.");
            assert_eq!(result["errors"].as_array().map(Vec::len), Some(8));
        }
    }
    #[test]
    fn utf8_limit_is_inclusive_and_precedes_json_parse() {
        let data = r#"{"agencyName":"기관","version":1,"entries":[]}"#;
        let mut exact = data.to_owned();
        exact.extend(std::iter::repeat_n(' ', MAX_FILE_SIZE_BYTES - data.len()));
        let result = validate(json!(exact));
        assert!(result.is_ok());
        if let Ok(result) = result {
            assert_eq!(result["valid"], true);
        }
        let result = validate(json!("x".repeat(MAX_FILE_SIZE_BYTES + 1)));
        assert!(result.is_ok());
        if let Ok(result) = result {
            assert_eq!(
                result["errors"][0],
                "파일 크기가 최대 허용치(100KB)를 초과했습니다."
            );
        }
    }
}
