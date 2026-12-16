// The first probe uses counts alone. Slots outside the authored
// prefix have no corresponding Value loan.
fn written<'a>(slot: usize, slots: usize, old: impl FnOnce() -> &'a exact_plan::Value, b: &exact_plan::Value) -> Option<bool> {
    if !native::ffi::cp_session_authored(slot as u64, slots as u64).unwrap() { return None; }
    let a = old();
    use exact_plan::Value;
    let size = |v: &Value| match v {
        Value::List(items) => items.len() as u64,
        _ => u64::MAX,
    };
    let other = |left: &Value, right: &Value| {
        let reply = native::ffi::cp_session_other(&mut live_bytes(left), &mut live_bytes(right)).unwrap();
        assert!(reply <= 1);
        reply == 1
    };
    let changed = |left: &[u64], right: &[u64]| {
        let reply = native::ffi::cp_session_delta(left, right).unwrap();
        assert!(reply <= 1);
        reply == 1
    };
    match native::ffi::cp_session_written(size(a), size(b)).unwrap() {
        0 => Some(false),
        1 => Some(true),
        2 => Some(match (a,b) {
            (Value::Number(x), Value::Number(y)) => changed(&[x.to_bits()], &[y.to_bits()]),
            _ => other(a,b),
        }),
        3 => {
            let (Value::List(left), Value::List(right)) = (a,b) else { unreachable!() };
            let mut l = [0; 256];
            let mut r = [0; 256];
            let mut n = 0;
            for (x,y) in left.iter().zip(right.iter()) {
                if let (Value::Number(x),Value::Number(y)) = (x,y) {
                    l[n] = x.to_bits();
                    r[n] = y.to_bits();
                    n += 1;
                    if n < l.len() { continue; }
                }
                if n != 0 && changed(&l[..n], &r[..n]) { return Some(true); }
                n = 0;
                if !matches!((x,y), (Value::Number(_),Value::Number(_))) && other(x,y) {
                    return Some(true);
                }
            }
            Some(changed(&l[..n], &r[..n]))
        }
        result => panic!("write projection {result}"),
    }
}
