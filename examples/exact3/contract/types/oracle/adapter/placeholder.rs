use crate::{Shapes, Ty, TypeError};
use contract_syntax::{Expr, Span};
use ct_ffi::placeholder::ffi as k;
use exact_plan::Value;
#[path = "ph_wire.rs"]
mod wire;

fn text(bytes: &[u8], start: u32, len: u32) -> &str {
    std::str::from_utf8(&bytes[start as usize..][..len as usize]).unwrap()
}
fn value(v: &[u32], slot: usize, dst: &[u8]) -> Value {
    let a = v[slot + 1];
    let b = v[slot + 2];
    let children = || {
        (0..b)
            .map(|i| value(v, a as usize + 4 * i as usize, dst))
            .collect::<Vec<_>>()
    };
    match v[slot] {
        0 => Value::Number(f64::from_bits(u64::from(a) | (u64::from(b) << 32))),
        1 => Value::str(text(dst, a, b)),
        2 => Value::Bool(a != 0),
        3 => Value::Unit,
        4 => Value::Option(None),
        5 => Value::some(value(v, a as usize, dst)),
        6 => Value::list(children()),
        7 => Value::record(children()),
        _ => panic!("invalid K value"),
    }
}
fn run(w: wire::Wire, zero: bool) -> Result<Value, Vec<TypeError>> {
    let mut cap = w.rows.len().max(64);
    loop {
        let mut stack = vec![0; cap];
        let mut z = vec![0; cap];
        let mut v = vec![0; cap];
        let mut m = vec![0; cap];
        let mut dst = vec![0; cap * 4];
        let status = if zero {
            k::ct_placeholder_zero(&w.data, &w.rows, &mut z, &mut v, &mut m, &mut dst)
        } else {
            k::ct_placeholder_materialize(
                &w.data, &w.rows, &mut stack, &mut z, &mut v, &mut m, &mut dst,
            )
        }
        .unwrap();
        match status {
            0 => return Ok(value(&v, 0, &dst)),
            1 => {
                return Err(m[3..3 + 4 * m[1] as usize]
                    .chunks_exact(4)
                    .map(|row| {
                        let id = match row[0] {
                            1 => "type-placeholder-type",
                            2 => "type-placeholder-fields",
                            3 => "type-placeholder-field",
                            4 => "type-placeholder-duplicate",
                            5 => "type-placeholder-value",
                            _ => unreachable!(),
                        };
                        TypeError {
                            id,
                            message: text(&dst, row[2], row[3]).into(),
                            span: w.spans[row[1] as usize / 11],
                        }
                    })
                    .collect())
            }
            15 => cap = cap.checked_mul(2).unwrap(),
            _ => panic!("invalid K placeholder transport"),
        }
    }
}
/// Request the default value of a checked type.
pub fn zero(ty: &Ty, shapes: &Shapes) -> Option<Value> {
    run(
        wire::Wire::pack(ty, &[], shapes, "", Span::point(1, 1)),
        true,
    )
    .ok()
}
/// Request a placeholder with ordered constant overrides.
pub fn materialize(
    ty: &Ty,
    args: &[Expr],
    shapes: &Shapes,
    path: &str,
    span: Span,
) -> Result<Value, Vec<TypeError>> {
    run(wire::Wire::pack(ty, args, shapes, path, span), false)
}
