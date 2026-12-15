mod wire;
use exact_plan::{Plan, TypesId, Value};
use std::rc::Rc;
use wire::{pack, width, Columns};
const LIMIT: &str = "observation data exceeds the K buffer limit";
mod k {
    include!("bindings.rs");
}
pub const PERSIST_LIMIT: usize = 16384;
pub const OBSERVED_MAX_BYTES: usize = 2097152;
pub const OBSERVED_MAX_VALUES: usize = 65536;

fn append(out: &mut String, mut f: impl FnMut(&mut [u8]) -> i64) {
    let mut dst = vec![0; 128];
    loop {
        let n = f(&mut dst);
        if n == -1 {
            width(dst.len() * 2).expect(LIMIT);
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        assert!(n >= 0);
        out.push_str(std::str::from_utf8(&dst[..n as usize]).unwrap());
        return;
    }
}
pub fn quote_json(s: &str, out: &mut String) {
    width(s.len()).expect(LIMIT);
    append(out, |dst| k::obs_quote(s.as_bytes(), dst).unwrap())
}
pub fn encode(v: &Value, out: &mut String) {
    let (mut rows, mut text) = (vec![], vec![]);
    pack(v, &mut rows, &mut text).expect(LIMIT);
    let mut stack = vec![0; rows.len() / 3];
    append(out, |dst| {
        k::obs_encode(&rows, &text, &mut stack, dst).unwrap()
    })
}
pub fn decode_string(s: &[u8]) -> Option<String> {
    width(s.len())?;
    let mut dst = vec![0; s.len()];
    let n = k::obs_string(s, &mut dst).ok()?;
    dst.truncate(n.try_into().ok()?);
    String::from_utf8(dst).ok()
}
fn unpack(rows: &mut std::slice::ChunksExact<u32>, text: &[u8]) -> Value {
    let r = rows.next().unwrap();
    let a = r[1] as usize;
    match r[0] {
        0 => Value::Number(f64::from_bits(a as u64 | ((r[2] as u64) << 32))),
        1 => Value::Bool(a != 0),
        2 => Value::str(std::str::from_utf8(&text[a..a + r[2] as usize]).unwrap()),
        3 => Value::Unit,
        4 => Value::Option((a != 0).then(|| Rc::new(unpack(rows, text)))),
        5 => Value::list((0..a).map(|_| unpack(rows, text)).collect()),
        6 => Value::record((0..a).map(|_| unpack(rows, text)).collect()),
        _ => unreachable!(),
    }
}
fn read(
    p: &Plan,
    t: TypesId,
    s: &[u8],
    observed: bool,
    examined: impl FnOnce(usize),
) -> Option<Value> {
    if observed && !k::obs_admit(s.len() as u64).ok()? {
        return None;
    }
    width(s.len())?;
    let c = Columns::read(p)?;
    let mut meta = [0];
    let count = 3 * if observed {
        (33 * (s.len() + 1)).min(OBSERVED_MAX_VALUES)
    } else {
        3 * (s.len() + 1)
    };
    width(count)?;
    let mut rows = vec![0; count];
    let mut text = vec![0; s.len()];
    let n = k::obs_decode(
        s, t.0, observed, &c.types, &c.fields, &c.names, &mut rows, &mut text, &mut meta,
    )
    .ok()?;
    if meta[0] == u32::MAX {
        panic!("invalid observation plan row");
    }
    if meta[0] != 0 {
        examined(meta[0] as usize - 1)
    }
    (n != 0).then(|| unpack(&mut rows[..n as usize].chunks_exact(3), &text))
}
pub fn decode(p: &Plan, t: TypesId, s: &[u8]) -> Option<Value> {
    read(p, t, s, false, |_| {})
}
pub fn decode_observed(p: &Plan, t: TypesId, s: &str, f: impl FnOnce(usize)) -> Option<Value> {
    read(p, t, s.as_bytes(), true, f)
}
pub fn state_schema(p: &Plan) -> Result<String, String> {
    let c = Columns::read(p).ok_or(LIMIT)?;
    let mut dst = [0; 64];
    width(33 * p.types.len()).ok_or(LIMIT)?;
    let mut memo = vec![0; 33 * p.types.len()];
    let size = 64 + c.names.len() + 64 * (p.types.len() + p.fields.len() + p.slots.len());
    width(size).ok_or(LIMIT)?;
    let mut buf = vec![0; size];
    loop {
        match k::obs_schema(
            &c.types, &c.fields, &c.slots, &c.names, &mut buf, &mut memo, &mut dst,
        )
        .unwrap()
        {
            1 => return Ok(String::from_utf8(dst.to_vec()).unwrap()),
            3 => panic!("invalid observation plan row"),
            2 => return Err("state schema exceeds 64 levels; simplify the state type".into()),
            _ => {
                width(buf.len() * 2).ok_or(LIMIT)?;
                buf.resize(buf.len() * 2, 0)
            }
        }
    }
}
