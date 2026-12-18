//! @ref LLP 0049.014.003#revision — the only callable operation
//! is the checked parent in the exact prefix of this question.
use super::super::U64;
use super::{
    BOOL, IrFunction, IrStmt, ParamMode, PureExpr, Region, Result, ScalarTy, Ty, U32, condition,
    expr, instructions,
};
use laser_syntax::{BinOp, UnaryOp};
use std::collections::BTreeSet;
use std::fmt::Write;

const MODEL: &str = include_str!("../../../../../../lean/LaserCheck/LaserCheck/EditClient.lean");

pub(super) struct Context<'a> {
    client: &'a IrFunction,
    caller: &'a IrFunction,
    earlier: &'a [&'a IrFunction],
    slot: usize,
    loops: Vec<String>,
}

impl Context<'_> {
    pub(super) fn name_loop(&mut self, inv: &str, body: &str) -> String {
        let name = format!("client{}Loop{}", self.slot, self.loops.len());
        self.loops.push(format!(
            "def {name}Steps (_hook : K.Hook) (_fuel : Nat) : List K.Cmd := [{body}]\n\
             def {name} (_hook : K.Hook) (_fuel : Nat) : K.Cmd := (K.check {inv} (K.seq ({name}Steps _hook _fuel)))"
        ));
        format!("({name} _hook _fuel)")
    }

    pub(super) fn writable(&self, i: usize) -> bool {
        self.client.locals.get(i).is_some_and(|l| {
            matches!(
                l.ty,
                Ty::Slice {
                    elem: ScalarTy::U32,
                    writable: true
                }
            )
        })
    }
}

pub(super) fn number(e: &PureExpr) -> Result<String> {
    match e {
        PureExpr::Int(n, U64, _) if u64::try_from(*n).is_ok() => Ok(format!("(K.lit {n})")),
        PureExpr::Cast {
            expr: x,
            to: ScalarTy::U64,
            sign_ext_bits: 0,
            ..
        } if x.ty() == U32 => expr(x),
        PureExpr::Binary {
            op: BinOp::WrapMul,
            lhs,
            rhs,
            ty: U64,
            ..
        } => Ok(format!("(K.wideTimes {} {})", number(lhs)?, number(rhs)?)),
        _ => expr(e),
    }
}

pub(super) fn flag(e: &PureExpr) -> Result<String> {
    match e {
        PureExpr::Local(i, BOOL, _) => Ok(format!("(K.flag {})", i.0)),
        PureExpr::Unary {
            op: UnaryOp::Not,
            expr,
            ty: BOOL,
            ..
        } => Ok(format!("(K.invert {})", condition(expr, true)?)),
        _ => Err("unsupported client predicate".into()),
    }
}

pub(super) fn specific(s: &IrStmt) -> bool {
    use IrStmt::*;
    match s {
        Let { value, .. } | Assign { value, .. } => value.ty() != U32,
        Return { value: Some(v), .. } => v.ty() == U64,
        SliceTail { .. } | SliceTake { .. } | Call { .. } => true,
        _ => false,
    }
}

pub(super) fn statement(ctx: &Context<'_>, s: &IrStmt) -> Result<String> {
    use IrStmt::*;
    match s {
        Let { dst, value, .. } | Assign { dst, value, .. } if value.ty() == BOOL => {
            Ok(format!("K.putFlag {} {}", dst.0, condition(value, true)?))
        }
        Let {
            dst,
            value:
                PureExpr::Local(
                    i,
                    Ty::Slice {
                        elem: ScalarTy::U32,
                        writable,
                    },
                    _,
                ),
            ..
        } if ctx.writable(dst.0 as usize) == *writable => {
            Ok(format!("K.aliasView {} {}", dst.0, i.0))
        }
        Return { value: Some(v), .. } => Ok(format!("K.ret {}", number(v)?)),
        SliceTail {
            dst,
            slice,
            off: n,
            writable,
            ..
        }
        | SliceTake {
            dst,
            slice,
            len: n,
            writable,
            ..
        } if *writable == ctx.writable(dst.0 as usize)
            && (!*writable || ctx.writable(slice.0 as usize)) =>
        {
            Ok(format!(
                "K.part {} {} {} {}",
                matches!(s, SliceTail { .. }),
                dst.0,
                slice.0,
                expr(n)?
            ))
        }
        Call {
            dst: Some(dst),
            callee,
            args,
            is_try: false,
            on_err_drops,
            ..
        } if on_err_drops.is_empty() => {
            // @ref LLP 0049.017.008#revision — only previously emitted
            // clients can be nested. Resolve by IR identity, never by name.
            let nested = ctx
                .earlier
                .iter()
                .enumerate()
                .find(|(_, f)| f.id == *callee);
            let target = if *callee == ctx.caller.id {
                ctx.caller
            } else if let Some((_, f)) = nested {
                if f.ret_ty != U32 {
                    return Err("nested clients must return u32".into());
                }
                *f
            } else {
                return Err("unsupported client command or callee. List dependencies first".into());
            };
            if args.len() != target.params.len() || ctx.client.locals[dst.0 as usize].ty != U32 {
                return Err("client call signature mismatch".into());
            }
            let mut order = vec![];
            for ((mode, arg), i) in args.iter().zip(&target.params) {
                let PureExpr::Local(j, ty, _) = arg else {
                    return Err("client call needs local arguments".into());
                };
                let param = &target.locals[i.0 as usize];
                if param.mode != *mode
                    || param.ty != *ty
                    || ctx.client.locals[j.0 as usize].ty != *ty
                {
                    return Err("client call mode mismatch".into());
                }
                let kind = match (*ty, *mode) {
                    (U32, ParamMode::In) if nested.is_some() => "scalar",
                    (
                        Ty::Slice {
                            elem: ScalarTy::U32,
                            writable: false,
                        },
                        ParamMode::In,
                    ) => "read",
                    (
                        Ty::Slice {
                            elem: ScalarTy::U32,
                            writable: true,
                        },
                        ParamMode::InOut,
                    ) => "edit",
                    _ => return Err("client call mode mismatch".into()),
                };
                order.push(if nested.is_some() {
                    format!(".{kind} {}", j.0)
                } else {
                    j.0.to_string()
                });
            }
            let order = order.join(", ");
            Ok(match nested {
                Some((slot, _)) => format!(
                    "K.Client.enter client{slot} _hook _fuel {} [{order}]",
                    dst.0
                ),
                None => format!("K.call _hook {} [{order}]", dst.0),
            })
        }
        _ => Err("unsupported client command or callee".into()),
    }
}

impl Region<'_> {
    /// The extra clients remain portable. No source identifier or
    /// proof term from the request is interpolated in this output.
    pub fn client_value_input(&self, name: &str, clients: &str) -> Result<String> {
        let mut unit = self.edit_caller(name)?;
        let caller = self.caller(name)?.0;
        unit.push('\n');
        unit.push_str(
            MODEL
                .strip_prefix("import LaserCheck.EditOutcome\n")
                .ok_or("client import")?,
        );
        unit.push_str("\nnamespace Direct\nopen Laser.Edit\n");
        let mut seen = BTreeSet::new();
        let mut earlier = vec![];
        for (slot, id) in clients.split(',').enumerate() {
            let (f, params) = self.caller(id)?;
            if !seen.insert(id)
                || f.id == caller.id
                || params.len() != f.params.len()
                || !f.requires.is_empty()
                || !f.ensures.is_empty()
                || f.facets.fail_sum.is_some()
                || f.params.iter().enumerate().any(|(i, p)| p.0 as usize != i)
                || f.locals.iter().any(|l| {
                    !matches!(
                        l.ty,
                        U32 | BOOL
                            | Ty::Slice {
                                elem: ScalarTy::U32,
                                ..
                            }
                    )
                })
            {
                return Err("expected distinct K clients with plain u32 inputs and views".into());
            }
            let modes = params
                .iter()
                .zip(&f.params)
                .map(|(p, i)| {
                    if p.slice {
                        if p.edit { ".edit" } else { ".read" }
                    } else if f.locals[i.0 as usize].ty == U32 {
                        ".scalar"
                    } else {
                        ""
                    }
                })
                .collect::<Vec<_>>();
            if modes.contains(&"") {
                return Err("expected u32 client scalars".into());
            }
            let mut ctx = Context {
                client: f,
                caller,
                earlier: &earlier,
                slot,
                loops: vec![],
            };
            let body = instructions(&f.body, usize::MAX, Some(&mut ctx))?;
            for item in ctx.loops {
                writeln!(unit, "{item}").unwrap();
            }
            writeln!(
                unit,
                "def client{slot}Code (_hook : K.Hook) (_fuel : Nat) : List K.Cmd := [{}]",
                body.join(",\n    ")
            )
            .unwrap();
            writeln!(
                unit,
                "def client{slot} : K.Client trial caller := ⟨[{}],{},fun h n => K.seq (client{slot}Code h n)⟩",
                modes.join(", "),
                f.ret_ty == U64
            )
            .unwrap();
            earlier.push(f);
        }
        unit.push_str("end Direct");
        Ok(unit)
    }
}
