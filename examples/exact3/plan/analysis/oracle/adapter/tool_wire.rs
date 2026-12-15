use exact_js_value::Shape;
use serde_json::Value as Json;

fn node(b: &mut Vec<u8>, kind: u8, f: impl FnOnce(&mut Vec<u8>)) {
    let at = b.len();
    b.push(kind);
    b.extend([0; 4]);
    f(b);
    let len = u32::try_from(b.len() - at).unwrap();
    b[at + 1..at + 5].copy_from_slice(&len.to_le_bytes());
}
fn shape(b: &mut Vec<u8>, v: &Shape) {
    match v {
        Shape::Number => node(b, 0, |_| {}),
        Shape::Bool => node(b, 1, |_| {}),
        Shape::String => node(b, 2, |_| {}),
        Shape::Unit => node(b, 3, |_| {}),
        Shape::Option(t) => node(b, 4, |b| shape(b, t)),
        Shape::List(t) => node(b, 5, |b| shape(b, t)),
        Shape::Record(fields) => node(b, 6, |b| {
            for (k, x) in fields {
                super::put(b, k);
                shape(b, x)
            }
        }),
    }
}
fn json(b: &mut Vec<u8>, v: &Json) {
    match v {
        Json::Number(n) if n.is_u64() => {
            node(b, 7, |b| b.extend(n.as_u64().unwrap().to_le_bytes()))
        }
        Json::Number(n) if n.is_i64() => {
            node(b, 8, |b| b.extend(n.as_i64().unwrap().to_le_bytes()))
        }
        Json::Number(n) => node(b, 0, |b| b.extend(n.as_f64().unwrap().to_le_bytes())),
        Json::Bool(v) => node(b, 1, |b| b.push(*v as u8)),
        Json::String(s) => node(b, 2, |b| b.extend(s.as_bytes())),
        Json::Null => node(b, 3, |_| {}),
        Json::Array(items) => node(b, 5, |b| {
            for item in items {
                json(b, item)
            }
        }),
        Json::Object(fields) => node(b, 6, |b| {
            for (k, x) in fields {
                super::put(b, k);
                json(b, x)
            }
        }),
    }
}
pub fn pack(v: &Json, t: &Shape, path: &str) -> Vec<u8> {
    let mut b = vec![];
    super::put(&mut b, path);
    shape(&mut b, t);
    json(&mut b, v);
    b
}
