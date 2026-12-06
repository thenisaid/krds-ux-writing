//! Native versions of the Python quality programs in the original command docs.
#![forbid(unsafe_code)]

use base64::{Engine, engine::general_purpose};
use serde_json::{Value, json};
use std::{collections::HashMap, io, path::Path};

pub type Output = (String, String, i32);

fn whitespace(ch: char) -> bool {
    ch.is_whitespace() || matches!(ch, '\u{001c}'..='\u{001f}')
}

fn trim(text: &str) -> &str {
    text.trim_matches(whitespace)
}

/// Python's text-file universal newlines followed by str.splitlines().
pub fn lines(text: &str) -> Vec<&str> {
    let mut result = Vec::new();
    let mut cursor = text.char_indices().peekable();
    let mut start = 0;
    while let Some((index, ch)) = cursor.next() {
        if matches!(
            ch,
            '\n' | '\r' | '\u{000b}' | '\u{000c}' | '\u{001c}'
                ..='\u{001e}' | '\u{0085}' | '\u{2028}' | '\u{2029}'
        ) {
            result.push(&text[start..index]);
            start = index + ch.len_utf8();
            if ch == '\r' && cursor.peek().is_some_and(|(_, ch)| *ch == '\n') {
                cursor.next();
                start += 1;
            }
        }
    }
    if start < text.len() {
        result.push(&text[start..]);
    }
    result
}

fn header(line: &str) -> Option<(usize, String)> {
    let level = line
        .bytes()
        .take(4)
        .take_while(|byte| *byte == b'#')
        .count();
    if level == 0 {
        return None;
    }
    let rest = &line[level..];
    let count = rest.chars().take_while(|ch| whitespace(*ch)).count();
    if count == 0 {
        return None;
    }
    let title = rest.trim_start_matches(whitespace);
    // The greedy Python \s+ backtracks to leave one character for .+.
    // One lone whitespace character cannot satisfy both groups.
    if title.is_empty() && count == 1 {
        return None;
    }
    Some((level, trim(title).into()))
}

pub fn inspect(content: &str, deploy: bool) -> Output {
    let lines = lines(content);
    let mut output = String::new();
    let mut errors = 0;
    for (index, pair) in lines.windows(2).enumerate() {
        if trim(pair[0]) == "---" && trim(pair[1]) == "---" {
            let suffix = if deploy {
                ""
            } else {
                ": 연속된 '---' — 하나 제거 필요"
            };
            output.push_str(&format!("❌ [이중구분선] {}번째 줄{suffix}\n", index + 1));
            errors += 1;
        }
    }
    let mut headers = HashMap::new();
    for (index, line) in lines.iter().enumerate() {
        if let Some(key) = header(line) {
            if let Some(previous) = headers.get(&key) {
                let locations = if deploy {
                    format!("{}줄 + {}줄", previous + 1, index + 1)
                } else {
                    format!("{}번째 줄과 {}번째 줄 중복", previous + 1, index + 1)
                };
                output.push_str(&format!("❌ [중복헤더] '{}' — {locations}\n", key.1));
                errors += 1;
            } else {
                headers.insert(key, index);
            }
        }
    }
    let mut header_columns = None;
    for (index, line) in lines.iter().enumerate() {
        let line = trim(line);
        if !line.starts_with('|') || !line.ends_with('|') {
            header_columns = None;
            continue;
        }
        let parts = line.split('|').collect::<Vec<_>>();
        let columns = parts.len() as isize - 2;
        let Some(expected) = header_columns else {
            header_columns = Some(columns);
            continue;
        };
        if parts[1..parts.len() - 1]
            .iter()
            .all(|part| trim(part).chars().all(|ch| ch == '-' || ch == ':'))
        {
            continue;
        }
        if columns != expected {
            let suffix = if deploy { "" } else { " 불일치" };
            let position = if deploy { "줄" } else { "번째 줄" };
            output.push_str(&format!(
                "❌ [테이블불일치] {}{position}: 헤더({expected}열) vs 데이터({columns}열){suffix}\n",
                index + 1
            ));
            errors += 1;
        }
    }
    if errors == 0 {
        if deploy {
            output.push_str("✅ principles.md OK\n");
        } else {
            output.push_str(&format!(
                "✅ principles-lint: principles.md 검사 통과 ({}줄, {}개 헤더)\n",
                lines.len(),
                headers.len()
            ));
        }
    } else if deploy {
        output.push_str(&format!("❌ {errors}개 오류\n"));
    } else {
        output.push_str(&format!(
            "\n❌ {errors}개 오류 발견 — 수정 후 재실행하세요\n"
        ));
    }
    (output, String::new(), i32::from(errors != 0))
}

fn traceback(deploy: bool, message: &str, codec: bool) -> Output {
    let line = if deploy { 3 } else { 5 };
    let mut error = format!(
        "Traceback (most recent call last):\n  File \"<stdin>\", line {line}, in <module>\n"
    );
    if codec {
        // Original stdin programs use Python's standard UTF-8 text decoder.
        error.push_str("  File \"<frozen codecs>\", line 325, in decode\n");
    }
    error.push_str(message);
    error.push('\n');
    (String::new(), error, 1)
}

fn read_error(error: &io::Error, deploy: bool) -> Output {
    if error.kind() == io::ErrorKind::NotFound && !deploy {
        return (
            "❌ principles.md 파일을 찾을 수 없습니다.\n".into(),
            String::new(),
            1,
        );
    }
    let class = match error.kind() {
        io::ErrorKind::NotFound => "FileNotFoundError",
        io::ErrorKind::PermissionDenied => "PermissionError",
        io::ErrorKind::IsADirectory => "IsADirectoryError",
        _ => "OSError",
    };
    let errno = error.raw_os_error().unwrap_or(0);
    let description = error.to_string();
    let description = description
        .split(" (os error ")
        .next()
        .unwrap_or(&description);
    traceback(
        deploy,
        &format!("{class}: [Errno {errno}] {description}: 'principles.md'"),
        false,
    )
}

fn inspect_bytes(bytes: &[u8], deploy: bool) -> Output {
    match std::str::from_utf8(bytes) {
        Ok(text) => inspect(text, deploy),
        Err(error) => {
            let start = error.valid_up_to();
            let len = error.error_len().unwrap_or(bytes.len() - start);
            let location = if len == 1 {
                format!("byte 0x{:02x} in position {start}", bytes[start])
            } else {
                format!("bytes in position {start}-{}", start + len - 1)
            };
            let reason = if error.error_len().is_none() {
                "unexpected end of data"
            } else if !(0xc2..=0xf4).contains(&bytes[start]) {
                "invalid start byte"
            } else {
                "invalid continuation byte"
            };
            traceback(
                deploy,
                &format!("UnicodeDecodeError: 'utf-8' codec can't decode {location}: {reason}"),
                true,
            )
        }
    }
}

fn node_base64(text: &str) -> Vec<u8> {
    let mut text = text
        .bytes()
        .take_while(|byte| *byte != b'=')
        .filter_map(|byte| match byte {
            b'-' => Some(b'+'),
            b'_' => Some(b'/'),
            byte if byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/') => Some(byte),
            _ => None,
        })
        .collect::<Vec<_>>();
    if text.len() % 4 == 1 {
        text.pop();
    }
    let decoder = general_purpose::GeneralPurpose::new(
        &base64::alphabet::STANDARD,
        general_purpose::GeneralPurposeConfig::new()
            .with_decode_allow_trailing_bits(true)
            .with_decode_padding_mode(base64::engine::DecodePaddingMode::Indifferent),
    );
    decoder.decode(text).unwrap_or_default()
}

pub fn scenario(input: Value) -> Result<Value, String> {
    let deploy = input.get("mode").and_then(Value::as_str) == Some("deploy");
    let (stdout, stderr, code) = match input.get("kind").and_then(Value::as_str) {
        Some("missing") => read_error(&io::Error::from_raw_os_error(2), deploy),
        Some("directory") => read_error(&io::Error::from_raw_os_error(21), deploy),
        _ => {
            let bytes = input
                .get("bytes")
                .and_then(Value::as_str)
                .map(node_base64)
                .unwrap_or_else(|| {
                    input
                        .get("content")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .as_bytes()
                        .to_vec()
                });
            inspect_bytes(&bytes, deploy)
        }
    };
    Ok(json!({"stdout":stdout,"stderr":stderr,"code":code}))
}

pub fn run_tool(args: &[String], root: &Path) -> Result<Output, String> {
    let deploy = match args {
        [] => false,
        [flag] if flag == "--deploy" => true,
        _ => {
            return Ok((
                String::new(),
                "사용법: krds-tools principles-lint [--deploy]\n".into(),
                2,
            ));
        }
    };
    Ok(match std::fs::read(root.join("principles.md")) {
        Ok(bytes) => inspect_bytes(&bytes, deploy),
        Err(error) => read_error(&error, deploy),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_line_separators_and_trailing_newlines() {
        assert_eq!(lines("a\r\nb\u{0085}c\u{2028}"), vec!["a", "b", "c"]);
        assert_eq!(lines(""), Vec::<&str>::new());
        assert_eq!(lines("\n\n"), vec!["", ""]);
        assert_eq!(lines("a\u{001f}b"), vec!["a\u{001f}b"]);
    }

    #[test]
    fn greedy_whitespace_and_python_header_identity() {
        assert_eq!(header("###  "), Some((3, String::new())));
        assert_eq!(header("# "), None);
        assert_eq!(header("##### title"), None);
        assert_eq!(header("#\u{001f}title\u{3000}"), Some((1, "title".into())));
    }

    #[test]
    fn duplicates_empty_cells_and_error_order() {
        let (text, _, code) = inspect("---\n---\n# 한글😀\n# 한글😀\n|a||\n|:--:||\n|b|", false);
        assert_eq!(code, 1);
        assert_eq!(
            text,
            "❌ [이중구분선] 1번째 줄: 연속된 '---' — 하나 제거 필요\n❌ [중복헤더] '한글😀' — 3번째 줄과 4번째 줄 중복\n❌ [테이블불일치] 7번째 줄: 헤더(2열) vs 데이터(1열) 불일치\n\n❌ 3개 오류 발견 — 수정 후 재실행하세요\n"
        );
        assert_eq!(inspect("# 제목\n## 제목\n|a||\n|b||\n", false).2, 0);
    }

    #[test]
    fn malformed_utf8_and_missing_original_process_errors() {
        let (_, error, code) = inspect_bytes(&[0xe1, 0x80], true);
        assert_eq!(code, 1);
        assert!(error.ends_with("UnicodeDecodeError: 'utf-8' codec can't decode bytes in position 0-1: unexpected end of data\n"));
        assert_eq!(
            run_tool(&[], Path::new("/nonexistent-krds-quality-fixture"))
                .unwrap()
                .0,
            "❌ principles.md 파일을 찾을 수 없습니다.\n"
        );
    }
}
