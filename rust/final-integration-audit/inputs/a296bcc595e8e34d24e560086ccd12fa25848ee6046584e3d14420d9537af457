//! CPython JSON syntax diagnostics. Positions count Unicode code points.
use crate::pycompat::PyError;

type SyntaxError = (&'static str, usize);

struct Parser {
    chars: Vec<char>,
    at: usize,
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

    fn string(&mut self) -> Result<(), SyntaxError> {
        let start = self.at;
        self.at += 1;
        while let Some(ch) = self.current() {
            match ch {
                '"' => {
                    self.at += 1;
                    return Ok(());
                }
                '\\' => {
                    let slash = self.at;
                    self.at += 1;
                    match self.current() {
                        Some('"' | '\\' | '/' | 'b' | 'f' | 'n' | 'r' | 't') => self.at += 1,
                        Some('u') => {
                            let escape = self.at;
                            self.at += 1;
                            for _ in 0..4 {
                                if !self.current().is_some_and(|c| c.is_ascii_hexdigit()) {
                                    return Err(("Invalid \\uXXXX escape", escape));
                                }
                                self.at += 1;
                            }
                        }
                        Some(_) => return Err(("Invalid \\escape", slash)),
                        None => return Err(("Unterminated string starting at", start)),
                    }
                }
                c if c <= '\u{1f}' => {
                    return Err(("Invalid control character at", self.at));
                }
                _ => self.at += 1,
            }
        }
        Err(("Unterminated string starting at", start))
    }

    fn number(&mut self) -> Result<(), SyntaxError> {
        let start = self.at;
        if self.current() == Some('-') {
            self.at += 1;
        }
        match self.current() {
            Some('0') => self.at += 1,
            Some('1'..='9') => {
                self.at += 1;
                while self.current().is_some_and(|c| c.is_ascii_digit()) {
                    self.at += 1;
                }
            }
            _ => return Err(("Expecting value", start)),
        }
        if self.current() == Some('.')
            && self
                .chars
                .get(self.at + 1)
                .is_some_and(char::is_ascii_digit)
        {
            self.at += 2;
            while self.current().is_some_and(|c| c.is_ascii_digit()) {
                self.at += 1;
            }
        }
        if matches!(self.current(), Some('e' | 'E')) {
            let mut exponent = self.at + 1;
            if matches!(self.chars.get(exponent), Some('+' | '-')) {
                exponent += 1;
            }
            if self.chars.get(exponent).is_some_and(char::is_ascii_digit) {
                self.at = exponent + 1;
                while self.current().is_some_and(|c| c.is_ascii_digit()) {
                    self.at += 1;
                }
            }
        }
        Ok(())
    }

    fn value(&mut self) -> Result<(), SyntaxError> {
        match self.current() {
            Some('"') => self.string(),
            Some('{') => self.object(),
            Some('[') => self.array(),
            Some('-' | '0'..='9') => self.number(),
            _ => {
                for literal in ["null", "true", "false", "NaN", "Infinity", "-Infinity"] {
                    let length = literal.chars().count();
                    if self.chars[self.at..]
                        .iter()
                        .take(length)
                        .copied()
                        .eq(literal.chars())
                    {
                        self.at += length;
                        return Ok(());
                    }
                }
                Err(("Expecting value", self.at))
            }
        }
    }

    fn object(&mut self) -> Result<(), SyntaxError> {
        self.at += 1;
        self.whitespace();
        if self.current() == Some('}') {
            self.at += 1;
            return Ok(());
        }
        loop {
            if self.current() != Some('"') {
                return Err(("Expecting property name enclosed in double quotes", self.at));
            }
            self.string()?;
            self.whitespace();
            if self.current() != Some(':') {
                return Err(("Expecting ':' delimiter", self.at));
            }
            self.at += 1;
            self.whitespace();
            self.value()?;
            self.whitespace();
            match self.current() {
                Some('}') => {
                    self.at += 1;
                    return Ok(());
                }
                Some(',') => {
                    let comma = self.at;
                    self.at += 1;
                    self.whitespace();
                    if self.current() == Some('}') {
                        return Err(("Illegal trailing comma before end of object", comma));
                    }
                }
                _ => return Err(("Expecting ',' delimiter", self.at)),
            }
        }
    }

    fn array(&mut self) -> Result<(), SyntaxError> {
        self.at += 1;
        self.whitespace();
        if self.current() == Some(']') {
            self.at += 1;
            return Ok(());
        }
        loop {
            self.value()?;
            self.whitespace();
            match self.current() {
                Some(']') => {
                    self.at += 1;
                    return Ok(());
                }
                Some(',') => {
                    let comma = self.at;
                    self.at += 1;
                    self.whitespace();
                    if self.current() == Some(']') {
                        return Err(("Illegal trailing comma before end of array", comma));
                    }
                }
                _ => return Err(("Expecting ',' delimiter", self.at)),
            }
        }
    }

    fn document(&mut self) -> Result<(), SyntaxError> {
        if self.current() == Some('\u{feff}') {
            return Err(("Unexpected UTF-8 BOM (decode using utf-8-sig)", 0));
        }
        self.whitespace();
        self.value()?;
        self.whitespace();
        if self.current().is_some() {
            return Err(("Extra data", self.at));
        }
        Ok(())
    }
}

pub(super) fn error(raw: &str) -> PyError {
    let mut parser = Parser {
        chars: raw.chars().collect(),
        at: 0,
    };
    let (message, at) = parser.document().err().unwrap_or(("Expecting value", 0));
    let prefix = &parser.chars[..at];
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
