//! Original dotenv, listen arguments and startup output without mutating
//! process environment or depending on a source-language runtime.
use std::collections::HashMap;
use std::path::Path;

pub fn value(values: &HashMap<String, String>, key: &str, default: &str) -> String {
    values
        .get(key)
        .filter(|v| !v.is_empty())
        .cloned()
        .unwrap_or_else(|| default.into())
}

pub fn load() -> HashMap<String, String> {
    let executable_root = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    let root = executable_root
        .filter(|root| root.join("site/rust-assets.json").is_file())
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let values = std::env::vars_os()
        .map(|(key, value)| {
            (
                key.to_string_lossy().into_owned(),
                value.to_string_lossy().into_owned(),
            )
        })
        .collect();
    load_at(&root, values)
}

/// ECMAScript trim: FEFF is whitespace; NEL (0085) is not.
pub fn trim(value: &str) -> &str {
    value.trim_matches(|ch| {
        matches!(ch,
            '\u{0009}'..='\u{000d}' | '\u{0020}' | '\u{00a0}' | '\u{1680}'
            | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}'
            | '\u{205f}' | '\u{3000}' | '\u{feff}')
    })
}

pub fn parse(text: &str, mut values: HashMap<String, String>) -> HashMap<String, String> {
    for line in text.split('\n') {
        let (key, raw) = line.split_once('=').unwrap_or((line, ""));
        let key = trim(key);
        if key.is_empty() || key.starts_with('#') || values.contains_key(key) {
            continue;
        }
        let raw = trim(raw);
        let raw = if raw.len() >= 2
            && ((raw.starts_with('"') && raw.ends_with('"'))
                || (raw.starts_with('\'') && raw.ends_with('\'')))
        {
            &raw[1..raw.len() - 1]
        } else {
            raw
        };
        values.insert(key.into(), raw.into());
    }
    values
}

pub fn load_at(root: &Path, values: HashMap<String, String>) -> HashMap<String, String> {
    // Node readFileSync(..., 'utf8') replaces malformed bytes, rather than
    // treating a readable .env file as absent.
    match std::fs::read(root.join(".env")) {
        Ok(bytes) => parse(&String::from_utf8_lossy(&bytes), values),
        Err(_) => values,
    }
}

pub fn lan_ip() -> Option<String> {
    if_addrs::get_if_addrs()
        .ok()?
        .into_iter()
        .find_map(|interface| {
            if interface.is_loopback() {
                return None;
            }
            match interface.ip() {
                std::net::IpAddr::V4(ip) => Some(ip.to_string()),
                _ => None,
            }
        })
}

#[derive(Debug, PartialEq)]
pub enum Binding {
    Tcp(u16),
    Pipe(String),
}

#[derive(Debug)]
pub struct PortError {
    pub message: String,
}
impl std::fmt::Display for PortError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RangeError [ERR_SOCKET_BAD_PORT]: {}", self.message)
    }
}
impl std::error::Error for PortError {}

fn decimal(value: &str) -> bool {
    let bytes = value.as_bytes();
    let mut index = usize::from(bytes.first().is_some_and(|b| matches!(b, b'+' | b'-')));
    let start = index;
    while bytes.get(index).is_some_and(u8::is_ascii_digit) {
        index += 1;
    }
    let mut digits = index - start;
    if bytes.get(index) == Some(&b'.') {
        index += 1;
        let start = index;
        while bytes.get(index).is_some_and(u8::is_ascii_digit) {
            index += 1;
        }
        digits += index - start;
    }
    if digits == 0 {
        return false;
    }
    if bytes.get(index).is_some_and(|b| matches!(b, b'e' | b'E')) {
        index += 1;
        if bytes.get(index).is_some_and(|b| matches!(b, b'+' | b'-')) {
            index += 1;
        }
        let start = index;
        while bytes.get(index).is_some_and(u8::is_ascii_digit) {
            index += 1;
        }
        if index == start {
            return false;
        }
    }
    index == bytes.len()
}

fn number(value: &str) -> f64 {
    if value.is_empty() {
        return 0.0;
    }
    if ["Infinity", "+Infinity", "-Infinity"].contains(&value) || decimal(value) {
        return value.parse().unwrap_or(f64::NAN);
    }
    let radix = match value.as_bytes().get(..2) {
        Some(b"0x" | b"0X") => 16,
        Some(b"0o" | b"0O") => 8,
        Some(b"0b" | b"0B") => 2,
        _ => return f64::NAN,
    };
    let digits = &value[2..];
    if digits.is_empty() {
        return f64::NAN;
    }
    let mut result = 0.0;
    for digit in digits.chars() {
        let Some(digit) = digit.to_digit(radix) else {
            return f64::NAN;
        };
        result = result * f64::from(radix) + f64::from(digit);
    }
    result
}

/// Node listen treats non-numeric and negative strings as pipe names.
pub fn binding(raw: &str, default: u16) -> Result<Binding, PortError> {
    if raw.is_empty() {
        return Ok(Binding::Tcp(default));
    }
    let value = number(trim(raw));
    if value.is_nan() || value < 0.0 {
        return Ok(Binding::Pipe(raw.into()));
    }
    if trim(raw).is_empty() || !value.is_finite() || value.fract() != 0.0 || value > 65535.0 {
        return Err(PortError {
            message: format!(
                "options.port should be >= 0 and < 65536. Received type string ('{raw}')."
            ),
        });
    }
    Ok(Binding::Tcp(value as u16))
}

pub fn startup(values: &HashMap<String, String>, lan: Option<&str>) -> String {
    let port = value(values, "PORT", "3000");
    let allow_lan = values
        .get("ALLOW_LAN_ACCESS")
        .is_some_and(|value| value == "true");
    let ollama = values
        .get("OLLAMA_URL")
        .is_some_and(|value| !trim(value).is_empty());
    let backend = if ollama {
        format!(
            "로컬 Ollama ({})",
            value(values, "OLLAMA_MODEL", "exaone3.5:32b")
        )
    } else {
        "Claude API (claude-sonnet-4-6)".into()
    };
    let mut text = format!(
        "\n✅ KRDS 가이드라인 생성기 실행 중\n\n  내 PC:   http://localhost:{port}/generator/\n"
    );
    if allow_lan {
        text.push_str(&format!("  팀 공유: http://{}:{port}/generator/\n  ⚠️  같은 네트워크의 누구나 이 주소로 접속해 AI API 키를 사용할 수 있습니다.\n", lan.unwrap_or("localhost")));
    } else if lan.is_some() {
        text.push_str("  팀 공유: 비활성화됨 — 켜려면 ALLOW_LAN_ACCESS=true node server.js\n           (같은 네트워크의 누구나 AI API 키를 쓸 수 있게 되니 신뢰하는 환경에서만 켜세요)\n");
    }
    text.push_str(&format!("  AI 백엔드: {backend}\n\n"));
    text
}
