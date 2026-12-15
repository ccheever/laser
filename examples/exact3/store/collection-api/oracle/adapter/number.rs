use crate::{Scalar, Value};

pub(super) fn convert(raw: &str, scalar: Scalar, maximum: u64) -> Option<Value> {
    let mut bits = [0];
    let status =
        ca_boundary::ffi::ca_numeric(raw.as_bytes(), scalar as u32 + 1, maximum, &mut bits)
            .unwrap();
    if status != 0 {
        return None;
    }
    Some(match scalar {
        Scalar::Unsigned => Value::Unsigned(bits[0]),
        Scalar::Signed => Value::Signed(bits[0] as i64),
        Scalar::Number => Value::Number(f64::from_bits(bits[0])),
        _ => unreachable!(),
    })
}
