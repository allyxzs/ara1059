//! Minimal JSON parser/serializer (std only, zero crates).
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(BTreeMap<String, Value>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self { Value::Obj(m) => m.get(key), _ => None }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self { Value::Num(n) => Some(*n), _ => None }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self { Value::Str(s) => Some(s), _ => None }
    }
    pub fn as_arr(&self) -> Option<&Vec<Value>> {
        match self { Value::Arr(a) => Some(a), _ => None }
    }
}

pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

struct P<'a> { b: &'a [u8], i: usize }
impl<'a> P<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() { self.i += 1; } }
    fn peek(&self) -> Option<u8> { self.b.get(self.i).copied() }
    fn value(&mut self) -> Result<Value, String> {
        self.ws();
        match self.peek().ok_or("unexpected end of JSON")? {
            b'{' => { self.i += 1; let mut m = BTreeMap::new(); self.ws();
                if self.peek() == Some(b'}') { self.i += 1; return Ok(Value::Obj(m)); }
                loop {
                    let k = match self.value()? { Value::Str(s) => s, _ => return Err("object key must be string".into()) };
                    self.ws();
                    if self.peek() != Some(b':') { return Err("expected ':'".into()); }
                    self.i += 1;
                    let v = self.value()?;
                    m.insert(k, v);
                    self.ws();
                    match self.peek() { Some(b',') => { self.i += 1; } Some(b'}') => { self.i += 1; break; } _ => return Err("expected ',' or '}'".into()) }
                }
                Ok(Value::Obj(m)) }
            b'[' => { self.i += 1; let mut a = Vec::new(); self.ws();
                if self.peek() == Some(b']') { self.i += 1; return Ok(Value::Arr(a)); }
                loop {
                    a.push(self.value()?);
                    self.ws();
                    match self.peek() { Some(b',') => { self.i += 1; } Some(b']') => { self.i += 1; break; } _ => return Err("expected ',' or ']'".into()) }
                }
                Ok(Value::Arr(a)) }
            b'"' => Ok(Value::Str(self.string()?)),
            b't' => self.lit("true", Value::Bool(true)),
            b'f' => self.lit("false", Value::Bool(false)),
            b'n' => self.lit("null", Value::Null),
            _ => self.number(),
        }
    }
    fn lit(&mut self, s: &str, v: Value) -> Result<Value, String> {
        if self.b[self.i..].starts_with(s.as_bytes()) { self.i += s.len(); Ok(v) }
        else { Err(format!("invalid literal, expected {s}")) }
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1; // opening quote
        let mut out = String::new();
        loop {
            let c = *self.b.get(self.i).ok_or("unterminated string")?;
            self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let e = *self.b.get(self.i).ok_or("bad escape")?;
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'), b'\\' => out.push('\\'), b'/' => out.push('/'),
                        b'n' => out.push('\n'), b'r' => out.push('\r'), b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'), b'f' => out.push('\u{000c}'),
                        b'u' => {
                            let hex = std::str::from_utf8(self.b.get(self.i..self.i + 4).ok_or("bad \\u")?)
                                .map_err(|_| "bad \\u")?;
                            let mut code = u32::from_str_radix(hex, 16).map_err(|_| "bad \\u")?;
                            self.i += 4;
                            if (0xD800..0xDC00).contains(&code) && self.b.get(self.i..self.i + 2) == Some(b"\\u") {
                                let hex2 = std::str::from_utf8(&self.b[self.i + 2..self.i + 6]).unwrap_or("");
                                if let Ok(lo) = u32::from_str_radix(hex2, 16) {
                                    code = 0x10000 + ((code - 0xD800) << 10) + (lo.wrapping_sub(0xDC00));
                                    self.i += 6;
                                }
                            }
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("bad escape".into()),
                    }
                }
                _ => {
                    // copy full UTF-8 sequence
                    let start = self.i - 1;
                    let len = if c >= 0xF0 { 4 } else if c >= 0xE0 { 3 } else if c >= 0xC0 { 2 } else { 1 };
                    let end = (start + len).min(self.b.len());
                    out.push_str(std::str::from_utf8(&self.b[start..end]).map_err(|_| "invalid UTF-8")?);
                    self.i = end;
                }
            }
        }
        Ok(out)
    }
    fn number(&mut self) -> Result<Value, String> {
        let start = self.i;
        while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1; }
        if start == self.i { return Err("invalid JSON value".into()); }
        std::str::from_utf8(&self.b[start..self.i]).unwrap().parse::<f64>()
            .map(Value::Num).map_err(|_| "invalid number".to_string())
    }
}

pub fn parse(text: &str) -> Result<Value, String> {
    let mut p = P { b: text.as_bytes(), i: 0 };
    let v = p.value()?;
    p.ws();
    if p.i != p.b.len() { return Err("trailing characters after JSON".into()); }
    Ok(v)
}
