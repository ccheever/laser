//! @ref LLP 0049.002#revision — quote checked IR and numeric direct
//! words together. The result is a question, never an approval.
mod caller;
mod edits;
use super::{Region, Result, Source, Width};
use laser_ir::{IrFunction, IrStmt, PureExpr, ScalarTy, Ty};
use laser_syntax::{BinOp, ParamMode};
use std::fmt::Write;

const MODEL: &str = include_str!("../../../../lean/LaserCheck/LaserCheck/ValueModel.lean");
const U64: Ty = Ty::Scalar(ScalarTy::U64);
const U32: Ty = Ty::Scalar(ScalarTy::U32);

fn signature(f: &IrFunction) -> Result<()> {
    if f.ret_ty != U64
        || f.facets.fail_sum.is_some()
        || !f.validated.is_empty()
        || !f.requires.is_empty()
        || !f.ensures.is_empty()
        || f.params.iter().enumerate().any(|(i, p)| p.0 as usize != i)
    {
        return Err("value input needs a plain u64 result and no contracts".into());
    }
    Ok(())
}

fn operands(e: &PureExpr) -> Result<(&PureExpr, &PureExpr, BinOp)> {
    if let PureExpr::Binary { lhs, rhs, op, .. } = e
        && lhs.ty() == rhs.ty()
        && matches!(lhs.ty(), U32 | U64)
    {
        return Ok((lhs, rhs, *op));
    }
    Err("expected unsigned binary expression for value input".into())
}

fn expr(e: &PureExpr) -> Result<String> {
    match e {
        PureExpr::Int(n, ty @ (U32 | U64), _)
            if u64::try_from(*n).is_ok() && (*ty == U64 || u32::try_from(*n).is_ok()) =>
        {
            Ok(format!("(K.lit {n})"))
        }
        PureExpr::Local(id, U32 | U64, _) => Ok(format!("(K.var {})", id.0)),
        PureExpr::SliceLen { slice, .. } => Ok(format!("(K.len {})", slice.0)),
        PureExpr::Cast {
            expr: inner,
            to: ScalarTy::U64,
            sign_ext_bits: 0,
            ..
        } if inner.ty() == U32 => Ok(format!("(K.widen {})", expr(inner)?)),
        PureExpr::Binary { ty: U64, .. } => {
            let (a, b, op) = operands(e)?;
            let fun = match op {
                BinOp::WrapAdd => "plus",
                BinOp::WrapSub => "minus",
                BinOp::BitXor => "xor64",
                BinOp::BitOr => "or64",
                BinOp::BitAnd => "and64",
                _ => return Err("unsupported value input operator".into()),
            };
            Ok(format!("(K.{fun} {} {})", expr(a)?, expr(b)?))
        }
        _ => Err("unsupported value input expression".into()),
    }
}

fn condition(e: &PureExpr) -> Result<String> {
    let (a, b, op) = operands(e)?;
    let fun = match op {
        BinOp::Eq => "eq",
        BinOp::Ne => "ne",
        BinOp::Lt => "lt",
        BinOp::Gt => return Ok(format!("(K.lt {} {})", expr(b)?, expr(a)?)),
        _ => return Err("value input supports unsigned <, >, == and !=".into()),
    };
    Ok(format!("(K.{fun} {} {})", expr(a)?, expr(b)?))
}

fn call(f: &IrFunction, args: &[(ParamMode, PureExpr)]) -> Result<String> {
    signature(f)?;
    let [
        IrStmt::Return {
            value: Some(body), ..
        },
    ] = f.body.as_slice()
    else {
        return Err("expected a single expression helper in value input".into());
    };
    if f.params.len() != args.len()
        || !f.params.iter().all(|p| {
            let l = &f.locals[p.0 as usize];
            l.ty == U64 && l.mode == ParamMode::In
        })
        || args
            .iter()
            .any(|(m, e)| *m != ParamMode::In || e.ty() != U64)
    {
        return Err("value input helpers take only u64s by value".into());
    }
    let actuals = args
        .iter()
        .map(|(_, e)| expr(e))
        .collect::<Result<Vec<_>>>()?;
    Ok(format!("(K.call {} [{}])", expr(body)?, actuals.join(", ")))
}

impl Region<'_> {
    fn commands(&self, body: &[IrStmt]) -> Result<String> {
        let mut lines = vec![];
        for stmt in body {
            use IrStmt::*;
            lines.push(match stmt {
                Let { dst, value, .. } | Assign { dst, value, .. } => {
                    // @ref LLP 0049.007#candidate-changes — a checked sum
                    // can trap. Keep it outside the total expression grammar,
                    // even when a previous compiler pass removed a check.
                    if let PureExpr::Binary {
                        ty: U32,
                        op: BinOp::Add,
                        ..
                    } = value
                    {
                        let (a, b, _) = operands(value)?;
                        if a.ty() != U32 {
                            return Err("expected u32 operands for checked sum".into());
                        }
                        format!("K.add32 {} {} {}", dst.0, expr(a)?, expr(b)?)
                    } else {
                        format!("K.set {} {}", dst.0, expr(value)?)
                    }
                }
                Return { value: Some(e), .. } => format!("K.ret {}", expr(e)?),
                If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => format!(
                    "K.branch {} {} {}",
                    condition(cond)?,
                    self.commands(then_body)?,
                    self.commands(else_body)?
                ),
                ForCounted {
                    iv,
                    start,
                    end,
                    body,
                    invariants,
                    span: _,
                } if invariants.is_empty() && start.ty() == U32 && end.ty() == U32 => format!(
                    "K.counted {} {} {} {}",
                    iv.0,
                    expr(start)?,
                    expr(end)?,
                    self.commands(body)?
                ),
                SliceLoad {
                    dst,
                    slice,
                    index,
                    span: _,
                    site_id: _,
                    unchecked: _,
                } if index.ty() == U32 => format!("K.read {} {} {}", dst.0, slice.0, expr(index)?),
                SliceStore {
                    slice,
                    index,
                    value,
                    span: _,
                    site_id: _,
                    unchecked: _,
                } if index.ty() == U32 => {
                    format!("K.store {} {} {}", slice.0, expr(index)?, expr(value)?)
                }
                Call {
                    dst: Some(dst),
                    callee,
                    args,
                    is_try: false,
                    on_err_drops,
                    span: _,
                    site_id: _,
                    requires_unchecked: _,
                } if on_err_drops.is_empty() => {
                    let f = self
                        .module
                        .functions
                        .iter()
                        .find(|f| f.id == *callee)
                        .ok_or("missing value input helper")?;
                    format!("K.set {} {}", dst.0, call(f, args)?)
                }
                _ => return Err("unsupported statement in portable value input".into()),
            });
        }
        Ok(format!("(K.seq [{}])", lines.join(",\n    ")))
    }

    /// Standalone Lean input. No source names, text or author tactics are
    /// interpolated. An unsupported machine word makes both claims false.
    pub fn value_input(&self) -> Result<String> {
        if self.function.ret_ty == U32 {
            return self.edit_input();
        }
        signature(self.function)?;
        let &[(out, Width::X)] = self.outputs.as_slice() else {
            return Err("value input requires one X result".into());
        };
        if out >= 16
            || self.reuse.is_some()
            || !self.rows.is_empty()
            || !self.columns.is_empty()
            || self.params.iter().any(|p| p.bytes != 8)
            || !self.report.diagnostics.is_empty()
        {
            return Err("value input needs clean scalar u64 or Slice[u64] arguments".into());
        }
        let modes = self
            .params
            .iter()
            .map(|p| {
                if !p.slice {
                    ".scalar"
                } else if p.edit {
                    ".edit"
                } else {
                    ".read"
                }
            })
            .collect::<Vec<_>>();
        let mut entry = vec![];
        let mut registers = std::collections::BTreeSet::new();
        for &(r, s) in &self.bindings {
            if r >= 16 || !registers.insert(r) {
                return Err("expected distinct x0 through x15 input registers".into());
            }
            if let Source::MinLength(mask) = s {
                let mut views = super::members(mask);
                let i = views.next().ok_or("missing first minlen view")?;
                let j = views.next().ok_or("missing second minlen view")?;
                entry.push(format!(
                    "({r}, .minlen {i} {j} {:?})",
                    views.collect::<Vec<_>>()
                ));
                continue;
            }
            let (name, i) = match s {
                Source::Address(i, None) => ("base", i),
                Source::Length(i, 1) => ("count", i),
                Source::Value(i) => ("value", i),
                _ => return Err("unsupported value input binding".into()),
            };
            entry.push(format!("({r}, .{name} {i})"));
        }
        let words = self.call_image().map_or_else(
            || self.code.iter().map(|i| i.word).collect::<Vec<_>>(),
            |w| w.to_vec(),
        );
        let mut unit = String::from(MODEL);
        writeln!(unit, "\nnamespace Direct\nopen Laser.Values").unwrap();
        writeln!(
            unit,
            "def portable : K.Cmd := {}",
            self.commands(&self.function.body)?
        )
        .unwrap();
        writeln!(
            unit,
            "def trial : Problem := {{\n  modes := [{}]",
            modes.join(", ")
        )
        .unwrap();
        writeln!(unit, "  entry := [{}]\n  output := {out}", entry.join(", ")).unwrap();
        writeln!(unit, "  words := {words:?}\n  source := portable }}").unwrap();
        unit.push_str("abbrev AllInputs := Claim trial .all\nabbrev EqualLengths := Claim trial .equal\nend Direct");
        Ok(unit)
    }
}
