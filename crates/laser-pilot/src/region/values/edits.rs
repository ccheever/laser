//! @ref LLP 0049.014.001#revision — standalone question for procedures
//! on one edit and shared views. No user text or tactics enter the unit.
mod clients;
use super::{Region, Result, Source, U32, Width};
use crate::region::Param;
use laser_ir::{IrFunction, IrStmt, PureExpr, ScalarTy, Ty};
use laser_syntax::{BinOp, ParamMode};
use std::collections::BTreeSet;
use std::fmt::Write;

const DECODER: &str = include_str!("../../../../../lean/LaserCheck/LaserCheck/RegionCredits.lean");
const MODEL: &str = include_str!("../../../../../lean/LaserCheck/LaserCheck/EditOutcome.lean");
const BOOL: Ty = Ty::Scalar(ScalarTy::Bool);

fn profile(f: &IrFunction, params: &[Param]) -> Result<usize> {
    if f.ret_ty != U32
        || f.facets.fail_sum.is_some()
        || !f.validated.is_empty()
        || !f.ensures.is_empty()
        || params.len() != f.params.len()
        || params.iter().enumerate().any(|(i, p)| {
            !p.slice
                || p.bytes != 4
                || f.locals.get(i).is_none_or(|l| {
                    l.ty != (Ty::Slice {
                        elem: ScalarTy::U32,
                        writable: p.edit,
                    })
                })
        })
        || f.params.iter().enumerate().any(|(i, p)| p.0 as usize != i)
        || f.locals.iter().skip(params.len()).any(|l| l.ty != U32)
        || params.iter().filter(|p| p.edit).count() != 1
    {
        return Err(
            "edit value input needs u32 slices, one edit, u32 locals and a plain u32 return".into(),
        );
    }
    Ok(params.iter().position(|p| p.edit).unwrap())
}

fn expr(e: &PureExpr) -> Result<String> {
    if e.ty() != U32 {
        return Err("expected u32 in edit expression".into());
    }
    match e {
        PureExpr::Int(n, _, _) if u32::try_from(*n).is_ok() => Ok(format!("(K.lit {n})")),
        PureExpr::SliceLen { slice, .. } => Ok(format!("(K.len {})", slice.0)),
        PureExpr::Local(id, _, _) => Ok(format!("(K.get {})", id.0)),
        PureExpr::Binary { lhs, rhs, op, .. } => {
            use BinOp::*;
            let fun = match op {
                Add => "add",
                Sub => "sub",
                Mul => "mul",
                Rem => "rem",
                WrapAdd => "plus",
                WrapSub => "minus",
                WrapMul => "times",
                BitAnd => "mask",
                Shr => "shr",
                _ => return Err("unsupported u32 edit expression".into()),
            };
            Ok(format!("(K.{fun} {} {})", expr(lhs)?, expr(rhs)?))
        }
        _ => Err("unsupported edit expression".into()),
    }
}

fn test(e: &PureExpr) -> Result<String> {
    condition(e, false)
}

fn condition(e: &PureExpr, client: bool) -> Result<String> {
    if client && !matches!(e, PureExpr::Binary { .. }) {
        return clients::flag(e);
    }
    let PureExpr::Binary {
        lhs,
        rhs,
        op,
        ty: BOOL,
        ..
    } = e
    else {
        return Err("expected an edit input comparison".into());
    };
    use BinOp::*;
    let (fun, l, r) = match op {
        And | Or => {
            let fun = if *op == And { "conj" } else { "disj" };
            return Ok(format!(
                "(K.{fun} {} {})",
                condition(lhs, client)?,
                condition(rhs, client)?
            ));
        }
        Le => ("le", lhs, rhs),
        Lt => ("lt", lhs, rhs),
        Ge => ("le", rhs, lhs),
        Gt => ("lt", rhs, lhs),
        Ne => ("ne", lhs, rhs),
        Eq => ("eq", lhs, rhs),
        _ => return Err("unsupported edit input comparison".into()),
    };
    let operand = if client { clients::number } else { expr };
    Ok(format!("(K.{fun} {} {})", operand(l)?, operand(r)?))
}

fn checks(ps: &[PureExpr]) -> Result<String> {
    Ok(format!(
        "[{}]",
        ps.iter().map(test).collect::<Result<Vec<_>>>()?.join(", ")
    ))
}

fn commands(
    stmts: &[IrStmt],
    edit: usize,
    client: Option<&mut clients::Context<'_>>,
) -> Result<String> {
    Ok(format!(
        "(K.seq [{}])",
        instructions(stmts, edit, client)?.join(",\n    ")
    ))
}

// Clients can prove a loop once using the same named body as the quotation.
fn loop_body(
    stmts: &[IrStmt],
    invariants: &[PureExpr],
    edit: usize,
    mut client: Option<&mut clients::Context<'_>>,
) -> Result<String> {
    let body = instructions(stmts, edit, client.as_deref_mut())?.join(",\n    ");
    let inv = checks(invariants)?;
    Ok(match client {
        Some(ctx) => ctx.name_loop(&inv, &body),
        None => format!("(K.check {inv} (K.seq [{body}]))"),
    })
}

fn instructions(
    stmts: &[IrStmt],
    edit: usize,
    mut client: Option<&mut clients::Context<'_>>,
) -> Result<Vec<String>> {
    use IrStmt::*;
    let mut result = vec![];
    for s in stmts {
        if let Some(ctx) = client.as_deref_mut()
            && clients::specific(s)
        {
            result.push(clients::statement(ctx, s)?);
            continue;
        }
        result.push(match s {
            Let { dst, value, .. } | Assign { dst, value, .. } => {
                format!("K.set {} {}", dst.0, expr(value)?)
            }
            Return { value: Some(v), .. } => format!("K.ret {}", expr(v)?),
            If {
                cond,
                then_body,
                else_body,
                ..
            } => format!(
                "K.branch {} {} {}",
                condition(cond, client.is_some())?,
                commands(then_body, edit, client.as_deref_mut())?,
                commands(else_body, edit, client.as_deref_mut())?
            ),
            SliceLoad {
                dst, slice, index, ..
            } if client
                .as_deref()
                .is_none_or(|ctx| ctx.view(*slice).is_some()) =>
            {
                format!("K.read {} {} {}", dst.0, slice.0, expr(index)?)
            }
            SliceStore {
                slice,
                index,
                value,
                ..
            } if client.as_deref().map_or(slice.0 as usize == edit, |ctx| {
                ctx.view(*slice) == Some(true)
            }) =>
            {
                format!("K.store {} {} {}", slice.0, expr(index)?, expr(value)?)
            }
            ForCounted {
                iv,
                start,
                end,
                invariants,
                body,
                span: _,
            } => format!(
                "K.counted {} {} {} {}",
                iv.0,
                expr(start)?,
                expr(end)?,
                loop_body(body, invariants, edit, client.as_deref_mut())?
            ),
            While {
                cond,
                body,
                guard_len: 0,
                invariants,
                decreases: None,
                span: _,
            } => format!(
                "K.loop {} {} _fuel",
                condition(cond, client.is_some())?,
                loop_body(body, invariants, edit, client.as_deref_mut())?
            ),
            _ => return Err("unsupported statement in edit value input".into()),
        });
    }
    Ok(result)
}

impl Region<'_> {
    pub(super) fn edit_input(&self) -> Result<String> {
        self.edit_body(false)
    }

    fn edit_body(&self, shared: bool) -> Result<String> {
        let f = self.function;
        let edit = profile(f, &self.params)?;
        let &[(out, Width::W)] = self.outputs.as_slice() else {
            return Err("expected one W result for edit value input".into());
        };
        if out >= 16
            || self.reuse.is_some()
            || !self.rows.is_empty()
            || !self.columns.is_empty()
            || self.calls.is_some()
            || !self.report.diagnostics.is_empty()
        {
            return Err("edit value input needs a clean, single region with ordinary views".into());
        }
        let mut entry = vec![];
        let mut used = BTreeSet::new();
        for &(r, src) in &self.bindings {
            if r >= 16 || !used.insert(r) {
                return Err("expected distinct input registers x0..x15".into());
            }
            entry.push(match src {
                Source::Address(i, None) if i < self.params.len() => format!("({r}, .base {i})"),
                Source::Length(i, d) if i < self.params.len() && d > 0 => {
                    format!("({r}, .count {i} {d})")
                }
                _ => return Err("edit input supports slice bases and divided lengths".into()),
            });
        }
        let words = self.code.iter().map(|i| i.word).collect::<Vec<_>>();
        // @ref LLP 0049.017.009.000#binding-boundary-after-review
        let mut unit = if shared {
            String::from("import LaserCheck.EditClient\n")
        } else {
            let mut model = String::from(DECODER);
            model.push_str(
                MODEL
                    .strip_prefix("import LaserCheck.RegionCredits\n")
                    .ok_or("missing edit decoder import")?,
            );
            model
        };
        writeln!(unit, "\nnamespace Direct\nopen Laser.Edit").unwrap();
        writeln!(
            unit,
            "def portable (_fuel : Nat) : K.Cmd := {}",
            commands(&f.body, edit, None)?
        )
        .unwrap();
        writeln!(
            unit,
            "def trial : Problem := {{\n  arity := {}\n  edit := {edit}",
            self.params.len()
        )
        .unwrap();
        writeln!(
            unit,
            "  pre := {}\n  body := portable",
            checks(&f.requires)?
        )
        .unwrap();
        writeln!(
            unit,
            "  entry := [{}]\n  out := {out}\n  words := {words:?} }}",
            entry.join(", ")
        )
        .unwrap();
        unit.push_str("abbrev AllEdits := Equivalent trial\nend Direct");
        Ok(unit)
    }
}

impl Region<'_> {
    pub(super) fn edit_caller(&self, name: &str) -> Result<String> {
        self.edit_parent(name, false)
    }

    fn edit_parent(&self, name: &str, shared: bool) -> Result<String> {
        use IrStmt::*;
        let (f, params) = self.caller(name)?;
        let edit = profile(f, &params)?;
        if !f.requires.is_empty() || params.len() != self.params.len() {
            return Err("expected an unconditional parent with matching view count".into());
        }
        let [
            guards @ ..,
            Call {
                dst: Some(dst),
                callee,
                args,
                is_try: false,
                on_err_drops,
                ..
            },
            Return {
                value: Some(PureExpr::Local(ret, U32, _)),
                ..
            },
        ] = f.body.as_slice()
        else {
            return Err("edit caller must directly return the region call".into());
        };
        if *callee != self.function.id
            || dst != ret
            || f.locals.get(dst.0 as usize).is_none_or(|l| l.ty != U32)
            || !on_err_drops.is_empty()
            || args.len() != params.len()
        {
            return Err("wrong edit tail call or return".into());
        }
        let mut order = vec![];
        for ((mode, arg), param) in args.iter().zip(&self.params) {
            let PureExpr::Local(
                id,
                Ty::Slice {
                    elem: ScalarTy::U32,
                    writable,
                },
                _,
            ) = arg
            else {
                return Err("edit caller must pass whole views".into());
            };
            let slot = id.0 as usize;
            if slot >= params.len()
                || params[slot].edit != param.edit
                || *writable != param.edit
                || *mode
                    != if param.edit {
                        ParamMode::InOut
                    } else {
                        ParamMode::In
                    }
                || order.contains(&slot)
            {
                return Err("edit caller must forward each input once in its original mode".into());
            }
            order.push(slot);
        }
        let mut cases = vec![];
        for guard in guards {
            if let If {
                cond,
                then_body,
                else_body,
                ..
            } = guard
                && else_body.is_empty()
                && let [Return { value: Some(v), .. }] = then_body.as_slice()
            {
                cases.push(format!("({}, {})", test(cond)?, expr(v)?));
            } else {
                return Err("only read-only early return guards may precede an edit call".into());
            }
        }
        let mut unit = self.edit_body(shared)?;
        writeln!(unit, "\nnamespace Direct\nopen Laser.Edit").unwrap();
        writeln!(
            unit,
            "def caller : Caller := {{\n  arity := {}\n  edit := {edit}",
            params.len()
        )
        .unwrap();
        writeln!(
            unit,
            "  guards := [{}]\n  order := {order:?} }}",
            cases.join(", ")
        )
        .unwrap();
        unit.push_str("abbrev RoutesTo := Routes trial caller\nabbrev ConnectedTo := Connected trial caller\nend Direct");
        Ok(unit)
    }
}
