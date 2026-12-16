// A foreign Value is materialized only from K's completed JSON. All
// merging, sorting, escaping and validation happen before publication.
use crate::{
    bridge::{library as k, pack::Loan},
    spec::OpSpec,
};
use serde_json::Value;

pub fn input(op: &OpSpec) -> Value {
    let (loan, rows) = Loan::table(std::slice::from_ref(op));
    let mut dst = vec![0; 2048];
    loop {
        let n = k::xcli_input(&loan.0, rows[0], &mut dst).unwrap();
        if n >= 0 {
            return serde_json::from_slice(&dst[..n as usize]).unwrap();
        }
        assert_eq!(n, -1);
        grow(&mut dst);
    }
}
pub fn output(op: &OpSpec) -> Value {
    let (loan, rows) = Loan::table(std::slice::from_ref(op));
    let mut tape = vec![0; 32768];
    let mut result = vec![0; 16384];
    let mut doc = vec![0; 32768];
    let mut dst = vec![0; 16384];
    loop {
        let n =
            k::xcli_output(&loan.0, rows[0], &mut tape, &mut result, &mut doc, &mut dst).unwrap();
        match n {
            -1 => {
                grow(&mut doc);
                grow(&mut result);
                grow(&mut tape);
                grow(&mut dst);
            }
            -4..=-2 => failure(&loan.0, rows[0], &mut tape, &mut result, &mut dst),
            _ => return value(&dst[..n.try_into().unwrap()], &mut tape),
        }
    }
}

pub(crate) fn failure(
    g: &[u8],
    row: u32,
    tape: &mut [u32],
    result: &mut [u8],
    dst: &mut Vec<u8>,
) -> ! {
    let mut failure = vec![0; 256];
    loop {
        let n = k::xcli_schema_error(g, row, tape, result, &mut failure, dst).unwrap();
        if n != -1 {
            panic!("{}", std::str::from_utf8(&dst[..n.try_into().unwrap()]).unwrap());
        }
        grow(&mut failure);
        grow(dst);
    }
}

// K has validated, sorted and composed the entire value. Only construct
// the foreign enum from its tags. No Rust reader sees nested input.
pub(crate) fn value(bytes: &[u8], slots: &mut Vec<u32>) -> Value {
    fn take(bytes: &[u8], slots: &mut &[u32]) -> Value {
        let (head, rest) = slots.split_at(3);
        *slots = rest;
        let raw = &bytes[head[1] as usize..head[2] as usize];
        match head[0] {
            1 => {
                let mut map = serde_json::Map::new();
                while slots[0] != 3 {
                    let Value::String(key) = take(bytes, slots) else { unreachable!() };
                    map.insert(key, take(bytes, slots));
                }
                *slots = &slots[3..];
                Value::Object(map)
            }
            2 => {
                let mut array = vec![];
                while slots[0] != 3 {
                    array.push(take(bytes, slots));
                }
                *slots = &slots[3..];
                Value::Array(array)
            }
            4 => Value::from(std::str::from_utf8(raw).unwrap().parse::<f64>().unwrap()),
            0 => serde_json::from_slice(raw).unwrap(),
            _ => unreachable!(),
        }
    }
    loop {
        let n = k::xcli_value_tokens(bytes, slots).unwrap();
        if n == -1 {
            grow(slots);
            continue;
        }
        let mut tags = &slots[..usize::try_from(n).unwrap()];
        let result = take(bytes, &mut tags);
        assert!(tags.is_empty());
        return result;
    }
}

pub(crate) fn grow<T: Default + Clone>(buf: &mut Vec<T>) {
    let len = buf.len().saturating_mul(2).min(u32::MAX as usize);
    assert!(len > buf.len(), "catalog loan reached ABI limit");
    buf.resize(len, T::default());
}
