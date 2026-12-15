use super::{fixed_slot, Code, Plan};
use exact_plan::Value;

fn value(bytes: &mut &[u8]) -> Value {
    fn take<'a>(bytes: &mut &'a [u8], n: usize) -> &'a [u8] {
        let (a, b) = bytes.split_at(n);
        *bytes = b;
        a
    }
    match take(bytes, 1)[0] {
        0 => Value::Number(f64::from_le_bytes(take(bytes, 8).try_into().unwrap())),
        1 => Value::Bool(take(bytes, 1)[0] != 0),
        3 => Value::NONE,
        4 => Value::Unit,
        5 => Value::some(value(bytes)),
        tag => {
            let count = u32::from_le_bytes(take(bytes, 4).try_into().unwrap()) as usize;
            if tag == 2 {
                return Value::str(std::str::from_utf8(take(bytes, count)).unwrap());
            }
            let items = (0..count).map(|_| value(bytes)).collect();
            match tag {
                13 => Value::record(items),
                14 => Value::list(items),
                _ => unreachable!(),
            }
        }
    }
}

pub(super) fn evaluate(plan: &Plan, code: Code) -> Option<Value> {
    let (p, rows) = constant_inputs(plan, code);
    let mut size = 256usize;
    loop {
        let mut dst = vec![0; size];
        let n = crate::web_k::web_bindings_constant(
            &plan.code,
            &p,
            &rows,
            &mut vec![0; rows.len() / 3],
            &mut vec![0; size],
            &mut vec![0; size],
            &mut vec![0; size],
            &mut vec![0; size],
            &mut vec![0; size],
            &mut vec![0; size],
            &mut vec![0; size],
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            size = size.checked_mul(2).unwrap();
            continue;
        }
        if n == 0 {
            return None;
        }
        let mut bytes = &dst[..usize::try_from(n).unwrap()];
        let v = value(&mut bytes);
        assert!(bytes.is_empty());
        return Some(v);
    }
}
