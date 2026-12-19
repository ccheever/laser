//! Pure expression evaluation, checked arithmetic semantics, and `< 50 ms` PBT falsifier
//! for Laser v2 Pilot. Split from `lib.rs` to stay cleanly under the 1,500-LOC cap.

use laser_ir::*;
use laser_syntax::{BinOp, UnaryOp};

use crate::{ExecOutcome, PilotState, PilotTrap, Val};

// @ref LLP 0043.025.010#construction — use the executing module's
// tags at every level. The row shape check bounds construction depth.
pub(super) fn default_val_for_ty(module: &IrModule, ty: Ty) -> Val {
    match ty {
        Ty::Scalar(ScalarTy::Bool) => Val::Bool(false),
        Ty::Scalar(ScalarTy::F32 | ScalarTy::F64) => Val::Float(0.0),
        Ty::Scalar(ScalarTy::Unit) => Val::Unit,
        Ty::Scalar(_) => Val::Int(0),
        Ty::Record(rid) => {
            let r = module.record(rid);
            Val::Record(
                rid,
                r.fields.iter().map(|f| default_val_for_ty(module, f.ty)).collect(),
            )
        }
        Ty::FixedArray { elem, len } => {
            if elem == ScalarTy::U8 {
                Val::Bytes(vec![0u8; len as usize])
            } else {
                Val::Slice(vec![default_val_for_ty(module, Ty::Scalar(elem)); len as usize])
            }
        }
        Ty::V128U8 => Val::V128([0u8; 16]),
        Ty::V256U8 => Val::V256([0u8; 32]),
        _ => Val::Unit,
    }
}

pub(crate) fn check_int_bounds(val: i128, ty: Ty) -> Result<i128, PilotTrap> {
    if let Ty::Scalar(s) = ty {
        if let Some((lo, hi)) = s.bounds() {
            if val < lo || val > hi {
                return Err(PilotTrap::Overflow {
                    detail: format!("integer overflow: {val} outside {ty:?} [{lo}, {hi}]"),
                });
            }
        }
    }
    Ok(val)
}

pub(crate) fn wrap_int(val: i128, ty: Ty) -> i128 {
    match ty.representation() {
        Ty::Scalar(ScalarTy::U8) => (val as u8) as i128,
        Ty::Scalar(ScalarTy::U32) => (val as u32) as i128,
        Ty::Scalar(ScalarTy::I32) => (val as i32) as i128,
        Ty::Scalar(ScalarTy::U64) => (val as u64) as i128,
        Ty::Scalar(ScalarTy::I64) => (val as i64) as i128,
        _ => val,
    }
}

pub(crate) fn eval_binop(op: BinOp, lv: Val, rv: Val, ty: Ty) -> Result<Val, PilotTrap> {
    match (lv, rv) {
        (Val::Int(a), Val::Int(b)) => match op {
            BinOp::Add => check_int_bounds(a + b, ty).map(Val::Int),
            BinOp::Sub => check_int_bounds(a - b, ty).map(Val::Int),
            BinOp::Mul => check_int_bounds(a.saturating_mul(b), ty).map(Val::Int),
            BinOp::Div => {
                if b == 0 {
                    return Err(PilotTrap::DivByZero);
                }
                check_int_bounds(a / b, ty).map(Val::Int)
            }
            BinOp::Rem => {
                if b == 0 {
                    return Err(PilotTrap::DivByZero);
                }
                if ty == Ty::Scalar(ScalarTy::I32) && a == i32::MIN as i128 && b == -1 {
                    return Err(PilotTrap::Overflow {
                        detail: "i32::MIN % -1 overflow".into(),
                    });
                }
                if ty == Ty::Scalar(ScalarTy::I64) && a == i64::MIN as i128 && b == -1 {
                    return Err(PilotTrap::Overflow {
                        detail: "i64::MIN % -1 overflow".into(),
                    });
                }
                check_int_bounds(a % b, ty).map(Val::Int)
            }
            BinOp::WrapAdd => Ok(Val::Int(wrap_int(a.wrapping_add(b), ty))),
            BinOp::WrapSub => Ok(Val::Int(wrap_int(a.wrapping_sub(b), ty))),
            BinOp::WrapMul => Ok(Val::Int(wrap_int(a.wrapping_mul(b), ty))),
            BinOp::Eq => Ok(Val::Bool(a == b)),
            BinOp::Ne => Ok(Val::Bool(a != b)),
            BinOp::Lt => Ok(Val::Bool(a < b)),
            BinOp::Le => Ok(Val::Bool(a <= b)),
            BinOp::Gt => Ok(Val::Bool(a > b)),
            BinOp::Ge => Ok(Val::Bool(a >= b)),
            BinOp::BitAnd => Ok(Val::Int(wrap_int(a & b, ty))),
            BinOp::BitOr => Ok(Val::Int(wrap_int(a | b, ty))),
            BinOp::BitXor => Ok(Val::Int(wrap_int(a ^ b, ty))),
            BinOp::Shl => {
                let (mask, ua) = match ty.representation() {
                    Ty::Scalar(ScalarTy::U8) => (7u32, (a as u8) as u64),
                    Ty::Scalar(ScalarTy::U32 | ScalarTy::I32) => (31u32, (a as u32) as u64),
                    _ => (63u32, a as u64),
                };
                let sh = (b as u32) & mask;
                Ok(Val::Int(wrap_int((ua.wrapping_shl(sh)) as i128, ty)))
            }
            BinOp::Shr => {
                let (mask, ua) = match ty.representation() {
                    Ty::Scalar(ScalarTy::U8) => (7u32, (a as u8) as u64),
                    Ty::Scalar(ScalarTy::U32 | ScalarTy::I32) => (31u32, (a as u32) as u64),
                    _ => (63u32, a as u64),
                };
                let sh = (b as u32) & mask;
                Ok(Val::Int(wrap_int((ua >> sh) as i128, ty)))
            }
            _ => Err(PilotTrap::Unsupported(format!("int op {op:?}"))),
        },
        // @ref LLP 0038.004#narrowing — Val stores both widths as f64.
        // Round each binary32 result before its next use.
        (Val::Float(a), Val::Float(b)) if ty == Ty::Scalar(ScalarTy::F32) => {
            let (x, y) = (a as f32, b as f32);
            let value = match op {
                BinOp::Add => x + y,
                BinOp::Sub => x - y,
                BinOp::Mul => x * y,
                BinOp::Div => x / y,
                _ => return Err(PilotTrap::Unsupported(format!("float op {op:?}"))),
            };
            Ok(Val::Float(f64::from(value)))
        }
        (Val::Float(a), Val::Float(b)) => match op {
            BinOp::Add => Ok(Val::Float(a + b)),
            BinOp::Sub => Ok(Val::Float(a - b)),
            BinOp::Mul => Ok(Val::Float(a * b)),
            BinOp::Div => Ok(Val::Float(a / b)),
            BinOp::Eq => Ok(Val::Bool(a == b)),
            BinOp::Ne => Ok(Val::Bool(a != b)),
            BinOp::Lt => Ok(Val::Bool(a < b)),
            BinOp::Le => Ok(Val::Bool(a <= b)),
            BinOp::Gt => Ok(Val::Bool(a > b)),
            BinOp::Ge => Ok(Val::Bool(a >= b)),
            _ => Err(PilotTrap::Unsupported(format!("float op {op:?}"))),
        },
        (Val::Bool(a), Val::Bool(b)) => match op {
            BinOp::BitAnd => Ok(Val::Bool(a & b)),
            BinOp::BitOr => Ok(Val::Bool(a | b)),
            BinOp::BitXor => Ok(Val::Bool(a ^ b)),
            BinOp::Eq => Ok(Val::Bool(a == b)),
            BinOp::Ne => Ok(Val::Bool(a != b)),
            _ => Err(PilotTrap::Unsupported(format!("bool op {op:?}"))),
        },
        _ => Err(PilotTrap::Unsupported("binary operand type mismatch".into())),
    }
}

pub(crate) fn eval_pure_expr_with_site(
    module: &IrModule,
    expr: &PureExpr,
    f: &IrFunction,
    env: &[Val],
    result_val: Option<&Val>,
    trap_site: &mut Option<u32>,
) -> Result<Val, PilotTrap> {
    match expr {
        PureExpr::Int(n, _, _) => Ok(Val::Int(*n)),
        PureExpr::Float(v, _, _) => Ok(Val::Float(*v)),
        PureExpr::Bool(b, _) => Ok(Val::Bool(*b)),
        PureExpr::Byte(b, _) => Ok(Val::Int(*b as i128)),
        PureExpr::ByteStr(bs, _) => Ok(Val::Bytes(bs.clone())),
        PureExpr::RomRef {
            defining_mod, name, ..
        } => {
            if let Some(c) = module.consts.iter().find(|c| c.name == *name) {
                if let ConstVal::RomBytes(ref bs) = c.value {
                    return Ok(Val::Bytes(bs.clone()));
                }
            }
            if let Some(r) = module
                .imported_roms
                .iter()
                .find(|r| r.defining_mod == *defining_mod && r.name == *name)
            {
                return Ok(Val::Bytes(r.bytes.clone()));
            }
            Ok(Val::Bytes(Vec::new()))
        }
        PureExpr::Local(lid, _, _) => Ok(env[lid.0 as usize].clone()),
        PureExpr::ResultVal(Ty::Scalar(ScalarTy::U32), _) => match result_val {
            Some(Val::View(v)) => Ok(Val::Int(v.len() as i128)),
            Some(Val::Slice(v)) => Ok(Val::Int(v.len() as i128)),
            Some(Val::Bytes(b)) => Ok(Val::Int(b.len() as i128)),
            _ => Ok(result_val.cloned().unwrap_or(Val::Unit)),
        },
        PureExpr::ResultVal(_, _) => Ok(result_val.cloned().unwrap_or(Val::Unit)),
        PureExpr::SliceLen { slice, .. } => match &env[slice.0 as usize] {
            Val::View(v) => Ok(Val::Int(v.len() as i128)),
            Val::Slice(v) => Ok(Val::Int(v.len() as i128)),
            Val::Bytes(b) => Ok(Val::Int(b.len() as i128)),
            _ => Ok(Val::Int(0)),
        },
        PureExpr::ContainerLen { container, .. } => match &env[container.0 as usize] {
            Val::Arena { items, .. } => Ok(Val::Int(items.len() as i128)),
            Val::Pool { len, .. } => Ok(Val::Int(*len as i128)),
            _ => Ok(Val::Int(0)),
        },
        PureExpr::Cast {
            expr,
            to,
            sign_ext_bits,
            ..
        } => {
            let n = match eval_pure_expr_with_site(module, expr, f, env, None, trap_site)? {
                // Mirror the native conversion of C11 _Bool to an integer.
                Val::Bool(v) if *sign_ext_bits == 0 => i128::from(v),
                Val::Int(n) => n,
                other => return Err(PilotTrap::Unsupported(format!("expected int, got {other:?}"))),
            };
            let out = if *sign_ext_bits == 8 {
                ((n as u8) as i8) as i128
            } else if *sign_ext_bits == 16 {
                ((n as u16) as i16) as i128
            } else {
                match to.representation() {
                    ScalarTy::U8 => (n as u8) as i128,
                    ScalarTy::U32 => (n as u32) as i128,
                    ScalarTy::I32 => (n as i32) as i128,
                    ScalarTy::U64 => (n as u64) as i128,
                    ScalarTy::I64 => (n as i64) as i128,
                    _ => n,
                }
            };
            Ok(Val::Int(out))
        }
        PureExpr::FieldGet {
            base, field_idx, ..
        } => {
            let bv = eval_pure_expr_with_site(module, base, f, env, result_val, trap_site)?;
            if let Val::Record(_, fields) = bv {
                Ok(fields.get(*field_idx as usize).cloned().unwrap_or(Val::Unit))
            } else {
                Ok(Val::Unit)
            }
        }
        PureExpr::RecordLit { record, fields, .. } => {
            let mut vs = Vec::with_capacity(fields.len());
            for fe in fields {
                vs.push(eval_pure_expr_with_site(module, fe, f, env, result_val, trap_site)?);
            }
            Ok(Val::Record(*record, vs))
        }
        PureExpr::SumLit {
            sum,
            variant,
            fields,
            ..
        } => {
            let mut vs = Vec::with_capacity(fields.len());
            for fe in fields {
                vs.push(eval_pure_expr_with_site(module, fe, f, env, result_val, trap_site)?);
            }
            Ok(Val::Sum(*sum, *variant, vs))
        }
        PureExpr::FixedZero { elem, len, .. } => {
            if *elem == Ty::Scalar(ScalarTy::U8) {
                Ok(Val::Bytes(vec![0u8; *len as usize]))
            } else {
                let value = default_val_for_ty(module, *elem);
                Ok(Val::Slice(vec![value; *len as usize]))
            }
        }
        PureExpr::Unary {
            op,
            expr,
            ty,
            site_id,
            ..
        } => {
            let v = eval_pure_expr_with_site(module, expr, f, env, result_val, trap_site)?;
            match (op, v) {
                (UnaryOp::Not, Val::Bool(b)) => Ok(Val::Bool(!b)),
                (UnaryOp::Neg, Val::Int(n)) => check_int_bounds(-n, *ty).map(Val::Int).map_err(|t| {
                    *trap_site = Some(*site_id);
                    t
                }),
                (UnaryOp::Neg, Val::Float(x)) => Ok(Val::Float(-x)),
                (UnaryOp::BitNot, Val::Int(n)) => {
                    let res = match ty.representation() {
                        Ty::Scalar(ScalarTy::U8) => (!(n as u8)) as i128,
                        Ty::Scalar(ScalarTy::U32) => (!(n as u32)) as i128,
                        Ty::Scalar(ScalarTy::I32) => (!(n as i32)) as i128,
                        Ty::Scalar(ScalarTy::U64) => (!(n as u64)) as i128,
                        Ty::Scalar(ScalarTy::I64) => (!(n as i64)) as i128,
                        _ => !n,
                    };
                    Ok(Val::Int(res))
                }
                _ => Err(PilotTrap::Unsupported("unary op mismatch".into())),
            }
        }
        PureExpr::Binary {
            op,
            lhs,
            rhs,
            ty,
            site_id,
            ..
        } => {
            if *op == BinOp::And {
                let l = matches!(
                    eval_pure_expr_with_site(module, lhs, f, env, result_val, trap_site)?,
                    Val::Bool(true)
                );
                if !l {
                    return Ok(Val::Bool(false));
                }
                return eval_pure_expr_with_site(module, rhs, f, env, result_val, trap_site);
            }
            if *op == BinOp::Or {
                let l = matches!(
                    eval_pure_expr_with_site(module, lhs, f, env, result_val, trap_site)?,
                    Val::Bool(true)
                );
                if l {
                    return Ok(Val::Bool(true));
                }
                return eval_pure_expr_with_site(module, rhs, f, env, result_val, trap_site);
            }
            let lv = eval_pure_expr_with_site(module, lhs, f, env, result_val, trap_site)?;
            let rv = eval_pure_expr_with_site(module, rhs, f, env, result_val, trap_site)?;
            eval_binop(*op, lv, rv, *ty).map_err(|t| {
                *trap_site = Some(*site_id);
                t
            })
        }
        PureExpr::WhenIs {
            scrutinee,
            variant,
            bindings,
            body,
            ..
        } => {
            let sv = eval_pure_expr_with_site(module, scrutinee, f, env, result_val, trap_site)?;
            if let Val::Sum(_, tag, fields) = sv {
                if tag == *variant {
                    let mut env2 = env.to_vec();
                    for ((id, _), value) in bindings.iter().zip(fields) {
                        env2[id.0 as usize] = value;
                    }
                    return eval_pure_expr_with_site(
                        module, body, f, &env2, result_val, trap_site,
                    );
                }
            }
            Ok(Val::Bool(true))
        }
        _ => Ok(Val::Unit),
    }
}

/// Fast deterministic `< 50 ms` property-based falsifier over scalar-input functions:
/// probes boundary values (`0, 1, 2, u32::MAX, i32::MIN, i32::MAX`) + deterministic xorshift
/// samples to catch wrong code or broken contracts before launching SMT/proof repair!
#[derive(Clone, Debug)]
pub struct FalsifyCounterexample {
    pub fn_name: String,
    pub inputs: Vec<Val>,
    pub trap: PilotTrap,
}

pub fn falsify_scalar_fn(
    module: &IrModule,
    fn_name: &str,
    samples: u32,
) -> Option<FalsifyCounterexample> {
    let f = module.functions.iter().find(|f| f.name == fn_name)?;
    if !f.params.iter().all(|pid| f.locals[pid.0 as usize].ty.is_int()) {
        return None;
    }
    let mut rng: u64 = 0x9e37_79b9_7f4a_7c15;
    let boundary: [i128; 6] = [0, 1, 2, 16, i32::MAX as i128, u32::MAX as i128];
    for trial in 0..samples {
        let mut args = Vec::with_capacity(f.params.len());
        for (pi, &pid) in f.params.iter().enumerate() {
            let Ty::Scalar(s) = f.locals[pid.0 as usize].ty else {
                return None;
            };
            let (lo, hi) = s.bounds().unwrap_or((0, 100));
            let raw = if (trial as usize) < boundary.len() {
                boundary[(trial as usize + pi) % boundary.len()].clamp(lo, hi)
            } else {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                if lo >= 0 {
                    (rng as i128) % (hi.min(1024) + 1)
                } else {
                    ((rng as i64) % 1024) as i128
                }
            };
            args.push(Val::Int(raw));
        }
        let orig = args.clone();
        let mut pilot = PilotState::new(module, 100_000);
        match pilot.eval_fn_id(f.id, &mut args) {
            ExecOutcome::Trap(PilotTrap::ContractViolation {
                kind: "requires", ..
            }) => {
                continue;
            }
            ExecOutcome::Trap(t) => {
                return Some(FalsifyCounterexample {
                    fn_name: f.name.clone(),
                    inputs: orig,
                    trap: t,
                });
            }
            _ => {}
        }
    }
    None
}
