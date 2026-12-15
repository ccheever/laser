use crate::k;
use exact_plan::{FetchesRow, Plan, TypesId, Value};
use serde_json::Value as Json;

pub enum Error {
    Shape(String),
    Data(String, String),
    Unavailable(String),
}

fn word(b: &[u8]) -> usize {
    u32::from_le_bytes(b[..4].try_into().unwrap()) as usize
}
fn text(b: &[u8]) -> String {
    std::str::from_utf8(b).unwrap().into()
}
fn pair(b: &[u8]) -> (String, String) {
    let n = 4 + word(b);
    (text(&b[4..n]), text(&b[n..]))
}

pub fn project(plan: &Plan, row: &FetchesRow, ty: TypesId, body: &[u8]) -> Result<Value, Error> {
    let spec = crate::table::source(plan, row, ty);
    let mut dst = vec![0; body.len() + 128];
    loop {
        let n = k::jv_project_source(&spec, body, &mut dst).unwrap();
        assert_ne!(n, u32::MAX);
        if n as usize > dst.len() {
            dst.resize(n as usize, 0);
            continue;
        }
        let b = &dst[1..n as usize];
        return match dst[0] {
            0 => Ok(Value::from_bytes(b).unwrap()),
            1 => Err(Error::Shape(text(b))),
            2 => {
                let (c, m) = pair(b);
                Err(Error::Data(m, c))
            }
            3 => Err(Error::Unavailable(text(b))),
            4 => panic!("{}", text(b)),
            _ => unreachable!(),
        };
    }
}

fn blob(buf: &mut Vec<u8>, s: &str) {
    buf.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    buf.extend(s.as_bytes());
}

// Preserve each native reference alongside its preorder index.
pub(crate) fn loan(root: &Json) -> (Vec<u8>, Vec<&Json>) {
    let mut refs = vec![];
    let mut buf = vec![];
    let mut pending = vec![("", root)];
    while let Some((key, j)) = pending.pop() {
        refs.push(j);
        blob(&mut buf, key);
        let (tag, bits) = match j {
            Json::Null => (0, 0),
            Json::Bool(x) => (1, *x as u64),
            Json::Number(x) if x.is_u64() => (6, x.as_u64().unwrap()),
            Json::Number(x) if x.is_i64() => (7, x.as_i64().unwrap() as u64),
            Json::Number(x) => (2, x.as_f64().unwrap().to_bits()),
            Json::String(s) => {
                buf.push(3);
                blob(&mut buf, s);
                continue;
            }
            Json::Array(v) => {
                buf.push(4);
                buf.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
                pending.extend(v.iter().rev().map(|j| ("", j)));
                continue;
            }
            Json::Object(v) => {
                buf.push(5);
                buf.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
                pending.extend(v.iter().rev().map(|(s, j)| (s.as_str(), j)));
                continue;
            }
        };
        buf.push(tag);
        buf.extend(bits.to_le_bytes());
    }
    (buf, refs)
}

pub fn pointer<'a>(json: &'a Json, pointer: &str) -> Option<&'a Json> {
    let (buf, refs) = loan(json);
    refs.get(k::jv_lookup(&buf, pointer.as_bytes()).unwrap() as usize)
        .copied()
}

pub fn array_index(token: &str) -> Option<usize> {
    let x = k::jv_array_index(token.as_bytes()).unwrap();
    x.ok.then_some(x.value as usize)
}

pub fn graphql_error(json: &Json) -> Option<(String, String)> {
    let (buf, _) = loan(json);
    let mut dst = vec![0; buf.len() + 64];
    let n = k::jv_graphql(&buf, &mut dst).unwrap();
    (n != 0).then(|| pair(&dst[..n as usize]))
}
