use super::arg;
use crate::{
    fault::{RuntimeResult, Trap},
    value::{UTF8_ERROR, Value},
};
use laser_sema::types::IntKind;

pub(super) fn invoke(name: &str, args: &[Value]) -> RuntimeResult<Value> {
    if name == "string.from_utf8" {
        return Ok(match std::str::from_utf8(arg(args, 0)?.as_bytes()?) {
            Ok(s) => Value::ok(Value::string(s)),
            Err(e) => Value::err(Value::Enum {
                def: UTF8_ERROR,
                variant: 0,
                payload: vec![Value::size(e.valid_up_to())],
            }),
        });
    }
    if name == "bytes.from_list" {
        let Value::List(xs) = arg(args, 0)? else {
            return Err(Trap::type_error("List<u8>"));
        };
        let bytes = xs
            .iter()
            .map(|v| {
                u8::try_from(v.as_int()?)
                    .map_err(|_| Trap::new("E_OVERFLOW", "byte outside u8 range"))
            })
            .collect::<RuntimeResult<Vec<_>>>()?;
        return Ok(Value::Bytes(bytes.into()));
    }
    if name.starts_with("string.") {
        let s = arg(args, 0)?.as_str()?;
        return Ok(match name {
            "string.scalar_len" => Value::size(s.chars().count()),
            "string.byte_len" => Value::size(s.len()),
            "string.is_empty" => Value::Bool(s.is_empty()),
            "string.scalars" => Value::List(
                s.chars()
                    .map(|c| Value::Int {
                        kind: IntKind::U32,
                        value: c as i128,
                    })
                    .collect(),
            ),
            "string.bytes" => Value::Bytes(s.as_bytes().into()),
            "string.strip_prefix" => s
                .strip_prefix(arg(args, 1)?.as_str()?)
                .map(|s| Value::some(Value::string(s)))
                .unwrap_or_else(Value::none),
            "string.strip_suffix" => s
                .strip_suffix(arg(args, 1)?.as_str()?)
                .map(|s| Value::some(Value::string(s)))
                .unwrap_or_else(Value::none),
            "string.slice" => {
                let (start, end) = (arg(args, 1)?.as_index()?, arg(args, 2)?.as_index()?);
                match s.get(start..end) {
                    Some(part) => Value::ok(Value::string(part)),
                    None => Value::err(Value::Enum {
                        def: UTF8_ERROR,
                        variant: 0,
                        payload: vec![Value::size(if !s.is_char_boundary(start) || start > end {
                            start
                        } else {
                            end
                        })],
                    }),
                }
            }
            "string.concat" => Value::string(format!("{s}{}", arg(args, 1)?.as_str()?)),
            "string.contains" => Value::Bool(s.contains(arg(args, 1)?.as_str()?)),
            "string.starts_with" => Value::Bool(s.starts_with(arg(args, 1)?.as_str()?)),
            "string.ends_with" => Value::Bool(s.ends_with(arg(args, 1)?.as_str()?)),
            "string.split" => Value::List(
                s.split(arg(args, 1)?.as_str()?)
                    .map(Value::string)
                    .collect(),
            ),
            "string.pad_start" | "string.pad_end" => {
                let width = arg(args, 1)?.as_index()?;
                let fill = arg(args, 2)?.as_str()?;
                let count = width.saturating_sub(s.chars().count());
                let pad: String = fill.chars().cycle().take(count).collect();
                Value::string(if name == "string.pad_start" {
                    format!("{pad}{s}")
                } else {
                    format!("{s}{pad}")
                })
            }
            "string.to_upper" => {
                Value::string(s.chars().flat_map(char::to_uppercase).collect::<String>())
            }
            "string.to_lower" => {
                Value::string(s.chars().flat_map(char::to_lowercase).collect::<String>())
            }
            "string.replace" => {
                Value::string(s.replace(arg(args, 1)?.as_str()?, arg(args, 2)?.as_str()?))
            }
            "string.trim" => Value::string(s.trim()),
            "string.repeat" => {
                let n = arg(args, 1)?.as_index()?;
                s.len()
                    .checked_mul(n)
                    .filter(|n| *n <= isize::MAX as usize)
                    .ok_or_else(|| Trap::new("E_OVERFLOW", "string length overflow"))?;
                Value::string(s.repeat(n))
            }
            "string.parse_i53" => s
                .parse::<i128>()
                .ok()
                .and_then(|n| crate::numbers::checked(IntKind::I53, n).ok())
                .map(Value::some)
                .unwrap_or_else(Value::none),
            _ => return Err(Trap::unsupported(name)),
        });
    }
    let bytes = arg(args, 0)?.as_bytes()?;
    Ok(match name {
        "bytes.len" => Value::size(bytes.len()),
        "bytes.get" => bytes
            .get(arg(args, 1)?.as_index()?)
            .map(|b| Value::some(byte(*b)))
            .unwrap_or_else(Value::none),
        "bytes.slice" => {
            let (start, end) = (arg(args, 1)?.as_index()?, arg(args, 2)?.as_index()?);
            Value::Bytes(
                bytes
                    .get(start..end)
                    .ok_or_else(|| Trap::new("E_INDEX_OUT_OF_RANGE", "byte slice outside bounds"))?
                    .into(),
            )
        }
        "bytes.concat" => {
            let mut out = bytes.to_vec();
            out.extend_from_slice(arg(args, 1)?.as_bytes()?);
            Value::Bytes(out.into())
        }
        "bytes.to_list" => Value::List(bytes.iter().map(|b| byte(*b)).collect()),
        _ => return Err(Trap::unsupported(name)),
    })
}
fn byte(value: u8) -> Value {
    Value::Int {
        kind: IntKind::U8,
        value: value as i128,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_lengths_and_utf8_errors() {
        let args = [Value::string("a😀")];
        assert_eq!(invoke("string.scalar_len", &args).unwrap(), Value::size(2));
        assert_eq!(invoke("string.byte_len", &args).unwrap(), Value::size(5));
        let bad = invoke("string.from_utf8", &[Value::Bytes(vec![b'a', 0xff].into())]).unwrap();
        assert!(bad.is_err());
    }
    #[test]
    fn string_slice_reuses_utf8_error_offsets() {
        for (start, end, offset) in [(2, 3, 2), (1, 2, 2), (9, 9, 9), (0, 9, 9), (3, 1, 3)] {
            let result = invoke(
                "string.slice",
                &[Value::string("aé"), Value::size(start), Value::size(end)],
            )
            .unwrap();
            assert_eq!(
                result,
                Value::err(Value::Enum {
                    def: UTF8_ERROR,
                    variant: 0,
                    payload: vec![Value::size(offset)],
                })
            );
        }
    }
}
