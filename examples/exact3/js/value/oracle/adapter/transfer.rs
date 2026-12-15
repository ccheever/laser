use crate::bridge::{blob, bytes, call, long, put, shape, take, unmarshal, word};
use crate::json::{self, Json, Number};
use crate::{Shape, k};
use exact_plan::Value;

pub(crate) fn receive(s: &mut &[u8], tag: u8) -> Json {
    match tag {
        3 => Json::String(String::from_utf8(bytes(s).to_vec()).unwrap()),
        4 => Json::Array(
            (0..word(s))
                .map(|_| {
                    let tag = take(s, 1)[0];
                    receive(s, tag)
                })
                .collect(),
        ),
        5 => json::received(
            (0..word(s))
                .map(|_| {
                    let tag = take(s, 1)[0];
                    let key = String::from_utf8(bytes(s).to_vec()).unwrap();
                    (key, receive(s, tag))
                })
                .collect(),
        ),
        _ => {
            let x = long(s);
            match tag {
                0 => Json::Null,
                1 => Json::Bool(x != 0),
                2 => Json::Number(Number::Float(f64::from_bits(x))),
                6 => Json::Number(Number::PosInt(x)),
                7 => Json::Number(Number::NegInt(x as i64)),
                _ => unreachable!(),
            }
        }
    }
}
pub fn tree(s: &[u8], ty: Option<&Shape>) -> Result<json::Reply, json::Error> {
    let spec = ty.map(shape).unwrap_or_default();
    let mut b = vec![0; s.len() + 64];
    loop {
        let n = k::jv_transfer(ty.is_some() as u32, s, &spec, &mut b).unwrap();
        assert_ne!(n, u32::MAX);
        if n as usize > b.len() {
            b.resize(n as usize, 0);
            continue;
        }
        let mut rest = &b[1..n as usize];
        if b[0] != 0 {
            return Err(crate::parse::received(
                b[0],
                long(&mut rest) as usize,
                long(&mut rest) as usize,
            ));
        }
        let tag = take(&mut rest, 1)[0];
        let fields = receive(&mut rest, tag);
        let value = if ty.is_some() {
            match take(&mut rest, 1)[0] {
                0 => Some(Ok(unmarshal(&mut rest))),
                1 => Some(Err(String::from_utf8(rest.to_vec()).unwrap())),
                2 => None,
                _ => unreachable!(),
            }
        } else {
            None
        };
        return Ok(json::Reply { fields, value });
    }
}
pub fn encode(v: &Value, ty: &Shape) -> Result<Json, String> {
    let spec = shape(ty);
    let value = v.to_bytes();
    let b = call(|dst| k::jv_transfer(2, &value, &spec, dst).unwrap())?;
    Ok(receive(&mut &b[1..], b[0]))
}
pub(crate) fn loan(b: &mut Vec<u8>, key: &str, j: &Json) {
    blob(b, key.as_bytes());
    let (tag, bits) = match j {
        Json::Null => (0, 0),
        Json::Bool(x) => (1, *x as u64),
        Json::Number(Number::PosInt(x)) => (6, *x),
        Json::Number(Number::NegInt(x)) => (7, *x as u64),
        Json::Number(Number::Float(x)) => (2, x.to_bits()),
        Json::String(s) => {
            b.push(3);
            blob(b, s.as_bytes());
            return;
        }
        Json::Array(v) => {
            b.push(4);
            put(b, v.len());
            for x in v {
                loan(b, "", x)
            }
            return;
        }
        Json::Object(v) => {
            object_loan(b, v);
            return;
        }
    };
    b.push(tag);
    b.extend(bits.to_le_bytes());
}
pub(crate) fn object_loan(b: &mut Vec<u8>, v: &json::Object) {
    b.push(5);
    put(b, v.len());
    for (k, x) in v.iter() {
        loan(b, k, x)
    }
}

pub fn native(j: &serde_json::Value, ty: &Shape, project: bool) -> Result<Value, String> {
    let buf = crate::declared::loan(j).0;
    read(&buf, ty, project)
}
pub fn decode(j: &Json, ty: &Shape) -> Result<Value, String> {
    let mut b = vec![];
    loan(&mut b, "", j);
    read(&b, ty, false)
}
fn read(buf: &[u8], ty: &Shape, project: bool) -> Result<Value, String> {
    let spec = shape(ty);
    let raw = call(|dst| k::jv_transfer(3 + project as u32, buf, &spec, dst).unwrap())?;
    Ok(unmarshal(&mut &raw[..]))
}
pub fn write(j: &Json, out: &mut String) {
    let mut b = vec![];
    loan(&mut b, "", j);
    let buf = call(|dst| k::jv_transfer(5, &b, &[], dst).unwrap()).unwrap();
    out.push_str(std::str::from_utf8(&buf).unwrap());
}
