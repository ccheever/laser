//! @ref LLP 0041.000#trial-rules — folding precedes verification. A bad
//! expression must never enter the verifier as an ordinary immediate.
use crate::elaborate::Elaborator;
use crate::{ConstVal, ScalarTy, Ty};
use laser_syntax::{BinOp, Expr, Span, UnaryOp};

pub(crate) struct Failure {
    pub code: &'static str,
    pub span: Span,
    pub reason: String,
}

fn invalid(span: Span, reason: impl Into<String>) -> Failure {
    Failure {
        code: "LSR0114",
        span,
        reason: reason.into(),
    }
}

pub(crate) fn magnitude(expr: &Expr) -> Option<i128> {
    match expr {
        Expr::Int(n, _) => Some(*n),
        Expr::Paren(inner, _) => magnitude(inner),
        _ => None,
    }
}

fn integer(n: i128, ty: ScalarTy, span: Span) -> Result<ConstVal, Failure> {
    match ty.bounds() {
        Some((low, high)) if (low..=high).contains(&n) => Ok(ConstVal::Int(n)),
        _ => Err(invalid(span, "integer outside the declared range")),
    }
}

fn truncate(n: i128, ty: ScalarTy) -> i128 {
    match ty.representation() {
        ScalarTy::U8 => i128::from(n as u8),
        ScalarTy::U32 => i128::from(n as u32),
        ScalarTy::I32 => i128::from(n as i32),
        ScalarTy::U64 => i128::from(n as u64),
        ScalarTy::I64 => i128::from(n as i64),
        _ => unreachable!("only fixed-width integers may be truncated"),
    }
}

fn binary(op: BinOp, a: i128, b: i128, ty: ScalarTy, span: Span) -> Result<ConstVal, Failure> {
    use BinOp::*;
    let wrap = |x| Ok(ConstVal::Int(truncate(x, ty)));
    let value = match op {
        Add => a.checked_add(b),
        Sub => a.checked_sub(b),
        Mul => a.checked_mul(b),
        Div | Rem if b == 0 => return Err(invalid(span, "zero divisor")),
        Div | Rem if b == -1 && ty.bounds().is_some_and(|(min, _)| a == min) => {
            return Err(invalid(span, "signed minimum divided by negative one"));
        }
        Div => a.checked_div(b),
        Rem => a.checked_rem(b),
        WrapAdd => return wrap(a.wrapping_add(b)),
        WrapSub => return wrap(a.wrapping_sub(b)),
        WrapMul => return wrap(a.wrapping_mul(b)),
        BitAnd => return wrap(a & b),
        BitOr => return wrap(a | b),
        BitXor => return wrap(a ^ b),
        Shr if ty.is_signed() => {
            return Err(Failure {
                code: "LSR0117",
                span,
                reason: "logical right shift requires an unsigned integer".into(),
            });
        }
        Shl | Shr => {
            let width = i128::from(ty.size_align().0) * 8;
            if !(0..width).contains(&b) {
                return Err(invalid(span, "shift count outside the declared width"));
            }
            return wrap(if op == Shl { a << b } else { a >> b });
        }
        _ => None,
    };
    integer(
        value.ok_or_else(|| invalid(span, "invalid integer operation or overflow"))?,
        ty,
        span,
    )
}

// @ref LLP 0041.001#trial-rules — the AST stores binary64. Recover the
// decimal token for an independent binary32 parse before admitting it.
pub(crate) fn float_literal(source: &str, v: f64, ty: Ty, span: Span) -> Result<ConstVal, Failure> {
    let text = source
        .get(span.start as usize..span.end as usize)
        .ok_or_else(|| invalid(span, "missing floating literal"))?;
    let nonzero = text
        .bytes()
        .take_while(|b| !matches!(b, b'e' | b'E'))
        .any(|b| matches!(b, b'1'..=b'9'));
    if !v.is_finite() || (nonzero && v == 0.0) {
        return Err(invalid(
            span,
            "floating literal overflows or underflows f64",
        ));
    }
    match ty {
        Ty::Scalar(ScalarTy::F64) => Ok(ConstVal::F64(v.to_bits())),
        Ty::Scalar(ScalarTy::F32) => {
            let normalized;
            let digits = if text.contains('_') {
                normalized = text.replace('_', "");
                &normalized
            } else {
                text
            };
            let direct = digits
                .parse::<f32>()
                .map_err(|_| invalid(span, "invalid f32 literal"))?;
            if v.abs() > f64::from(f32::MAX) || (direct == 0.0 && nonzero) {
                return Err(invalid(
                    span,
                    "floating literal overflows or underflows f32",
                ));
            }
            let previous = v as f32;
            if direct.to_bits() != previous.to_bits() {
                // @ref LLP 0043.010#decision-for-this-trial — spell the
                // magnitudes in the accepted grammar. Keep any outer sign.
                return Err(invalid(
                    span,
                    format!(
                        "f32 rounding differs through f64. Use {:.17e} for the previous result (0x{:08x}) or {:.17e} for direct rounding (0x{:08x}). Keep any leading sign.",
                        f64::from(previous),
                        previous.to_bits(),
                        f64::from(direct),
                        direct.to_bits()
                    ),
                ));
            }
            Ok(ConstVal::F32(direct.to_bits()))
        }
        _ => Err(invalid(span, "floating literal requires f32 or f64")),
    }
}

impl Elaborator<'_> {
    // A bare named count may have another integer type. Parentheses do
    // not change it. Compound counts follow the declared expression type.
    fn count_type(&self, expr: &Expr, fallback: Ty) -> Ty {
        match expr {
            Expr::Paren(e, _) => self.count_type(e, fallback),
            Expr::Ident(name, _) => self
                .const_by_name
                .get(name)
                .map(|(_, ty, ..)| *ty)
                .filter(|t| t.is_int())
                .unwrap_or(fallback),
            _ => fallback,
        }
    }

    pub(crate) fn eval_const_expr(&mut self, expr: &Expr, ty: Ty) -> Result<ConstVal, Failure> {
        let span = expr.span();
        let bad = || invalid(span, "expression does not match the declared constant type");
        let int_ty = || match ty {
            Ty::Scalar(s) if s.is_int() => Ok(s),
            _ => Err(bad()),
        };
        match expr {
            Expr::Paren(inner, _) => self.eval_const_expr(inner, ty),
            Expr::ByteStr(bs, _)
                if matches!(
                    ty,
                    Ty::Slice {
                        elem: ScalarTy::U8,
                        writable: false
                    }
                ) =>
            {
                Ok(ConstVal::RomBytes(bs.clone()))
            }
            Expr::Bool(b, _) if ty == Ty::Scalar(ScalarTy::Bool) => Ok(ConstVal::Bool(*b)),
            Expr::Byte(b, _) if ty == Ty::Scalar(ScalarTy::U8) => Ok(ConstVal::Byte(*b)),
            Expr::Int(n, _) => integer(*n, int_ty()?, span),
            Expr::Float(v, _) => float_literal(self.src, *v, ty, span),
            Expr::Ident(name, _) => {
                let (_, declared, value, _) = self.const_by_name.get(name).ok_or_else(bad)?;
                if *declared != ty || ty == Ty::Hole {
                    return Err(bad());
                }
                self.used_imports.insert(name.clone());
                Ok(value.clone())
            }
            Expr::Unary {
                op, expr: inner, ..
            } => {
                if let (UnaryOp::Neg, Ty::Scalar(s)) = (op, ty) {
                    if let Some((min, _)) = s.bounds() {
                        if min < 0 && magnitude(inner) == Some(-min) {
                            return Ok(ConstVal::Int(min));
                        }
                    }
                }
                match (op, self.eval_const_expr(inner, ty)?) {
                    (UnaryOp::Not, ConstVal::Bool(b)) => Ok(ConstVal::Bool(!b)),
                    (UnaryOp::Neg, ConstVal::Int(n)) => integer(-n, int_ty()?, span),
                    (UnaryOp::Neg, ConstVal::F32(bits)) => Ok(ConstVal::F32(bits ^ (1 << 31))),
                    (UnaryOp::Neg, ConstVal::F64(bits)) => Ok(ConstVal::F64(bits ^ (1 << 63))),
                    (UnaryOp::BitNot, ConstVal::Int(n)) => {
                        Ok(ConstVal::Int(truncate(!n, int_ty()?)))
                    }
                    (UnaryOp::BitNot, ConstVal::Byte(b)) => Ok(ConstVal::Byte(!b)),
                    _ => Err(bad()),
                }
            }
            Expr::Binary { op, lhs, rhs, .. } => {
                let left = self.eval_const_expr(lhs, ty)?;
                let rty = if matches!(op, BinOp::Shl | BinOp::Shr) {
                    self.count_type(rhs, ty)
                } else {
                    ty
                };
                let right = self.eval_const_expr(rhs, rty)?;
                match (left, right) {
                    (ConstVal::Int(a), ConstVal::Int(b)) => binary(*op, a, b, int_ty()?, span),
                    (ConstVal::Bool(a), ConstVal::Bool(b)) => match op {
                        BinOp::And => Ok(ConstVal::Bool(a && b)),
                        BinOp::Or => Ok(ConstVal::Bool(a || b)),
                        _ => Err(bad()),
                    },
                    _ => Err(bad()),
                }
            }
            _ => Err(bad()),
        }
    }
}

#[cfg(test)]
#[test]
fn byte_arithmetic_checks_all_operand_pairs() {
    // @ref LLP 0041.000#trial-rules — compare with the host byte
    // operations across every input, including every zero divisor.
    for a in u8::MIN..=u8::MAX {
        for b in u8::MIN..=u8::MAX {
            for (op, expected) in [
                (BinOp::Add, a.checked_add(b)),
                (BinOp::Sub, a.checked_sub(b)),
                (BinOp::Mul, a.checked_mul(b)),
                (BinOp::Div, a.checked_div(b)),
                (BinOp::Rem, a.checked_rem(b)),
                (BinOp::WrapAdd, Some(a.wrapping_add(b))),
                (BinOp::WrapSub, Some(a.wrapping_sub(b))),
                (BinOp::WrapMul, Some(a.wrapping_mul(b))),
                (BinOp::Shl, a.checked_shl(u32::from(b))),
                (BinOp::Shr, a.checked_shr(u32::from(b))),
            ] {
                let got = binary(
                    op,
                    i128::from(a),
                    i128::from(b),
                    ScalarTy::U8,
                    Span::default(),
                );
                match (got, expected) {
                    (Ok(ConstVal::Int(n)), Some(value)) if n == i128::from(value) => {}
                    (Err(_), None) => {}
                    _ => panic!("constant fold mismatch for {a} {op:?} {b}"),
                }
            }
        }
    }
}
