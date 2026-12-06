use regex::Regex;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub const SPACE: &str = "[\\t\\n\\x0b\\x0c\\r \\u{00a0}\\u{1680}\\u{2000}-\\u{200a}\\u{2028}\\u{2029}\\u{202f}\\u{205f}\\u{3000}\\u{feff}]";

pub fn re(pattern: &str) -> Regex {
    // INFALLIBLE: these are fixed source-language patterns, covered by tests and recordings.
    Regex::new(pattern).expect("valid source pattern")
}
pub fn whitespace(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{000b}' | '\u{000c}' | '\r' | ' ' | '\u{00a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}
pub fn trim(value: &str) -> &str {
    value.trim_matches(whitespace)
}
pub fn words(value: &str) -> Vec<&str> {
    value.split(whitespace).filter(|s| !s.is_empty()).collect()
}
pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(v) => *v,
        Value::Number(v) => v.as_f64().is_some_and(|n| n != 0.0),
        Value::String(v) => !v.is_empty(),
        _ => true,
    }
}
pub fn string(value: &Value) -> String {
    match value {
        Value::String(v) => v.clone(),
        Value::Null => "null".into(),
        Value::Bool(v) => v.to_string(),
        Value::Number(v) => {
            if let Some(n) = v.as_i64() {
                n.to_string()
            } else if let Some(n) = v.as_u64() {
                n.to_string()
            } else {
                let n = v.as_f64().unwrap_or_default();
                if n == 0.0 { "0".into() } else { n.to_string() }
            }
        }
        Value::Array(v) => v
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
    }
}
pub fn required_string<'a>(
    value: Option<&'a Value>,
    binding: &str,
    method: &str,
) -> Result<&'a str, String> {
    match value {
        Some(Value::String(value)) => Ok(value),
        Some(Value::Null) => Err(format!(
            "TypeError: Cannot read properties of null (reading '{method}')"
        )),
        None => Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{method}')"
        )),
        _ => Err(format!("TypeError: {binding}.{method} is not a function")),
    }
}
pub fn normalize_posix(path: &str) -> String {
    let absolute = path.starts_with('/');
    let trailing = path.ends_with('/');
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|p| *p != "..") {
                    parts.pop();
                } else if !absolute {
                    parts.push("..");
                }
            }
            _ => parts.push(part),
        }
    }
    let mut result = format!("{}{}", if absolute { "/" } else { "" }, parts.join("/"));
    if result.is_empty() {
        result.push('.');
    }
    if trailing && result != "/" {
        result.push('/');
    }
    result
}
pub fn resolve(root: &Path, path: &str) -> PathBuf {
    let target = if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("{}/{}", root.display(), path)
    };
    let absolute = if target.starts_with('/') {
        target
    } else {
        format!(
            "{}/{}",
            std::env::current_dir()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "/".into()),
            target
        )
    };
    let normalized = normalize_posix(&absolute);
    PathBuf::from(if normalized == "/" {
        normalized
    } else {
        normalized.trim_end_matches('/').to_owned()
    })
}
pub fn read(path: &Path) -> Result<String, String> {
    std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| io_message(&e, "open", path))
}
pub fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| io_message(&e, "open", path))
}
pub fn io_message(error: &std::io::Error, op: &str, path: &Path) -> String {
    match error.kind() {
        std::io::ErrorKind::NotFound => format!(
            "Error: ENOENT: no such file or directory, {op} '{}'",
            path.display()
        ),
        std::io::ErrorKind::PermissionDenied => format!(
            "Error: EACCES: permission denied, {op} '{}'",
            path.display()
        ),
        std::io::ErrorKind::IsADirectory => {
            "Error: EISDIR: illegal operation on a directory, read".into()
        }
        _ => format!("Error: {error}"),
    }
}
