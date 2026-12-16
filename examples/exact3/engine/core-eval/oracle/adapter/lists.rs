use super::narrow;
use super::{dec, k, seq, val, Value, BAD};
fn list(op: u32, a: &[Value], b: &[Value], x: u64) -> Option<Vec<Value>> {
    let (s, t) = (seq(a), seq(b));
    let mut bytes = vec![0; s.len() + t.len()];
    let mut idx = vec![0; 4 * a.len()];
    let n = k::ce_list(op, &s, &t, x, 0, &mut idx, &mut bytes).unwrap();
    if n == BAD {
        return None;
    }
    let mut mem = vec![0; 10 + 3 * a.len()];
    let mut state = [0; 21];
    let handles = super::Handles::default();
    handles.lend(0, &Value::list(a.to_vec()));
    handles.lend(narrow(s.len()), &Value::list(b.to_vec()));
    let mut h = s;
    h.extend(t);
    let start = narrow(h.len());
    assert!(k::ce_list_handles(op, &h, &bytes[..n as usize], &idx, &mut mem, &mut state).unwrap());
    h.extend_from_slice(&bytes[..n as usize]);
    let Value::List(xs) = handles.read(start, &h, &mem, &state) else {
        unreachable!()
    };
    Some(xs.to_vec())
}
pub fn sort_by(a: &[Value], b: &[Value], desc: bool) -> Option<Vec<Value>> {
    list(10, a, b, desc as u64)
}
pub fn concat(a: &[Value], b: &[Value]) -> Vec<Value> {
    list(12, a, b, 0).unwrap()
}
pub fn slice(xs: &[Value], x: f64, y: f64) -> &[Value] {
    let r = k::ce_range(narrow(xs.len()), x, y).unwrap();
    &xs[(r >> 32) as usize..r as u32 as usize]
}
fn find(a: &[Value], b: &Value, strict: bool) -> Option<usize> {
    let i = k::ce_list(13, &seq(a), &val(b), strict as u64, 0, &mut [], &mut []).unwrap();
    (i != BAD).then_some(i as usize)
}
pub fn position(a: &[Value], b: &Value) -> Option<usize> {
    find(a, b, false)
}
pub fn index_of(a: &[Value], b: &Value) -> Option<usize> {
    find(a, b, true)
}
#[derive(Debug, PartialEq)]
pub enum JoinError {
    Type,
    TooLong,
}
pub fn join_into(
    items: &[Value],
    separator: &str,
    limit: usize,
    out: &mut String,
) -> Result<(), JoinError> {
    let input = seq(items);
    let start = out.len();
    let mut bytes = out.as_bytes().to_vec();
    let mut progress = [0];
    loop {
        bytes.resize(super::grown(bytes.len() + 128), 0);
        let e = k::ce_join(
            &input,
            separator.as_bytes(),
            narrow(start),
            limit as u64,
            &mut bytes,
            &mut progress,
        )
        .unwrap();
        if e == BAD - 2 {
            continue;
        }
        bytes.truncate(progress[0] as usize);
        *out = String::from_utf8(bytes).unwrap();
        return match e {
            0 => Ok(()),
            BAD => Err(JoinError::Type),
            _ => Err(JoinError::TooLong),
        };
    }
}
pub fn flat_len(xs: &[Value]) -> Option<usize> {
    let n = k::ce_list(18, &seq(xs), &[], 0, 0, &mut [], &mut []).unwrap();
    (n != BAD).then_some(n as usize)
}
pub fn flat(xs: &[Value]) -> Vec<Value> {
    list(19, xs, &[], 0).unwrap()
}
pub fn sum(xs: &[Value]) -> Option<f64> {
    let mut dst = [0; 9];
    let n = k::ce_list(17, &seq(xs), &[], 0, 0, &mut [], &mut dst).unwrap();
    if n == BAD {
        return None;
    }
    dec(&mut &dst[..]).as_number()
}
