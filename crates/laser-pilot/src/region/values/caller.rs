//! @ref LLP 0049.002#caller-review-revision — translate a checked
//! no-write prefix and a tail call. Neither names nor author expressions
//! are spliced into Lean. All view offsets are relative to the sole root.
use super::{Region, Result, U32, U64, operands, signature};
use laser_ir::{IrStmt, PureExpr, ScalarTy, Ty};
use laser_syntax::{BinOp, ParamMode};
use std::fmt::Write;

const MODEL: &str = include_str!("../../../../../lean/LaserCheck/LaserCheck/CallerModel.lean");
const EDIT: Ty = Ty::Slice {
    elem: ScalarTy::U64,
    writable: true,
};

fn scalar(e: &PureExpr) -> Result<String> {
    match e {
        PureExpr::Int(n, t @ (U32 | U64), _)
            if u64::try_from(*n).is_ok() && (*t == U64 || u32::try_from(*n).is_ok()) =>
        {
            Ok(format!("(Caller.lit {n})"))
        }
        PureExpr::Local(i, U32 | U64, _) => Ok(format!("(Caller.get {})", i.0)),
        PureExpr::SliceLen { slice, .. } => Ok(format!("(Caller.len {})", slice.0)),
        PureExpr::Cast {
            expr,
            to,
            sign_ext_bits: 0,
            span: _,
        } => match (expr.ty(), to) {
            (U32, ScalarTy::U64) => scalar(expr),
            (U64, ScalarTy::U32) => Ok(format!("(Caller.low {})", scalar(expr)?)),
            _ => Err("unsupported caller cast".into()),
        },
        _ => Err("unsupported caller scalar".into()),
    }
}

fn test(e: &PureExpr) -> Result<String> {
    let (a, b, op) = operands(e)?;
    let (cmp, l, r) = match op {
        BinOp::Lt => ("lt", a, b),
        BinOp::Gt => ("lt", b, a),
        BinOp::Eq => ("eq", a, b),
        _ => return Err("caller condition needs <, > or ==".into()),
    };
    Ok(format!("(Caller.{cmp} {} {})", scalar(l)?, scalar(r)?))
}

fn prefix(stmts: &[IrStmt]) -> Result<Vec<String>> {
    use IrStmt::*;
    stmts
        .iter()
        .map(|s| {
            Ok(match s {
                Let {
                    dst,
                    value: PureExpr::Local(src, EDIT, _),
                    ..
                } => format!("Caller.alias {} {}", dst.0, src.0),
                Let { dst, value, .. } | Assign { dst, value, .. } => {
                    format!("Caller.set {} {}", dst.0, scalar(value)?)
                }
                SliceTake {
                    dst,
                    slice,
                    len,
                    writable: true,
                    unchecked: _,
                    site_id: _,
                    span: _,
                }
                | SliceTail {
                    dst,
                    slice,
                    off: len,
                    writable: true,
                    unchecked: _,
                    site_id: _,
                    span: _,
                } if len.ty() == U32 => format!(
                    "Caller.project {} {} {} {}",
                    matches!(s, SliceTail { .. }),
                    dst.0,
                    slice.0,
                    scalar(len)?
                ),
                If {
                    cond,
                    then_body,
                    else_body,
                    span: _,
                } => format!(
                    "Caller.branch {} (Caller.seq [{}]) (Caller.seq [{}])",
                    test(cond)?,
                    prefix(then_body)?.join(", "),
                    prefix(else_body)?.join(", ")
                ),
                Return { value: Some(e), .. } if e.ty() == U64 => {
                    format!("Caller.stop {}", scalar(e)?)
                }
                _ => return Err("unsupported effect or control flow before caller transfer".into()),
            })
        })
        .collect()
}

impl Region<'_> {
    /// The complete body input is a prefix of the caller question.
    pub fn caller_value_input(&self, name: &str) -> Result<String> {
        if self.function.ret_ty == U32 {
            return self.edit_caller(name);
        }
        let (f, params) = self.caller(name)?;
        signature(f)?;
        let [root, rest @ ..] = params.as_slice() else {
            return Err("caller needs an editable parent".into());
        };
        if !root.slice
            || !root.edit
            || root.bytes != 8
            || rest.iter().any(|p| p.slice || p.bytes != 8)
            || self.params.is_empty()
            || self
                .params
                .iter()
                .any(|p| !p.slice || !p.edit || p.bytes != 8)
        {
            return Err("expected one edit Slice[u64] followed by u64s and a target taking only edit Slice[u64]".into());
        }
        let [
            stmts @ ..,
            IrStmt::Call {
                dst: Some(dst),
                callee,
                args,
                is_try: false,
                on_err_drops,
                requires_unchecked: _,
                site_id: _,
                span: _,
            },
            IrStmt::Return {
                value: Some(PureExpr::Local(answer, U64, _)),
                ..
            },
        ] = f.body.as_slice()
        else {
            return Err("caller must return the region result directly".into());
        };
        if callee != &self.function.id
            || dst != answer
            || !on_err_drops.is_empty()
            || args.len() != self.params.len()
        {
            return Err("expected a tail call to the selected K region".into());
        }
        let views = args
            .iter()
            .map(|a| match a {
                (ParamMode::InOut, PureExpr::Local(i, EDIT, _)) => Ok(i.0),
                _ => Err("caller must pass editable views".into()),
            })
            .collect::<Result<Vec<_>>>()?;
        let mut commands = prefix(stmts)?;
        commands.push(format!("Caller.enter {views:?}"));
        let mut unit = self.value_input()?;
        // The standalone library imports ValueModel. Its declarations
        // already appear verbatim at the start of this query.
        unit.push_str(
            MODEL
                .strip_prefix("import LaserCheck.ValueModel\n")
                .ok_or("missing caller model import")?,
        );
        writeln!(unit, "\nnamespace Direct\nopen Laser.Values").unwrap();
        writeln!(
            unit,
            "def caller : Caller.Dispatch := Caller.dispatch {} (Caller.seq [\n    {}])",
            rest.len(),
            commands.join(",\n    ")
        )
        .unwrap();
        unit.push_str("abbrev ConnectedTo := Caller.Connected trial caller\nend Direct");
        Ok(unit)
    }
}
