//! @ref LLP 0001.002#13-data-and-schemas — JSON numbers stay lexemes until an explicit conversion
use super::arg;
use crate::{
    fault::{RuntimeResult, Trap},
    place::Place,
    value::*,
    world::World,
};
use laser_core::Json;
use laser_sema::types::IntKind;

pub(crate) fn error(tag: usize, payload: Vec<Value>) -> Value {
    Value::Enum {
        def: JSON_ERROR,
        variant: tag,
        payload,
    }
}
pub(crate) fn node(tag: usize, payload: Vec<Value>) -> Value {
    Value::Enum {
        def: JSON_VALUE,
        variant: tag,
        payload,
    }
}
pub(crate) fn number(world: &mut World, lexeme: String) -> Value {
    world.heap.frozen(Value::Record {
        def: world.type_def("Number", NUMBER),
        fields: vec![("lexeme".into(), Value::string(lexeme))],
    })
}
pub(crate) fn field(world: &World, v: &Value, name: &str) -> RuntimeResult<Value> {
    let v = if let Value::Frozen(r) = v {
        world.heap.read(&Place::root(*r))?
    } else {
        v.clone()
    };
    let Value::Record { fields, .. } = v else {
        return Err(Trap::type_error("record"));
    };
    fields
        .into_iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v)
        .ok_or_else(|| Trap::type_error("record field"))
}
pub(crate) fn exact_integer(text: &str) -> Option<i128> {
    let (mantissa, exp) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
    let exp = exp.parse::<i64>().ok()?;
    let negative = mantissa.starts_with('-');
    let unsigned = mantissa.trim_start_matches('-');
    let (whole, frac) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    let digits = format!("{whole}{frac}");
    let digits = digits.trim_start_matches('0');
    if digits.is_empty() {
        return Some(0);
    }
    let scale = exp.checked_sub(frac.len() as i64)?;
    let integer = if scale < 0 {
        let remove = usize::try_from(-scale).ok()?;
        let keep = digits.len().checked_sub(remove)?;
        if !digits[keep..].bytes().all(|b| b == b'0') {
            return None;
        }
        digits[..keep].to_string()
    } else {
        if digits.len() as i64 + scale > 39 {
            return None;
        }
        format!("{digits}{}", "0".repeat(scale as usize))
    };
    format!("{}{integer}", if negative { "-" } else { "" })
        .parse()
        .ok()
}
pub(super) fn invoke(world: &mut World, name: &str, args: &mut [Value]) -> RuntimeResult<Value> {
    match name {
        "number.from_i53" => Ok(number(world, arg(args, 0)?.as_int()?.to_string())),
        "number.to_i53" | "number.to_f64" => {
            let lexeme = field(world, arg(args, 0)?, "lexeme")?;
            let lexeme = lexeme.as_str()?;
            if name == "number.to_f64" {
                return Ok(Value::Float(
                    lexeme
                        .parse()
                        .map_err(|_| Trap::type_error("JSON number"))?,
                ));
            }
            Ok(exact_integer(lexeme)
                .and_then(|n| crate::numbers::checked(IntKind::I53, n).ok())
                .map(Value::ok)
                .unwrap_or_else(|| Value::err(error(3, vec![]))))
        }
        "json.limits" => Ok(world.heap.frozen(Value::Record {
            def: world.type_def("Limits", LIMITS),
            fields: vec![
                ("max_bytes".into(), Value::size(1 << 20)),
                ("max_depth".into(), Value::size(128)),
            ],
        })),
        "json.parse" => {
            let max_bytes = field(world, arg(args, 1)?, "max_bytes")?.as_index()?;
            let max_depth = field(world, arg(args, 1)?, "max_depth")?
                .as_index()?
                .min(512);
            let len = match arg(args, 0)? {
                Value::Bytes(b) => b.len(),
                Value::List(xs) => xs.len(),
                _ => return Err(Trap::type_error("byte buffer")),
            };
            if len > max_bytes {
                return Ok(Value::err(error(1, vec![Value::string("max_bytes")])));
            }
            let data = match arg(args, 0)? {
                Value::Bytes(b) => b.to_vec(),
                Value::List(xs) => xs
                    .iter()
                    .map(|v| u8::try_from(v.as_int()?).map_err(|_| Trap::type_error("byte")))
                    .collect::<RuntimeResult<Vec<_>>>()?,
                _ => unreachable!(),
            };
            let Ok(text) = std::str::from_utf8(&data) else {
                return Ok(Value::err(error(0, vec![Value::size(0)])));
            };
            let mut parser = Parser {
                text,
                source: std::sync::Arc::from(text),
                pos: 0,
                depth: max_depth,
            };
            let result = parser.value(world, 0).and_then(|v| {
                parser.space();
                if parser.pos == text.len() {
                    Ok(v)
                } else {
                    Err(error(0, vec![Value::size(parser.pos)]))
                }
            });
            Ok(match result {
                Ok(mut v) => {
                    if let Value::JsonSource { start, end, .. } = &mut v {
                        *start = 0;
                        *end = text.len();
                    }
                    Value::ok(v)
                }
                Err(e) => Value::err(e),
            })
        }
        "json.print" => {
            let text = print(world, arg(args, 0)?)?;
            let Some(Value::List(out)) = args.get_mut(1) else {
                return Err(Trap::type_error("List<u8> output"));
            };
            out.extend(text.bytes().map(|b| Value::Int {
                kind: IntKind::U8,
                value: b as i128,
            }));
            Ok(Value::Unit)
        }
        _ => Err(Trap::type_error(
            "typed JSON dispatch requires a Schema type",
        )),
    }
}
struct Parser<'a> {
    text: &'a str,
    source: std::sync::Arc<str>,
    pos: usize,
    depth: usize,
}
impl Parser<'_> {
    fn space(&mut self) {
        while self
            .text
            .as_bytes()
            .get(self.pos)
            .is_some_and(|b| b" \n\r\t".contains(b))
        {
            self.pos += 1;
        }
    }
    fn string(&mut self) -> Result<String, Value> {
        let start = self.pos;
        self.pos += 1;
        let b = self.text.as_bytes();
        while self.pos < b.len() {
            match b[self.pos] {
                b'\\' => self.pos += 2,
                b'"' => {
                    self.pos += 1;
                    return match Json::parse(&self.text[start..self.pos]) {
                        Ok(Json::String(s)) => Ok(s),
                        _ => Err(error(0, vec![Value::size(start)])),
                    };
                }
                _ => self.pos += 1,
            }
        }
        Err(error(0, vec![Value::size(start)]))
    }
    fn value(&mut self, world: &mut World, depth: usize) -> Result<Value, Value> {
        self.space();
        let start = self.pos;
        let value = self.value_inner(world, depth)?;
        Ok(Value::JsonSource {
            value: Box::new(value),
            source: self.source.clone(),
            start,
            end: self.pos,
        })
    }
    fn value_inner(&mut self, world: &mut World, depth: usize) -> Result<Value, Value> {
        self.space();
        if depth > self.depth {
            return Err(error(1, vec![Value::string("max_depth")]));
        }
        let start = self.pos;
        let bytes = self.text.as_bytes();
        match bytes.get(start) {
            Some(b'n') if self.text[start..].starts_with("null") => {
                self.pos += 4;
                Ok(node(0, vec![]))
            }
            Some(b't') if self.text[start..].starts_with("true") => {
                self.pos += 4;
                Ok(node(1, vec![Value::Bool(true)]))
            }
            Some(b'f') if self.text[start..].starts_with("false") => {
                self.pos += 5;
                Ok(node(1, vec![Value::Bool(false)]))
            }
            Some(b'"') => Ok(node(3, vec![Value::string(self.string()?)])),
            Some(b'[') | Some(b'{') => {
                let object = bytes[start] == b'{';
                let end = if object { b'}' } else { b']' };
                self.pos += 1;
                self.space();
                let mut entries = vec![];
                if bytes.get(self.pos) == Some(&end) {
                    self.pos += 1;
                    return Ok(node(if object { 5 } else { 4 }, vec![Value::List(entries)]));
                }
                loop {
                    self.space();
                    let key = if object {
                        if bytes.get(self.pos) != Some(&b'"') {
                            return Err(error(0, vec![Value::size(self.pos)]));
                        }
                        let k = self.string()?;
                        self.space();
                        if bytes.get(self.pos) != Some(&b':') {
                            return Err(error(0, vec![Value::size(self.pos)]));
                        }
                        self.pos += 1;
                        Some(k)
                    } else {
                        None
                    };
                    let value = self.value(world, depth + 1)?;
                    entries.push(if let Some(k) = key {
                        Value::Tuple(vec![Value::string(k), value])
                    } else {
                        value
                    });
                    self.space();
                    match bytes.get(self.pos) {
                        Some(b) if *b == end => {
                            self.pos += 1;
                            break;
                        }
                        Some(b',') => self.pos += 1,
                        _ => return Err(error(0, vec![Value::size(self.pos)])),
                    }
                }
                Ok(node(if object { 5 } else { 4 }, vec![Value::List(entries)]))
            }
            Some(b'-' | b'0'..=b'9') => {
                if bytes.get(self.pos) == Some(&b'-') {
                    self.pos += 1;
                }
                match bytes.get(self.pos) {
                    Some(b'0') => self.pos += 1,
                    Some(b'1'..=b'9') => {
                        self.pos += 1;
                        while bytes.get(self.pos).is_some_and(u8::is_ascii_digit) {
                            self.pos += 1;
                        }
                    }
                    _ => return Err(error(0, vec![Value::size(start)])),
                }
                if bytes.get(self.pos) == Some(&b'.') {
                    self.pos += 1;
                    let p = self.pos;
                    while bytes.get(self.pos).is_some_and(u8::is_ascii_digit) {
                        self.pos += 1;
                    }
                    if p == self.pos {
                        return Err(error(0, vec![Value::size(start)]));
                    }
                }
                if matches!(bytes.get(self.pos), Some(b'e' | b'E')) {
                    self.pos += 1;
                    if matches!(bytes.get(self.pos), Some(b'+' | b'-')) {
                        self.pos += 1;
                    }
                    let p = self.pos;
                    while bytes.get(self.pos).is_some_and(u8::is_ascii_digit) {
                        self.pos += 1;
                    }
                    if p == self.pos {
                        return Err(error(0, vec![Value::size(start)]));
                    }
                }
                Ok(node(
                    2,
                    vec![number(world, self.text[start..self.pos].into())],
                ))
            }
            _ => Err(error(0, vec![Value::size(start)])),
        }
    }
}
pub(crate) fn print(world: &World, value: &Value) -> RuntimeResult<String> {
    if let Value::JsonSource {
        source, start, end, ..
    } = value
    {
        return Ok(source[*start..*end].into());
    }
    let Value::Enum {
        variant, payload, ..
    } = value
    else {
        return Err(Trap::type_error("JSON Value"));
    };
    Ok(match variant {
        0 => "null".into(),
        1 => arg(payload, 0)?.as_bool()?.to_string(),
        2 => field(world, arg(payload, 0)?, "lexeme")?.as_str()?.into(),
        3 => Json::from(arg(payload, 0)?.as_str()?).to_string_compact(),
        4 | 5 => {
            let Value::List(xs) = arg(payload, 0)? else {
                return Err(Trap::type_error("JSON array/object"));
            };
            let mut parts = vec![];
            for x in xs {
                if *variant == 4 {
                    parts.push(print(world, x)?);
                } else {
                    let Value::Tuple(pair) = x else {
                        return Err(Trap::type_error("JSON entry"));
                    };
                    parts.push(format!(
                        "{}:{}",
                        Json::from(arg(pair, 0)?.as_str()?).to_string_compact(),
                        print(world, arg(pair, 1)?)?
                    ));
                }
            }
            format!(
                "{}{}{}",
                if *variant == 4 { "[" } else { "{" },
                parts.join(","),
                if *variant == 4 { "]" } else { "}" }
            )
        }
        _ => return Err(Trap::type_error("JSON Value tag")),
    })
}
