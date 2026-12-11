//! Python JSON values, including non-finite floats and non-scalar Unicode.
//! Containers parse, render and drop iteratively: CPython 3.15 accepts deep JSON.
use super::pycompat::{self, PyError};
use indexmap::IndexMap;
use num_bigint::BigInt;
use num_traits::{FromPrimitive, Signed, ToPrimitive, Zero};
use std::{
    ops::Index,
    sync::{Arc, OnceLock},
};

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct PyString(pub Vec<u32>);

impl From<&str> for PyString {
    fn from(text: &str) -> Self {
        Self(text.chars().map(u32::from).collect())
    }
}
impl From<String> for PyString {
    fn from(text: String) -> Self {
        Self::from(text.as_str())
    }
}
impl PyString {
    pub fn push_str(&mut self, text: &str) {
        self.0.extend(text.chars().map(u32::from));
    }
    pub fn push(&mut self, ch: char) {
        self.0.push(u32::from(ch));
    }
    pub fn push_text(&mut self, text: &Self) {
        self.0.extend_from_slice(&text.0);
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn contains(&self, needle: &Self) -> bool {
        needle.is_empty() || self.0.windows(needle.0.len()).any(|p| p == needle.0)
    }
    pub fn prefixed(&self, prefix: &str) -> Self {
        let mut out = Self::from(prefix);
        out.0.extend_from_slice(&self.0);
        out
    }
    pub fn utf8(&self) -> Result<String, PyError> {
        let mut out = String::new();
        for (i, cp) in self.0.iter().copied().enumerate() {
            if let Some(ch) = char::from_u32(cp) {
                out.push(ch);
            } else {
                let end = i + self.0[i..]
                    .iter()
                    .take_while(|c| (0xd800..=0xdfff).contains(*c))
                    .count();
                let position = if end == i + 1 {
                    format!("character '\\u{cp:04x}' in position {i}")
                } else {
                    format!("characters in position {i}-{}", end - 1)
                };
                return Err(PyError::new(
                    "UnicodeEncodeError",
                    format!("'utf-8' codec can't encode {position}: surrogates not allowed"),
                ));
            }
        }
        Ok(out)
    }
}

#[derive(Debug)]
enum Kind {
    Null,
    Bool(bool),
    Int(BigInt),
    Float(f64),
    String(PyString),
    Array(Vec<Value>),
    Object(IndexMap<PyString, Value>),
}

impl Kind {
    fn take_children(&mut self) -> Vec<Value> {
        match self {
            Self::Array(v) => std::mem::take(v),
            Self::Object(v) => std::mem::take(v).into_values().collect(),
            _ => Vec::new(),
        }
    }
}
impl Drop for Kind {
    fn drop(&mut self) {
        let mut pending = self.take_children();
        while let Some(value) = pending.pop() {
            if let Some(mut inner) = Arc::into_inner(value.0) {
                pending.extend(inner.take_children());
            }
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Value(Arc<Kind>);

impl Default for Value {
    fn default() -> Self {
        Self::null()
    }
}
impl Value {
    fn new(kind: Kind) -> Self {
        Self(Arc::new(kind))
    }
    pub fn null() -> Self {
        Self::new(Kind::Null)
    }
    pub fn string(text: impl Into<PyString>) -> Self {
        Self::new(Kind::String(text.into()))
    }
    pub fn array(values: Vec<Self>) -> Self {
        Self::new(Kind::Array(values))
    }
    pub fn from_json(value: &serde_json::Value) -> Self {
        use serde_json::Value as J;
        match value {
            J::Null => Self::null(),
            J::Bool(v) => Self::new(Kind::Bool(*v)),
            J::String(v) => Self::string(v.as_str()),
            J::Number(v) => parse(&v.to_string(), 0).unwrap_or_default(),
            J::Array(v) => Self::array(v.iter().map(Self::from_json).collect()),
            J::Object(v) => Self::new(Kind::Object(
                v.iter()
                    .map(|(k, v)| (PyString::from(k.as_str()), Self::from_json(v)))
                    .collect(),
            )),
        }
    }
    pub fn as_str(&self) -> Option<&PyString> {
        if let Kind::String(s) = self.0.as_ref() {
            Some(s)
        } else {
            None
        }
    }
    pub fn as_array(&self) -> Option<&Vec<Self>> {
        if let Kind::Array(v) = self.0.as_ref() {
            Some(v)
        } else {
            None
        }
    }
    pub fn as_object(&self) -> Option<&IndexMap<PyString, Self>> {
        if let Kind::Object(v) = self.0.as_ref() {
            Some(v)
        } else {
            None
        }
    }
    pub fn is_string(&self) -> bool {
        self.as_str().is_some()
    }
    pub fn is_array(&self) -> bool {
        self.as_array().is_some()
    }
    pub fn is_object(&self) -> bool {
        self.as_object().is_some()
    }
    pub fn is_scalar(&self) -> bool {
        !self.is_string() && !self.is_array() && !self.is_object()
    }
    pub fn get(&self, key: &str) -> Option<&Self> {
        self.as_object()?.get(&PyString::from(key))
    }
    pub fn slice(&self, count: usize) -> Result<Self, PyError> {
        match self.0.as_ref() {
            Kind::String(s) => Ok(Self::string(PyString(
                s.0.iter().take(count).copied().collect(),
            ))),
            Kind::Array(a) => Ok(Self::array(a.iter().take(count).cloned().collect())),
            _ => Err(PyError::type_error(format!(
                "'{}' object is not subscriptable",
                type_name(self)
            ))),
        }
    }
    pub fn container_contains(&self, needle: &str) -> bool {
        match self.0.as_ref() {
            Kind::Array(a) => a
                .iter()
                .any(|v| v.as_str() == Some(&PyString::from(needle))),
            Kind::Object(a) => a.contains_key(&PyString::from(needle)),
            _ => false,
        }
    }
}
impl Index<&str> for Value {
    type Output = Value;
    fn index(&self, key: &str) -> &Self {
        static NULL: OnceLock<Value> = OnceLock::new();
        self.get(key)
            .unwrap_or_else(|| NULL.get_or_init(Value::null))
    }
}

pub(crate) fn type_name(v: &Value) -> &'static str {
    match v.0.as_ref() {
        Kind::Null => "NoneType",
        Kind::Bool(_) => "bool",
        Kind::Int(_) => "int",
        Kind::Float(_) => "float",
        Kind::String(_) => "str",
        Kind::Array(_) => "list",
        Kind::Object(_) => "dict",
    }
}
pub(crate) fn truth(v: &Value) -> bool {
    match v.0.as_ref() {
        Kind::Null => false,
        Kind::Bool(v) => *v,
        Kind::Int(v) => !v.is_zero(),
        Kind::Float(v) => *v != 0.0,
        Kind::String(v) => !v.is_empty(),
        Kind::Array(v) => !v.is_empty(),
        Kind::Object(v) => !v.is_empty(),
    }
}

fn printable(cp: u32) -> bool {
    static RANGES: OnceLock<Vec<[u32; 2]>> = OnceLock::new();
    let ranges = RANGES.get_or_init(|| {
        // INFALLIBLE: the asset is generated from the characterized CPython Unicode database.
        serde_json::from_str::<serde_json::Value>(include_str!("../assets/python-printable.json"))
            .expect("Python printable asset")["ranges"]
            .as_array()
            .expect("printable ranges")
            .iter()
            .map(|r| {
                [
                    r[0].as_u64().expect("range") as u32,
                    r[1].as_u64().expect("range") as u32,
                ]
            })
            .collect()
    });
    let at = ranges.partition_point(|r| r[1] < cp);
    ranges.get(at).is_some_and(|r| r[0] <= cp)
}
fn quote(s: &PyString) -> String {
    let delimiter = if s.0.contains(&39) && !s.0.contains(&34) {
        '"'
    } else {
        '\''
    };
    let mut out = delimiter.to_string();
    for cp in s.0.iter().copied() {
        match cp {
            92 => out.push_str("\\\\"),
            10 => out.push_str("\\n"),
            13 => out.push_str("\\r"),
            9 => out.push_str("\\t"),
            c if c == u32::from(delimiter) => {
                out.push('\\');
                out.push(delimiter);
            }
            c if !printable(c) && c <= 255 => out.push_str(&format!("\\x{c:02x}")),
            c if !printable(c) && c <= 65535 => out.push_str(&format!("\\u{c:04x}")),
            c if !printable(c) => out.push_str(&format!("\\U{c:08x}")),
            c => {
                if let Some(c) = char::from_u32(c) {
                    out.push(c);
                }
            }
        }
    }
    out.push(delimiter);
    out
}
fn float_repr(value: f64) -> String {
    if value.is_nan() {
        return "nan".into();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-inf"
        } else {
            "inf"
        }
        .into();
    }
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0.0"
        } else {
            "0.0"
        }
        .into();
    }
    let mut buffer = ryu::Buffer::new();
    let raw = buffer.format_finite(value.abs());
    let (mantissa, power) = raw
        .split_once('e')
        .map_or((raw, 0), |(m, e)| (m, e.parse::<i32>().unwrap_or(0)));
    let decimal = mantissa.find('.').unwrap_or(mantissa.len()) as i32 + power;
    let mut digits = mantissa.replace('.', "");
    let leading = digits.bytes().take_while(|b| *b == b'0').count();
    let decimal = decimal - leading as i32;
    digits.drain(..leading);
    while digits.len() > 1 && digits.ends_with('0') {
        digits.pop();
    }
    let exponent = decimal - 1;
    let mut out = if (-4..16).contains(&exponent) {
        if decimal <= 0 {
            format!("0.{}{}", "0".repeat((-decimal) as usize), digits)
        } else if decimal as usize >= digits.len() {
            format!(
                "{}{}.0",
                digits,
                "0".repeat(decimal as usize - digits.len())
            )
        } else {
            format!(
                "{}.{}",
                &digits[..decimal as usize],
                &digits[decimal as usize..]
            )
        }
    } else {
        let significand = if digits.len() == 1 {
            digits
        } else {
            format!("{}.{}", &digits[..1], &digits[1..])
        };
        format!(
            "{significand}e{}{:02}",
            if exponent >= 0 { '+' } else { '-' },
            exponent.abs()
        )
    };
    if value.is_sign_negative() {
        out.insert(0, '-');
    }
    out
}

pub(crate) fn repr(v: &Value) -> String {
    enum Work<'a> {
        Value(&'a Value),
        Key(&'a PyString),
        Text(&'static str),
    }
    let mut out = String::new();
    let mut pending = vec![Work::Value(v)];
    while let Some(work) = pending.pop() {
        match work {
            Work::Text(s) => out.push_str(s),
            Work::Key(s) => out.push_str(&quote(s)),
            Work::Value(v) => match v.0.as_ref() {
                Kind::Null => out.push_str("None"),
                Kind::Bool(b) => out.push_str(if *b { "True" } else { "False" }),
                Kind::Int(n) => out.push_str(&n.to_string()),
                Kind::Float(n) => out.push_str(&float_repr(*n)),
                Kind::String(s) => out.push_str(&quote(s)),
                Kind::Array(a) => {
                    out.push('[');
                    pending.push(Work::Text("]"));
                    for (i, v) in a.iter().enumerate().rev() {
                        pending.push(Work::Value(v));
                        if i != 0 {
                            pending.push(Work::Text(", "));
                        }
                    }
                }
                Kind::Object(a) => {
                    out.push('{');
                    pending.push(Work::Text("}"));
                    for (i, (k, v)) in a.iter().enumerate().rev() {
                        pending.push(Work::Value(v));
                        pending.push(Work::Text(": "));
                        pending.push(Work::Key(k));
                        if i != 0 {
                            pending.push(Work::Text(", "));
                        }
                    }
                }
            },
        }
    }
    out
}
pub(crate) fn stringify(v: &Value) -> PyString {
    v.as_str()
        .cloned()
        .unwrap_or_else(|| PyString::from(repr(v)))
}
pub(crate) fn slugify(v: &Value) -> String {
    pycompat::slug_points(&stringify(v).0)
}
pub(crate) fn get<'a>(
    value: &'a Value,
    key: &str,
    default: &'a Value,
) -> Result<&'a Value, PyError> {
    if value.is_object() {
        Ok(value.get(key).unwrap_or(default))
    } else {
        Err(PyError::new(
            "AttributeError",
            format!("'{}' object has no attribute 'get'", type_name(value)),
        ))
    }
}
pub(crate) fn len(v: &Value) -> Result<usize, PyError> {
    match v.0.as_ref() {
        Kind::String(s) => Ok(s.0.len()),
        Kind::Array(v) => Ok(v.len()),
        Kind::Object(v) => Ok(v.len()),
        _ => Err(PyError::type_error(format!(
            "object of type '{}' has no len()",
            type_name(v)
        ))),
    }
}
pub(crate) fn values(v: &Value) -> Result<Vec<Value>, PyError> {
    match v.0.as_ref() {
        Kind::Array(a) => Ok(a.clone()),
        Kind::Object(a) => Ok(a.keys().cloned().map(Value::string).collect()),
        Kind::String(a) => Ok(a
            .0
            .iter()
            .map(|c| Value::string(PyString(vec![*c])))
            .collect()),
        _ => Err(PyError::type_error(format!(
            "'{}' object is not iterable",
            type_name(v)
        ))),
    }
}
pub(crate) fn equal(a: &Value, b: &Value) -> bool {
    if Arc::ptr_eq(&a.0, &b.0) {
        return true;
    }
    let integer = |v: &Value| match v.0.as_ref() {
        Kind::Bool(b) => Some(BigInt::from(u8::from(*b))),
        Kind::Int(n) => Some(n.clone()),
        Kind::Float(f) if f.fract() == 0.0 => BigInt::from_f64(*f),
        _ => None,
    };
    if let (Some(a), Some(b)) = (integer(a), integer(b)) {
        return a == b;
    }
    match (a.0.as_ref(), b.0.as_ref()) {
        (Kind::String(a), Kind::String(b)) => a == b,
        (Kind::Float(a), Kind::Float(b)) => a == b,
        (Kind::Null, Kind::Null) => true,
        _ => false,
    }
}
fn hash(v: &Value, secret: &[u8; 16]) -> Result<u64, PyError> {
    const P: u64 = (1 << 61) - 1;
    let signed = |n: u64, negative: bool| {
        let n = if negative {
            (n as i64).wrapping_neg()
        } else {
            n as i64
        };
        if n == -1 { -2_i64 as u64 } else { n as u64 }
    };
    Ok(match v.0.as_ref() {
        Kind::Null => 0xfca86420,
        Kind::Bool(b) => u64::from(*b),
        Kind::String(s) => pycompat::points_hash(&s.0, secret),
        Kind::Int(n) => signed(
            (n % BigInt::from(P)).abs().to_u64().unwrap_or(0),
            n < &BigInt::zero(),
        ),
        Kind::Float(f) if f.is_nan() => (Arc::as_ptr(&v.0) as usize).rotate_right(4) as u64,
        Kind::Float(f) if f.is_infinite() => signed(314159, f.is_sign_negative()),
        Kind::Float(f) => {
            let bits = f.abs().to_bits();
            let e = ((bits >> 52) & 0x7ff) as i32;
            let mantissa = (bits & ((1 << 52) - 1)) | if e == 0 { 0 } else { 1 << 52 };
            let exponent = if e == 0 { -1074 } else { e - 1023 - 52 };
            let power = 1_u64 << exponent.rem_euclid(61);
            signed(
                ((mantissa as u128 * power as u128) % P as u128) as u64,
                f.is_sign_negative(),
            )
        }
        _ => {
            return Err(PyError::type_error(format!(
                "cannot use '{}' as a set element (unhashable type: '{}')",
                type_name(v),
                type_name(v)
            )));
        }
    })
}
fn slot(table: &[Option<(Value, u64)>], value: &Value, hash: u64) -> usize {
    let mask = table.len() - 1;
    let mut i = hash as usize & mask;
    let mut perturb = hash as usize;
    loop {
        let probes = if i + 9 <= mask { 9 } else { 0 };
        for (index, entry) in table.iter().enumerate().skip(i).take(probes + 1) {
            match entry {
                None => return index,
                Some((key, h)) if *h == hash && equal(key, value) => return index,
                _ => {}
            }
        }
        perturb >>= 5;
        i = i.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb) & mask;
    }
}
pub(crate) fn set_order(values: Vec<Value>, secret: &[u8; 16]) -> Result<Vec<Value>, PyError> {
    let mut table = vec![None; 8];
    let mut used = 0;
    for value in values {
        let h = hash(&value, secret)?;
        let index = slot(&table, &value, h);
        if table[index].is_some() {
            continue;
        }
        table[index] = Some((value, h));
        used += 1;
        if used * 5 >= (table.len() - 1) * 3 {
            let min = if used > 50000 { used * 2 } else { used * 4 };
            let mut size = 8;
            while size <= min {
                size *= 2;
            }
            let mut next = vec![None; size];
            for entry in table.into_iter().flatten() {
                let i = slot(&next, &entry.0, entry.1);
                next[i] = Some(entry);
            }
            table = next;
        }
    }
    Ok(table.into_iter().flatten().map(|(v, _)| v).collect())
}

pub(crate) fn integer_limit() -> Result<usize, String> {
    match std::env::var("PYTHONINTMAXSTRDIGITS") {
        Err(_) => Ok(4300),
        Ok(raw) if raw.is_empty() => Ok(4300),
        Ok(raw) => raw.trim_start().parse::<usize>().ok().filter(|v| *v == 0 || (640..=i32::MAX as usize).contains(v)).ok_or_else(|| "Fatal Python error: config_init_int_max_str_digits: PYTHONINTMAXSTRDIGITS: invalid limit; must be >= 640 or 0 for unlimited.\nPython runtime state: preinitialized\n\n".into()),
    }
}

struct Parser {
    chars: Vec<char>,
    at: usize,
    int_limit: usize,
}
enum Container {
    Array(Vec<Value>),
    Object(IndexMap<PyString, Value>),
}
struct Frame {
    container: Container,
    key: Option<PyString>,
    state: u8,
}
impl Parser {
    fn current(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }
    fn whitespace(&mut self) {
        while matches!(self.current(), Some(' ' | '\t' | '\r' | '\n')) {
            self.at += 1;
        }
    }
    fn error(&self, message: &str, at: usize) -> PyError {
        let prefix = &self.chars[..at];
        let line = prefix.iter().filter(|c| **c == '\n').count() + 1;
        let column = prefix
            .iter()
            .rposition(|c| *c == '\n')
            .map_or(at + 1, |last| at - last);
        PyError::new(
            "JSONDecodeError",
            format!("{message}: line {line} column {column} (char {at})"),
        )
    }
    fn string(&mut self) -> Result<PyString, PyError> {
        let start = self.at;
        self.at += 1;
        let mut out = Vec::new();
        while let Some(ch) = self.current() {
            match ch {
                '"' => {
                    self.at += 1;
                    return Ok(PyString(out));
                }
                '\\' => {
                    let slash = self.at;
                    self.at += 1;
                    match self.current() {
                        Some('u') => {
                            let cp = self.hex()?;
                            if (0xd800..=0xdbff).contains(&cp)
                                && self.current() == Some('\\')
                                && self.chars.get(self.at + 1) == Some(&'u')
                            {
                                let old = self.at;
                                self.at += 1;
                                let second = self.hex()?;
                                if (0xdc00..=0xdfff).contains(&second) {
                                    out.push(0x10000 + ((cp - 0xd800) << 10) + second - 0xdc00);
                                } else {
                                    out.push(cp);
                                    self.at = old;
                                }
                            } else {
                                out.push(cp);
                            }
                        }
                        Some(c @ ('"' | '\\' | '/')) => {
                            out.push(u32::from(c));
                            self.at += 1;
                        }
                        Some('b' | 'f' | 'n' | 'r' | 't') => {
                            out.push(match self.current() {
                                Some('b') => 8,
                                Some('f') => 12,
                                Some('n') => 10,
                                Some('r') => 13,
                                _ => 9,
                            });
                            self.at += 1;
                        }
                        Some(_) => return Err(self.error("Invalid \\escape", slash)),
                        None => return Err(self.error("Unterminated string starting at", start)),
                    }
                }
                c if c <= '\u{1f}' => {
                    return Err(self.error("Invalid control character at", self.at));
                }
                c => {
                    out.push(u32::from(c));
                    self.at += 1;
                }
            }
        }
        Err(self.error("Unterminated string starting at", start))
    }
    fn hex(&mut self) -> Result<u32, PyError> {
        let at = self.at;
        self.at += 1;
        let mut n = 0;
        for _ in 0..4 {
            let c = self
                .current()
                .and_then(|c| c.to_digit(16))
                .filter(|_| self.current().is_some_and(|c| c.is_ascii_hexdigit()))
                .ok_or_else(|| self.error("Invalid \\uXXXX escape", at))?;
            n = n * 16 + c;
            self.at += 1;
        }
        Ok(n)
    }
    fn scalar_or_open(&mut self, stack: &mut Vec<Frame>) -> Result<Option<Value>, PyError> {
        match self.current() {
            Some('[' | '{') => {
                let array = self.current() == Some('[');
                self.at += 1;
                stack.push(Frame {
                    container: if array {
                        Container::Array(Vec::new())
                    } else {
                        Container::Object(IndexMap::new())
                    },
                    key: None,
                    state: 0,
                });
                Ok(None)
            }
            Some('"') => self.string().map(|s| Some(Value::string(s))),
            _ => {
                for (literal, value) in [
                    ("null", Value::null()),
                    ("true", Value::new(Kind::Bool(true))),
                    ("false", Value::new(Kind::Bool(false))),
                    ("NaN", nan()),
                    ("Infinity", Value::new(Kind::Float(f64::INFINITY))),
                    ("-Infinity", Value::new(Kind::Float(f64::NEG_INFINITY))),
                ] {
                    if self.chars[self.at..]
                        .iter()
                        .take(literal.len())
                        .copied()
                        .eq(literal.chars())
                    {
                        self.at += literal.len();
                        return Ok(Some(value));
                    }
                }
                let start = self.at;
                if self.current() == Some('-') {
                    self.at += 1;
                }
                let digits_start = self.at;
                match self.current() {
                    Some('0') => self.at += 1,
                    Some('1'..='9') => {
                        while self.current().is_some_and(|c| c.is_ascii_digit()) {
                            self.at += 1;
                        }
                    }
                    _ => return Err(self.error("Expecting value", start)),
                }
                let digits = self.at - digits_start;
                let mut float = false;
                if self.current() == Some('.')
                    && self
                        .chars
                        .get(self.at + 1)
                        .is_some_and(char::is_ascii_digit)
                {
                    float = true;
                    self.at += 2;
                    while self.current().is_some_and(|c| c.is_ascii_digit()) {
                        self.at += 1;
                    }
                }
                if matches!(self.current(), Some('e' | 'E')) {
                    let mut end = self.at + 1;
                    if matches!(self.chars.get(end), Some('+' | '-')) {
                        end += 1;
                    }
                    if self.chars.get(end).is_some_and(char::is_ascii_digit) {
                        float = true;
                        self.at = end + 1;
                        while self.current().is_some_and(|c| c.is_ascii_digit()) {
                            self.at += 1;
                        }
                    }
                }
                let raw: String = self.chars[start..self.at].iter().collect();
                if float {
                    Ok(Some(Value::new(Kind::Float(raw.parse::<f64>().map_err(
                        |e| PyError::new("ValueError", e.to_string()),
                    )?))))
                } else {
                    if self.int_limit != 0 && digits > self.int_limit {
                        return Err(PyError::new(
                            "ValueError",
                            format!(
                                "Exceeds the limit ({} digits) for integer string conversion: value has {digits} digits; use sys.set_int_max_str_digits() to increase the limit",
                                self.int_limit
                            ),
                        ));
                    }
                    Ok(Some(Value::new(Kind::Int(raw.parse::<BigInt>().map_err(
                        |e| PyError::new("ValueError", e.to_string()),
                    )?))))
                }
            }
        }
    }
    fn document(&mut self) -> Result<Value, PyError> {
        if self.current() == Some('\u{feff}') {
            return Err(self.error("Unexpected UTF-8 BOM (decode using utf-8-sig)", 0));
        }
        let mut stack: Vec<Frame> = Vec::new();
        let mut pending = None;
        loop {
            self.whitespace();
            if let Some(value) = pending.take() {
                if let Some(frame) = stack.last_mut() {
                    match &mut frame.container {
                        Container::Array(a) => a.push(value),
                        Container::Object(a) => {
                            if let Some(key) = frame.key.take() {
                                a.insert(key, value);
                            }
                        }
                    }
                    frame.state = 3;
                } else {
                    if self.current().is_some() {
                        return Err(self.error("Extra data", self.at));
                    }
                    return Ok(value);
                }
            } else if let Some(frame) = stack.last() {
                let array = matches!(frame.container, Container::Array(_));
                let close = if array { ']' } else { '}' };
                match frame.state {
                    0 if self.current() == Some(close) => {
                        self.at += 1;
                        pending = stack.pop().map(|f| match f.container {
                            Container::Array(a) => Value::array(a),
                            Container::Object(a) => Value::new(Kind::Object(a)),
                        });
                    }
                    0 if !array => {
                        if self.current() != Some('"') {
                            return Err(self.error(
                                "Expecting property name enclosed in double quotes",
                                self.at,
                            ));
                        }
                        let key = self.string()?;
                        if let Some(f) = stack.last_mut() {
                            f.key = Some(key);
                            f.state = 1;
                        }
                    }
                    1 => {
                        if self.current() != Some(':') {
                            return Err(self.error("Expecting ':' delimiter", self.at));
                        }
                        self.at += 1;
                        if let Some(f) = stack.last_mut() {
                            f.state = 2;
                        }
                    }
                    0 | 2 => {
                        pending = self.scalar_or_open(&mut stack)?;
                    }
                    _ if self.current() == Some(close) => {
                        self.at += 1;
                        pending = stack.pop().map(|f| match f.container {
                            Container::Array(a) => Value::array(a),
                            Container::Object(a) => Value::new(Kind::Object(a)),
                        });
                    }
                    _ if self.current() == Some(',') => {
                        let comma = self.at;
                        self.at += 1;
                        self.whitespace();
                        if self.current() == Some(close) {
                            return Err(self.error(
                                if array {
                                    "Illegal trailing comma before end of array"
                                } else {
                                    "Illegal trailing comma before end of object"
                                },
                                comma,
                            ));
                        }
                        if let Some(f) = stack.last_mut() {
                            f.state = if array { 2 } else { 0 };
                        }
                    }
                    _ => return Err(self.error("Expecting ',' delimiter", self.at)),
                }
            } else {
                pending = self.scalar_or_open(&mut stack)?;
            }
        }
    }
}
fn nan() -> Value {
    static NAN: OnceLock<Value> = OnceLock::new();
    NAN.get_or_init(|| Value::new(Kind::Float(f64::NAN)))
        .clone()
}
pub(crate) fn parse(raw: &str, int_limit: usize) -> Result<Value, PyError> {
    Parser {
        chars: raw.chars().collect(),
        at: 0,
        int_limit,
    }
    .document()
}
