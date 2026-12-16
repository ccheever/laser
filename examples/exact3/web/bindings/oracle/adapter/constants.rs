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

fn loan<T: Default + Copy>(size: usize) -> Option<Vec<T>> {
    let mut values = Vec::new();
    values.try_reserve_exact(size).ok()?;
    values.resize(size, T::default());
    Some(values)
}

pub(super) fn evaluate(plan: &Plan, code: Code) -> Option<Value> {
    let (p, rows) = constant_inputs(plan, code);
    let mut size = 256usize;
    loop {
        let mut dst = loan(size)?;
        let n = crate::web_k::web_bindings_constant(
            u32::from(cfg!(target_arch = "aarch64")),
            &plan.code,
            &p,
            &rows,
            &mut loan(rows.len() / 3)?[..],
            &mut loan(size)?[..],
            &mut loan(size)?[..],
            &mut loan(size)?[..],
            &mut loan(size)?[..],
            &mut loan(size)?[..],
            &mut loan(size)?[..],
            &mut loan(size)?[..],
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            size = crate::web_k::next_capacity(size)?;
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
