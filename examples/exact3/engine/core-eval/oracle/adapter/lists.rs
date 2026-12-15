use super::{dec, k, seq, val, Value, BAD};
fn list(op: u32, a: &[Value], b: &[Value], x: u64) -> Option<Vec<Value>> {
    let (s, t) = (seq(a), seq(b));
    let mut bytes = vec![0; s.len() + t.len()];
    let n = k::ce_list(op, &s, &t, x, 0, &mut vec![0; 4 * a.len()], &mut bytes).unwrap();
    if n == BAD {
        return None;
    }
    let Value::List(xs) = dec(&mut &bytes[..n as usize]) else {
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
    let r = k::ce_range(xs.len() as u32, x, y).unwrap();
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
