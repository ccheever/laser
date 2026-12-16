// Transport for the u32 slice ABI. Split strings at scalar boundaries, never
// at a continuation byte. A deliberately small loan exercises the same path
// for ordinary regression cases as for fields exceeding four GiB.
use crate::kernel::{base_validate, LaserError};
use serde_json::Value;

pub const PART: usize = 65536;
pub const MAX: usize = u32::MAX as usize;

pub fn chunks(mut s: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        if s.is_empty() {
            return None;
        }
        let mut n = s.len().min(PART);
        while !s.is_char_boundary(n) {
            n -= 1;
        }
        let (part, rest) = s.split_at(n);
        s = rest;
        Some(part)
    })
}

pub fn validate(s: &str) {
    for part in chunks(s) {
        assert_eq!(base_validate(part.as_bytes()).unwrap(), part.len() as u64);
    }
}

// For fixed vocabulary lookups and fields with a maximum of 256 bytes,
// any first part is itself already longer than every valid spelling.
pub fn bounded(s: &str) -> &[u8] {
    if s.len() <= PART {
        return s.as_bytes();
    }
    validate(s);
    chunks(s).next().unwrap().as_bytes()
}

pub fn grow(len: usize, extra: usize) -> usize {
    len.saturating_mul(2).saturating_add(extra).min(MAX)
}

// K supplies the entire surrounding result. Expand only the one-byte
// placeholders in that template. Input bytes never become template bytes.
type Quote = fn(&[u8], &mut [u8]) -> Result<i64, LaserError>;
pub fn render(template: &[u8], fields: &[&str], quote: Option<Quote>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buf = Vec::new();
    for &c in template {
        let idx = match c {
            b'~' => 0,
            b'^' if fields.len() == 2 => 1,
            _ => {
                out.push(c);
                continue;
            }
        };
        for chunk in chunks(fields[idx]) {
            if let Some(write) = quote {
                buf.resize(6 * chunk.len() + 2, 0);
                let n = write(chunk.as_bytes(), &mut buf).unwrap() as usize;
                out.extend_from_slice(&buf[1..n - 1]);
            } else {
                validate(chunk);
                out.extend_from_slice(chunk.as_bytes());
            }
        }
    }
    out
}

// Long strings in typed reducer values are opaque. None can be a literal
// reducer key, operation or the four-byte MP4 box tag. Escape the handle
// namespace itself, including object keys. K still selects each output.
#[derive(Default)]
pub struct Strings<'a>(Vec<&'a str>);
impl<'a> Strings<'a> {
    fn token(&mut self, s: &'a str) -> String {
        if s.len() <= PART && !s.starts_with("~@") {
            return s.to_owned();
        }
        validate(s);
        let index = self.0.len();
        self.0.push(s);
        format!("~@{index}")
    }
    fn pack(&mut self, v: &'a Value) -> Value {
        match v {
            Value::String(s) => Value::String(self.token(s)),
            Value::Array(a) => Value::Array(a.iter().map(|v| self.pack(v)).collect()),
            Value::Object(m) => Value::Object(
                m.iter()
                    .map(|(k, v)| (self.token(k), self.pack(v)))
                    .collect(),
            ),
            _ => v.clone(),
        }
    }
    pub fn wire(&mut self, v: &'a Value) -> Vec<u8> {
        serde_json::to_vec(&self.pack(v)).unwrap()
    }
    fn expand(&self, s: String) -> String {
        match s.strip_prefix("~@") {
            None => s,
            Some(index) => self.0[index.parse::<usize>().unwrap()].to_owned(),
        }
    }
    fn unpack(&self, v: Value) -> Value {
        match v {
            Value::String(s) => Value::String(self.expand(s)),
            Value::Array(a) => Value::Array(a.into_iter().map(|v| self.unpack(v)).collect()),
            Value::Object(m) => Value::Object(
                m.into_iter()
                    .map(|(k, v)| (self.expand(k), self.unpack(v)))
                    .collect(),
            ),
            _ => v,
        }
    }
    pub fn decode<T: serde::de::DeserializeOwned>(&self, b: &[u8]) -> T {
        use serde::Deserialize;
        let mut decoder = serde_json::Deserializer::from_slice(b);
        decoder.disable_recursion_limit();
        let value = if self.0.is_empty() {
            T::deserialize(&mut decoder).unwrap()
        } else {
            let raw = Value::deserialize(&mut decoder).unwrap();
            serde_json::from_value(self.unpack(raw)).unwrap()
        };
        decoder.end().unwrap();
        value
    }
}

// Give the writer one empty part for an empty string. Only the K writer
// knows the framing or which bytes need escaping.
pub fn render_parts(s: &str, mut write: impl FnMut(&[u8], bool, bool, &mut [u8]) -> u32) -> String {
    let mut parts = chunks(s).peekable();
    let mut output = Vec::new();
    let mut first = true;
    loop {
        let chunk = parts.next().unwrap_or("");
        let last = parts.peek().is_none();
        let start = output.len();
        output.resize(start + 512 + chunk.len() * 10, 0);
        let n = write(chunk.as_bytes(), first, last, &mut output[start..]) as usize;
        assert!(n <= output.len() - start);
        output.truncate(start + n);
        if last {
            return String::from_utf8(output).unwrap();
        }
        first = false;
    }
}
