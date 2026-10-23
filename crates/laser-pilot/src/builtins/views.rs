use super::arg;
use crate::{
    fault::{RuntimeResult, Trap},
    value::Value,
};
use laser_sema::types::IntKind;

pub(super) fn invoke(name: &str, args: &[Value]) -> RuntimeResult<Value> {
    let value = arg(args, 0)?;
    let len = match value {
        Value::List(xs) => xs.len(),
        Value::Tuple(xs) => xs.len(),
        Value::Bytes(xs) => xs.len(),
        _ => return Err(Trap::type_error("view of a list or bytes")),
    };
    Ok(match name {
        "view.len" => Value::size(len),
        "view.is_empty" => Value::Bool(len == 0),
        "view.get" => {
            let index = arg(args, 1)?.as_index()?;
            let value = match value {
                Value::List(xs) => xs.get(index).cloned(),
                Value::Tuple(xs) => xs.get(index).cloned(),
                Value::Bytes(xs) => xs.get(index).map(|v| Value::Int {
                    kind: IntKind::U8,
                    value: *v as i128,
                }),
                _ => unreachable!(),
            };
            value.map(Value::some).unwrap_or_else(Value::none)
        }
        "view.to_list" => match value {
            Value::List(xs) => Value::List(xs.clone()),
            Value::Tuple(xs) => Value::List(xs.clone().into()),
            Value::Bytes(xs) => Value::List(
                xs.iter()
                    .map(|v| Value::Int {
                        kind: IntKind::U8,
                        value: *v as i128,
                    })
                    .collect(),
            ),
            _ => unreachable!(),
        },
        "view.to_bytes" => match value {
            Value::Bytes(xs) => Value::Bytes(xs.clone()),
            Value::List(xs) => Value::Bytes(
                xs.iter()
                    .map(|v| {
                        u8::try_from(v.as_int()?)
                            .map_err(|_| Trap::new("E_OVERFLOW", "byte outside u8 range"))
                    })
                    .collect::<RuntimeResult<Vec<_>>>()?
                    .into(),
            ),
            Value::Tuple(xs) => Value::Bytes(
                xs.iter()
                    .map(|v| {
                        u8::try_from(v.as_int()?)
                            .map_err(|_| Trap::new("E_OVERFLOW", "byte outside u8 range"))
                    })
                    .collect::<RuntimeResult<Vec<_>>>()?
                    .into(),
            ),
            _ => unreachable!(),
        },
        _ => return Err(Trap::unsupported(format!("view intrinsic {name}"))),
    })
}
