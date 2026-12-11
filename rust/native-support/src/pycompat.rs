//! CPython 3.15 Unicode, hashing and insertion-only set behavior.
use serde_json::Value;
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub(crate) struct PyError {
    pub kind: &'static str,
    pub message: String,
}

impl PyError {
    pub fn new(kind: &'static str, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
    pub fn type_error(message: impl Into<String>) -> Self {
        Self::new("TypeError", message)
    }
    pub fn display(&self) -> String {
        format!("{}: {}", self.kind, self.message)
    }
}

pub(crate) fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
        Value::Number(n) if n.is_f64() => "float",
        Value::Number(_) => "int",
    }
}

pub(crate) fn truth(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(v) => *v,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(v) => !v.is_empty(),
        Value::Array(v) => !v.is_empty(),
        Value::Object(v) => !v.is_empty(),
    }
}

pub(crate) fn repr(value: &Value) -> String {
    match value {
        Value::Null => "None".into(),
        Value::Bool(v) => if *v { "True" } else { "False" }.into(),
        Value::String(v) => quote(v),
        Value::Number(n) => n.to_string(),
        Value::Array(v) => format!("[{}]", v.iter().map(repr).collect::<Vec<_>>().join(", ")),
        Value::Object(v) => format!(
            "{{{}}}",
            v.iter()
                .map(|(k, v)| format!("{}: {}", quote(k), repr(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn quote(text: &str) -> String {
    let delimiter = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut result = String::from(delimiter);
    for ch in text.chars() {
        match ch {
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            c if c == delimiter => {
                result.push('\\');
                result.push(c);
            }
            c if c.is_control() => result.push_str(&format!("\\x{:02x}", c as u32)),
            c => result.push(c),
        }
    }
    result.push(delimiter);
    result
}

pub(crate) fn stringify(value: &Value) -> String {
    if let Value::String(v) = value {
        v.clone()
    } else {
        repr(value)
    }
}

pub fn slugify(value: &Value) -> String {
    slug_points(&stringify(value).chars().map(u32::from).collect::<Vec<_>>())
}

pub(crate) fn slug_points(text: &[u32]) -> String {
    static ALNUM: OnceLock<Vec<[u32; 2]>> = OnceLock::new();
    let ranges = ALNUM.get_or_init(|| {
        let value: Value = serde_json::from_str(include_str!("../assets/python-alnum.json"))
            .expect("Unicode asset");
        value["ranges"]
            .as_array()
            .expect("Unicode ranges")
            .iter()
            .map(|r| {
                [
                    r[0].as_u64().expect("range") as u32,
                    r[1].as_u64().expect("range") as u32,
                ]
            })
            .collect()
    });
    let mut result = String::new();
    let mut separator = false;
    for code in text.iter().copied() {
        let at = ranges.partition_point(|r| r[1] < code);
        let valid = code == 95 || ranges.get(at).is_some_and(|r| r[0] <= code);
        if valid && code != 95 {
            if separator && !result.is_empty() {
                result.push('_');
            }
            if let Some(ch) = char::from_u32(code) {
                result.push(ch);
            }
            separator = false;
        } else {
            separator = true;
        }
    }
    if result.is_empty() {
        "unknown".into()
    } else {
        result
    }
}

fn round(v: &mut [u64; 4]) {
    v[0] = v[0].wrapping_add(v[1]);
    v[1] = v[1].rotate_left(13);
    v[1] ^= v[0];
    v[0] = v[0].rotate_left(32);
    v[2] = v[2].wrapping_add(v[3]);
    v[3] = v[3].rotate_left(16);
    v[3] ^= v[2];
    v[0] = v[0].wrapping_add(v[3]);
    v[3] = v[3].rotate_left(21);
    v[3] ^= v[0];
    v[2] = v[2].wrapping_add(v[1]);
    v[1] = v[1].rotate_left(17);
    v[1] ^= v[2];
    v[2] = v[2].rotate_left(32);
}

pub fn hash_secret(seed: u32) -> [u8; 16] {
    let mut secret = [0; 16];
    if seed != 0 {
        let mut x = seed;
        for byte in &mut secret {
            x = x.wrapping_mul(214013).wrapping_add(2531011);
            *byte = (x >> 16) as u8;
        }
    }
    secret
}

pub fn string_hash(text: &str, secret: &[u8; 16]) -> u64 {
    points_hash(&text.chars().map(u32::from).collect::<Vec<_>>(), secret)
}

pub(crate) fn points_hash(text: &[u32], secret: &[u8; 16]) -> u64 {
    if text.is_empty() {
        return 0;
    }
    let max = text.iter().copied().max().unwrap_or(0);
    let mut bytes = Vec::new();
    for cp in text.iter().copied() {
        if max <= 255 {
            bytes.push(cp as u8);
        } else if max <= 65535 {
            bytes.extend_from_slice(&(cp as u16).to_le_bytes());
        } else {
            bytes.extend_from_slice(&cp.to_le_bytes());
        }
    }
    let k0 = u64::from_le_bytes(secret[..8].try_into().expect("key"));
    let k1 = u64::from_le_bytes(secret[8..].try_into().expect("key"));
    let mut v = [
        k0 ^ 0x736f6d6570736575,
        k1 ^ 0x646f72616e646f6d,
        k0 ^ 0x6c7967656e657261,
        k1 ^ 0x7465646279746573,
    ];
    let (blocks, remainder) = bytes.as_chunks::<8>();
    for block in blocks {
        let m = u64::from_le_bytes(*block);
        v[3] ^= m;
        round(&mut v);
        v[0] ^= m;
    }
    let mut tail = (bytes.len() as u64) << 56;
    for (i, byte) in remainder.iter().enumerate() {
        tail |= (*byte as u64) << (8 * i);
    }
    v[3] ^= tail;
    round(&mut v);
    v[0] ^= tail;
    v[2] ^= 255;
    for _ in 0..3 {
        round(&mut v);
    }
    let hash = v[0] ^ v[1] ^ v[2] ^ v[3];
    if hash == u64::MAX { u64::MAX - 1 } else { hash }
}
