use crate::{Shape, k};
use exact_plan::Value;
use std::rc::Rc;

pub fn put(b: &mut Vec<u8>, n: usize) {
    b.extend(u32::try_from(n).unwrap().to_le_bytes());
}
pub fn blob(b: &mut Vec<u8>, s: &[u8]) {
    put(b, s.len());
    b.extend(s);
}
pub fn take<'a>(s: &mut &'a [u8], n: usize) -> &'a [u8] {
    let (x, rest) = s.split_at(n);
    *s = rest;
    x
}
pub fn word(s: &mut &[u8]) -> usize {
    u32::from_le_bytes(take(s, 4).try_into().unwrap()) as usize
}
pub fn long(s: &mut &[u8]) -> u64 {
    u64::from_le_bytes(take(s, 8).try_into().unwrap())
}
pub fn bytes<'a>(s: &mut &'a [u8]) -> &'a [u8] {
    let n = word(s);
    take(s, n)
}
pub fn call(mut send: impl FnMut(&mut [u8]) -> u32) -> Result<Vec<u8>, String> {
    let mut dst = vec![0; 256];
    loop {
        let n = send(&mut dst);
        assert_ne!(n, u32::MAX);
        if n as usize > dst.len() {
            dst.resize(n as usize, 0);
            continue;
        }
        dst.truncate(n as usize);
        let status = dst.remove(0);
        if status != 0 {
            return Err(String::from_utf8(dst).unwrap());
        }
        return Ok(dst);
    }
}

// Rehouse canonical bytes in the return type. The plan file loader has
// a depth guard that does not apply to hand-built shapes.
pub(crate) fn unmarshal(s: &mut &[u8]) -> Value {
    resolve(s, &[])
}

pub(crate) fn resolve(s: &mut &[u8], handles: &[Value]) -> Value {
    match take(s, 1)[0] {
        8 => handles[word(s)].clone(),
        0 => Value::Number(f64::from_bits(long(s))),
        1 => Value::Bool(take(s, 1)[0] != 0),
        2 => Value::str(std::str::from_utf8(bytes(s)).unwrap()),
        3 => Value::Unit,
        4 => Value::Option(None),
        5 => Value::Option(Some(Rc::new(resolve(s, handles)))),
        tag @ (6 | 7) => {
            let v = (0..word(s))
                .map(|_| resolve(s, handles))
                .collect::<Vec<_>>();
            if tag == 6 {
                Value::list(v)
            } else {
                Value::record(v)
            }
        }
        _ => unreachable!(),
    }
}

pub fn from_text(text: &str, ty: &Shape) -> Result<Value, String> {
    let spec = shape(ty);
    let buf = call(|dst| k::jv_from_text(&spec, text.as_bytes(), dst).unwrap())?;
    let mut s = &buf[..];
    let v = unmarshal(&mut s);
    assert!(s.is_empty());
    Ok(v)
}

type Ids = std::collections::HashMap<(bool, usize), usize>;

fn emit(s: &Shape, b: &mut Vec<u8>, ids: &mut Ids, element: bool) -> usize {
    let key = match s {
        Shape::Record(f) if !element => (true, f.as_ptr() as usize),
        _ => (false, s as *const Shape as usize),
    };
    if let Some(id) = ids.get(&key) {
        return *id;
    }
    match s {
        Shape::Unit => b.push(0),
        Shape::Bool => b.push(1),
        Shape::Number => b.push(2),
        Shape::String => b.push(3),
        Shape::Option(v) | Shape::List(v) => {
            let i = emit(v, b, ids, matches!(s, Shape::List(_)));
            b.push(if matches!(s, Shape::Option(_)) { 8 } else { 4 });
            put(b, i);
        }
        Shape::Record(fields) => {
            let kids: Vec<_> = fields.iter().map(|(_, v)| emit(v, b, ids, false)).collect();
            b.push(5);
            put(b, fields.len());
            for ((k, _), i) in fields.iter().zip(kids) {
                put(b, i);
                blob(b, k.as_bytes());
            }
        }
    }

    let id = ids.len();
    ids.insert(key, id);
    id
}

pub fn shape(s: &Shape) -> Vec<u8> {
    let mut b = vec![];
    emit(s, &mut b, &mut Ids::new(), false);
    b
}

pub fn same_shape(a: &Shape, b: &Shape) -> bool {
    let mut spec = vec![];
    let mut ids = Ids::new();
    let x = emit(a, &mut spec, &mut ids, false);
    let y = emit(b, &mut spec, &mut ids, false);
    k::jv_same_shape(&spec, u32::try_from(x).unwrap(), u32::try_from(y).unwrap()).unwrap() != 0
}

pub fn addresses(s: &Shape) -> (Vec<u8>, Vec<u8>) {
    let mut spec = vec![];
    let mut ids = Ids::new();
    emit(s, &mut spec, &mut ids, false);
    let mut bytes = vec![0; ids.len() * 8];
    for ((_, addr), i) in ids {
        bytes[i * 8..i * 8 + 8].copy_from_slice(&(addr as u64).to_le_bytes());
    }
    (spec, bytes)
}
