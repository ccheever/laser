use crate::{
    fault::{RuntimeResult, Trap},
    value::Value,
};
use laser_sema::types::IntKind;
use laser_syntax::ast::BinOp;

pub fn checked(kind: IntKind, value: i128) -> RuntimeResult<Value> {
    let (lo, hi) = kind.range();
    if (lo..=hi).contains(&value) {
        Ok(Value::Int { kind, value })
    } else {
        Err(overflow(kind))
    }
}

fn overflow(kind: IntKind) -> Trap {
    Trap::new(
        "E_OVERFLOW",
        format!("result outside {} range", kind.name()),
    )
}

// @ref LLP 0001.002#6-numeric-semantics — checks are identical in every build mode
pub fn integer(op: BinOp, kind: IntKind, a: i128, b: i128) -> RuntimeResult<Value> {
    let raw = match op {
        BinOp::Add => a.checked_add(b),
        BinOp::Sub => a.checked_sub(b),
        BinOp::Mul => a.checked_mul(b),
        BinOp::Div | BinOp::Rem if b == 0 => {
            return Err(Trap::new(
                "E_DIVIDE_BY_ZERO",
                "division or remainder by zero",
            ));
        }
        BinOp::Div => a.checked_div(b),
        BinOp::Rem => a.checked_rem(b),
        BinOp::BitAnd => Some(a & b),
        BinOp::BitOr => Some(a | b),
        BinOp::BitXor => Some(a ^ b),
        BinOp::Shl | BinOp::Shr => {
            let bits = match kind {
                IntKind::I8 | IntKind::U8 => 8,
                IntKind::I16 | IntKind::U16 => 16,
                IntKind::I32 | IntKind::U32 => 32,
                IntKind::I64 | IntKind::U64 => 64,
                IntKind::I53 => 54,
                IntKind::Size => 53,
            };
            if b < 0 || b >= bits {
                return Err(overflow(kind));
            }
            if op == BinOp::Shl {
                a.checked_mul(1i128 << b)
            } else {
                Some(a >> b)
            }
        }
        _ => return Err(Trap::type_error("integer arithmetic operator")),
    };
    checked(kind, raw.ok_or_else(|| overflow(kind))?)
}

pub fn intrinsic(name: &str, args: &[Value]) -> RuntimeResult<Value> {
    let Some(Value::Int { kind, value: a }) = args.first() else {
        return Err(Trap::type_error("integer receiver"));
    };
    let (kind, a) = (*kind, *a);
    // @ref LLP 0007#build-9-author-frictions--2026-10-24 — P71: strict decimal without scratch allocation
    if name == "parse" {
        let text = args
            .get(1)
            .ok_or_else(|| Trap::type_error("parse string"))?
            .as_str()?;
        let digits = text
            .strip_prefix('-')
            .filter(|_| kind.is_signed())
            .unwrap_or(text);
        let canonical = text != "-0"
            && !digits.is_empty()
            && (digits.len() == 1 || !digits.starts_with('0'))
            && digits.bytes().all(|b| b.is_ascii_digit());
        return Ok(if canonical {
            text.parse::<i128>()
                .ok()
                .and_then(|n| checked(kind, n).ok())
                .map(Value::some)
                .unwrap_or_else(Value::none)
        } else {
            Value::none()
        });
    }
    if name == "try_from" {
        let value = match args.get(1).unwrap_or(&args[0]) {
            // @ref LLP 0007#exact-float-to-integer-conversion--2026-10-23 — P62
            Value::Float(n) if n.is_finite() && n.fract() == 0.0 => {
                // All supported integer ranges fit strictly inside i128, so this
                // conversion cannot saturate into an otherwise valid destination.
                *n as i128
            }
            Value::Float(_) => return Ok(Value::none()),
            value => value.as_int()?,
        };
        return Ok(checked(kind, value)
            .map(Value::some)
            .unwrap_or_else(|_| Value::none()));
    }
    // @ref LLP 0001.002#6-numeric-semantics — bit counts use the value's 64-bit two's-complement form, including i53
    if matches!(name, "popcount" | "ctz" | "clz") {
        let bits = a as u64;
        let value = match name {
            "popcount" => bits.count_ones(),
            "ctz" => bits.trailing_zeros(),
            _ => bits.leading_zeros(),
        };
        return Ok(Value::Int {
            kind: IntKind::U32,
            value: value as i128,
        });
    }
    let b = args.get(1).map(Value::as_int).transpose()?.unwrap_or(0);
    let (lo, hi) = kind.range();
    let op = name.rsplit('_').next().unwrap_or(name);
    let arithmetic = match op {
        "add" => a.checked_add(b),
        "sub" => a.checked_sub(b),
        "mul" => a.checked_mul(b),
        "div" => a.checked_div(b),
        _ => None,
    };
    if name.starts_with("checked_") {
        return Ok(arithmetic
            .and_then(|v| checked(kind, v).ok())
            .map(Value::some)
            .unwrap_or_else(Value::none));
    }
    if name.starts_with("saturating_") {
        return checked(
            kind,
            arithmetic
                .unwrap_or(if a.is_negative() ^ b.is_negative() {
                    i128::MIN
                } else {
                    i128::MAX
                })
                .clamp(lo, hi),
        );
    }
    if name.starts_with("wrapping_") {
        // i53's symmetric range has 2^54-1 members; wrap modulo that range.
        let width = hi - lo + 1;
        let value = match op {
            "add" => ((a - lo).rem_euclid(width) + b.rem_euclid(width)).rem_euclid(width) + lo,
            "sub" => ((a - lo).rem_euclid(width) - b.rem_euclid(width)).rem_euclid(width) + lo,
            "mul" => {
                let x = a.rem_euclid(width) as u128;
                let y = b.rem_euclid(width) as u128;
                (((x * y) % width as u128) as i128 - lo).rem_euclid(width) + lo
            }
            _ => return Err(Trap::unsupported(name)),
        };
        return checked(kind, value);
    }
    match name {
        "abs" => checked(kind, a.abs()),
        "min" => checked(kind, a.min(b)),
        "max" => checked(kind, a.max(b)),
        "to_string" => Ok(Value::string(a.to_string())),
        "div_floor" | "rem_euclid" if b == 0 => {
            Err(Trap::new("E_DIVIDE_BY_ZERO", "division by zero"))
        }
        "div_floor" => checked(kind, a / b - i128::from(a % b != 0 && (a < 0) != (b < 0))),
        "rem_euclid" => checked(kind, a.rem_euclid(b)),
        _ => Err(Trap::unsupported(format!("integer intrinsic {name}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_integer_bound_is_checked() {
        for kind in [
            IntKind::I8,
            IntKind::I16,
            IntKind::I32,
            IntKind::I64,
            IntKind::U8,
            IntKind::U16,
            IntKind::U32,
            IntKind::U64,
            IntKind::I53,
            IntKind::Size,
        ] {
            let (lo, hi) = kind.range();
            assert!(checked(kind, lo).is_ok());
            assert!(checked(kind, hi).is_ok());
            assert_eq!(
                integer(BinOp::Add, kind, hi, 1).unwrap_err().code,
                "E_OVERFLOW"
            );
            assert_eq!(
                integer(BinOp::Sub, kind, lo, 1).unwrap_err().code,
                "E_OVERFLOW"
            );
            assert_eq!(
                integer(BinOp::Div, kind, 1, 0).unwrap_err().code,
                "E_DIVIDE_BY_ZERO"
            );
            assert_eq!(
                integer(BinOp::Rem, kind, 1, 0).unwrap_err().code,
                "E_DIVIDE_BY_ZERO"
            );
            assert_eq!(
                integer(BinOp::Shl, kind, 1, -1).unwrap_err().code,
                "E_OVERFLOW"
            );
        }
        assert_eq!(IntKind::I53.range(), (-9007199254740991, 9007199254740991));
        assert_eq!(
            intrinsic(
                "wrapping_add",
                &[
                    Value::Int {
                        kind: IntKind::U8,
                        value: 255
                    },
                    Value::int(1)
                ]
            )
            .unwrap()
            .as_int()
            .unwrap(),
            0
        );
    }
}
