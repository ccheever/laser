//! Small, strict JSON reader for the export; no dependencies or executable input.
use std::collections::BTreeMap;

#[derive(Debug)]
pub enum Json {
    Object(BTreeMap<String, Json>),
    Array(Vec<Json>),
    String(String),
    Number(usize),
    Bool(bool),
    Null,
}
impl Json {
    pub fn field(&self, key: &str) -> Result<&Self, String> {
        self.optional(key)?.ok_or_else(|| format!("missing {key}"))
    }
    pub fn optional(&self, key: &str) -> Result<Option<&Self>, String> {
        match self {
            Self::Object(m) => Ok(m.get(key)),
            _ => Err("expected object".into()),
        }
    }
    pub fn string(&self) -> Result<&str, String> {
        match self {
            Self::String(s) => Ok(s),
            _ => Err("expected string".into()),
        }
    }
    pub fn number(&self) -> Result<usize, String> {
        match self {
            Self::Number(n) => Ok(*n),
            _ => Err("expected unsigned integer".into()),
        }
    }
    pub fn array(&self) -> Result<&[Self], String> {
        match self {
            Self::Array(a) => Ok(a),
            _ => Err("expected array".into()),
        }
    }
}

pub fn parse(text: &str) -> Result<Json, String> {
    let mut p = Parser {
        bytes: text.as_bytes(),
        pos: 0,
    };
    let value = p.value(0)?;
    p.space();
    if p.pos != p.bytes.len() {
        return Err("trailing JSON".into());
    }
    Ok(value)
}
struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl Parser<'_> {
    fn space(&mut self) {
        while self
            .bytes
            .get(self.pos)
            .is_some_and(|b| matches!(b, b' ' | b'\n' | b'\r' | b'\t'))
        {
            self.pos += 1;
        }
    }
    fn take(&mut self, b: u8) -> bool {
        self.space();
        if self.bytes.get(self.pos) == Some(&b) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn string(&mut self) -> Result<String, String> {
        if !self.take(b'"') {
            return Err("expected JSON string".into());
        }
        let mut out = Vec::new();
        loop {
            let b = *self.bytes.get(self.pos).ok_or("unterminated string")?;
            self.pos += 1;
            match b {
                b'"' => return String::from_utf8(out).map_err(|e| e.to_string()),
                b'\\' => {
                    let escape = *self.bytes.get(self.pos).ok_or("truncated escape")?;
                    self.pos += 1;
                    match escape {
                        b'"' | b'\\' | b'/' => out.push(escape),
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'u' => {
                            let digits = self
                                .bytes
                                .get(self.pos..self.pos + 4)
                                .ok_or("truncated unicode escape")?;
                            let n = u32::from_str_radix(
                                std::str::from_utf8(digits).map_err(|e| e.to_string())?,
                                16,
                            )
                            .map_err(|e| e.to_string())?;
                            let c = char::from_u32(n)
                                .ok_or("surrogate escapes unsupported in image manifest")?;
                            out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                            self.pos += 4;
                        }
                        _ => return Err("invalid JSON escape".into()),
                    }
                }
                0..=31 => return Err("control byte in JSON string".into()),
                _ => out.push(b),
            }
        }
    }
    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > 32 {
            return Err("JSON nesting exceeds 32".into());
        }
        self.space();
        match self.bytes.get(self.pos) {
            Some(b'{') => {
                self.pos += 1;
                let mut out = BTreeMap::new();
                if self.take(b'}') {
                    return Ok(Json::Object(out));
                }
                loop {
                    let key = self.string()?;
                    if !self.take(b':') {
                        return Err("expected colon".into());
                    }
                    if out.insert(key, self.value(depth + 1)?).is_some() {
                        return Err("duplicate JSON key".into());
                    }
                    if self.take(b'}') {
                        return Ok(Json::Object(out));
                    }
                    if !self.take(b',') {
                        return Err("expected comma".into());
                    }
                }
            }
            Some(b'[') => {
                self.pos += 1;
                let mut out = Vec::new();
                if self.take(b']') {
                    return Ok(Json::Array(out));
                }
                loop {
                    out.push(self.value(depth + 1)?);
                    if self.take(b']') {
                        return Ok(Json::Array(out));
                    }
                    if !self.take(b',') {
                        return Err("expected comma".into());
                    }
                }
            }
            Some(b'"') => Ok(Json::String(self.string()?)),
            Some(b'0'..=b'9') => {
                let start = self.pos;
                while self.bytes.get(self.pos).is_some_and(u8::is_ascii_digit) {
                    self.pos += 1;
                }
                let s = std::str::from_utf8(&self.bytes[start..self.pos]).unwrap();
                if s.len() > 1 && s.starts_with('0') {
                    return Err("leading zero in JSON integer".into());
                }
                Ok(Json::Number(s.parse::<usize>().map_err(|e| e.to_string())?))
            }
            _ => {
                for (s, v) in [
                    ("true", Json::Bool(true)),
                    ("false", Json::Bool(false)),
                    ("null", Json::Null),
                ] {
                    if self.bytes[self.pos..].starts_with(s.as_bytes()) {
                        self.pos += s.len();
                        return Ok(v);
                    }
                }
                Err(format!("invalid JSON at {}", self.pos))
            }
        }
    }
}
