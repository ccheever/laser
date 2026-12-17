//! `witness.rs`-driven Lean `Oracle` trace recorder for `PilotState` (`LLP 0020.000 §1.3`).
//!
//! Split out of `lib.rs` to keep every file cleanly under the 1,500-LOC cap.
//! Driven directly by `TraceSchedule` (`tracked_locals` & `tracked_lens` computed from
//! `laser_verify::build_module_trace_schedules`), mirroring `witness.rs` expression/condition
//! opaque nodes without hand-maintained `!name.starts_with("__t")` guesses.
//!
//! @ref LLP 0020.000#13-step-61--dual-oracle-edge-2-tcb-fuzzer-deletion-soundness--batch-4th-arm-trace-replay — witness-driven trace schedule

use std::collections::BTreeMap;

use laser_ir::*;
use laser_syntax::{BinOp, UnaryOp};

use crate::{PilotState, PilotTrap, Val};

pub use laser_ir::ProofTraceSchedule as PilotTraceFnSpec;

pub type PilotTraceSchedule = BTreeMap<FnId, PilotTraceFnSpec>;

pub(crate) fn expr_has_trap_site(e: &PureExpr) -> bool {
    match e {
        PureExpr::Cast { expr, .. }
        | PureExpr::FieldGet { base: expr, .. }
        | PureExpr::ErrorWrap { inner: expr, .. } => expr_has_trap_site(expr),
        PureExpr::Unary { op, expr, ty, .. } => {
            (*op == UnaryOp::Neg && matches!(ty, Ty::Scalar(ScalarTy::I32 | ScalarTy::I64)))
                || expr_has_trap_site(expr)
        }
        PureExpr::Binary { op, lhs, rhs, ty, .. } => {
            (matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem)
                && ty.is_int())
                || expr_has_trap_site(lhs)
                || expr_has_trap_site(rhs)
        }
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
            fields.iter().any(expr_has_trap_site)
        }
        PureExpr::WhenIs { scrutinee, body, .. } => {
            expr_has_trap_site(scrutinee) || expr_has_trap_site(body)
        }
        PureExpr::Forall { guard, body, .. } => {
            expr_has_trap_site(guard) || expr_has_trap_site(body)
        }
        _ => false,
    }
}

impl<'a> PilotState<'a> {
    pub(crate) fn is_tracked_local(&self, f: &IrFunction, lid: LocalId) -> bool {
        if let Some(sched) = &self.trace_schedule {
            return sched
                .get(&f.id)
                .map(|s| s.tracked_locals.contains(&lid))
                .unwrap_or(false);
        }
        let l = &f.locals[lid.0 as usize];
        l.ty.is_int() && !l.is_temp
    }

    pub(crate) fn is_tracked_len(&self, f: &IrFunction, lid: LocalId) -> bool {
        if let Some(sched) = &self.trace_schedule {
            return sched
                .get(&f.id)
                .map(|s| s.tracked_lens.contains(&lid))
                .unwrap_or(false);
        }
        matches!(
            f.locals[lid.0 as usize].ty,
            Ty::Slice { .. }
                | Ty::SlabView(_) | Ty::RowEdit(_)
                | Ty::FrameBuffer(_)
                | Ty::Arena(_)
                | Ty::ArenaScalar(_)
                | Ty::ArenaHandle(_)
                | Ty::Pool(_)
                | Ty::FixedArray { .. }
                | Ty::FixedRows { .. }
        )
    }

    pub(crate) fn val_to_trace_int(v: &Val) -> i128 {
        match v {
            Val::Int(n) => *n,
            Val::Bool(b) => if *b { 1 } else { 0 },
            Val::Float(x) => x.to_bits() as i128,
            Val::View(v) => v.len() as i128,
            Val::Bytes(b) => b.len() as i128,
            Val::Slice(s) => s.len() as i128,
            Val::Arena { items, .. } => items.len() as i128,
            Val::Pool { len, .. } => *len as i128,
            _ => 0,
        }
    }

    // @ref LLP 0046.047.004#revision — the call keeps its original
    // argument. Only the trace consumes the component oracle events.
    pub(crate) fn projected_arg(
        &self,
        caller: FnId,
        site: u32,
        callee: FnId,
        index: usize,
    ) -> Option<&RecordProjection> {
        let schedule = self.trace_schedule.as_ref()?;
        if !schedule.get(&caller)?.projected_calls.contains(&site) {
            return None;
        }
        let id = self.module.func(callee).params.get(index)?;
        schedule.get(&callee)?.records.get(id)
    }

    fn projected_source(&self, f: &IrFunction, id: LocalId) -> Option<&RecordProjection> {
        self.trace_schedule.as_ref()?.get(&f.id)?.records.get(&id)
    }

    pub(crate) fn trace_record_arg(
        &mut self,
        arg: &PureExpr,
        f: &IrFunction,
        env: &[Val],
    ) -> Result<Val, PilotTrap> {
        match arg {
            PureExpr::RecordLit { record, fields, .. } => {
                let values = fields.iter().map(|field| self.eval_pure_traced(field, f, env))
                    .collect::<Result<_, _>>()?;
                Ok(Val::Record(*record, values))
            }
            PureExpr::Local(_, Ty::Record(record), _)
            | PureExpr::FieldGet { ty: Ty::Record(record), .. } => {
                let value = self.eval_pure(arg, f, env, None)?;
                let Val::Record(actual, fields) = &value else {
                    return Err(PilotTrap::Unsupported("missing record argument".into()));
                };
                if actual != record || fields.len() != self.module.record(*record).fields.len() {
                    return Err(PilotTrap::Unsupported("mismatched record argument".into()));
                }
                if !matches!(arg, PureExpr::Local(id, ..) if self.projected_source(f, *id).is_some()) {
                    for field in fields {
                        self.record_int(Self::val_to_trace_int(field));
                    }
                }
                Ok(value)
            }
            _ => Err(PilotTrap::Unsupported("unsupported record projection".into())),
        }
    }

    /// Evaluate `e` while recording every `(opaque ty)` read in exact `witness.rs::ser_cexpr` order!
    pub(crate) fn eval_pure_traced(
        &mut self,
        e: &PureExpr,
        f: &IrFunction,
        env: &[Val],
    ) -> Result<Val, PilotTrap> {
        if self.trace.is_none() {
            return self.eval_pure(e, f, env, None);
        }
        match e {
            PureExpr::Int(_, _, _) | PureExpr::Byte(_, _) => self.eval_pure(e, f, env, None),
            PureExpr::Local(lid, _, _) => {
                let v = self.eval_pure(e, f, env, None)?;
                if !self.is_tracked_local(f, *lid) {
                    self.record_int(Self::val_to_trace_int(&v));
                }
                Ok(v)
            }
            PureExpr::SliceLen { slice, .. } => {
                let v = self.eval_pure(e, f, env, None)?;
                if !self.is_tracked_len(f, *slice) {
                    self.record_int(Self::val_to_trace_int(&v));
                }
                Ok(v)
            }
            PureExpr::ContainerLen { container, .. } => {
                let v = self.eval_pure(e, f, env, None)?;
                if !self.is_tracked_len(f, *container) {
                    self.record_int(Self::val_to_trace_int(&v));
                }
                Ok(v)
            }
            PureExpr::Cast {
                expr,
                sign_ext_bits,
                ..
            } => {
                if *sign_ext_bits != 0 {
                    if expr_has_trap_site(expr) {
                        let _ = self.eval_pure_traced(expr, f, env)?;
                    }
                    let v = self.eval_pure(e, f, env, None)?;
                    self.record_int(Self::val_to_trace_int(&v));
                    Ok(v)
                } else {
                    let _ = self.eval_pure_traced(expr, f, env)?;
                    self.eval_pure(e, f, env, None)
                }
            }
            PureExpr::Unary {
                op: UnaryOp::Neg,
                expr,
                ..
            } => {
                let _ = self.eval_pure_traced(expr, f, env)?;
                self.eval_pure(e, f, env, None)
            }
            PureExpr::Binary { lhs, rhs, .. } => {
                let _ = self.eval_pure_traced(lhs, f, env)?;
                let _ = self.eval_pure_traced(rhs, f, env)?;
                self.eval_pure(e, f, env, None)
            }
            PureExpr::FieldGet { base, field_idx, record, ty, .. } => {
                if let PureExpr::Local(id, Ty::Record(r), _) = **base
                    && r == *record
                    && self.projected_source(f, id)
                        .and_then(|plan| plan.slot(*record, *field_idx, *ty)).is_some()
                {
                    return self.eval_pure(e, f, env, None);
                }
                if expr_has_trap_site(base) {
                    let _ = self.eval_pure_traced(base, f, env)?;
                }
                let v = self.eval_pure(e, f, env, None)?;
                self.record_int(Self::val_to_trace_int(&v));
                Ok(v)
            }
            PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
                for fe in fields {
                    if expr_has_trap_site(fe) {
                        let _ = self.eval_pure_traced(fe, f, env)?;
                    }
                }
                let v = self.eval_pure(e, f, env, None)?;
                self.record_int(Self::val_to_trace_int(&v));
                Ok(v)
            }
            PureExpr::Unary { expr, .. } | PureExpr::ErrorWrap { inner: expr, .. } => {
                if expr_has_trap_site(expr) {
                    let _ = self.eval_pure_traced(expr, f, env)?;
                }
                let v = self.eval_pure(e, f, env, None)?;
                self.record_int(Self::val_to_trace_int(&v));
                Ok(v)
            }
            PureExpr::WhenIs {
                scrutinee, body, ..
            } => {
                for sub in [scrutinee.as_ref(), body.as_ref()] {
                    if expr_has_trap_site(sub) {
                        let _ = self.eval_pure_traced(sub, f, env)?;
                    }
                }
                let v = self.eval_pure(e, f, env, None)?;
                self.record_int(Self::val_to_trace_int(&v));
                Ok(v)
            }
            PureExpr::Forall { guard, body, .. } => {
                for sub in [guard.as_ref(), body.as_ref()] {
                    if expr_has_trap_site(sub) {
                        let _ = self.eval_pure_traced(sub, f, env)?;
                    }
                }
                let v = self.eval_pure(e, f, env, None)?;
                self.record_int(Self::val_to_trace_int(&v));
                Ok(v)
            }
            PureExpr::Float(_, _, _)
            | PureExpr::Bool(_, _)
            | PureExpr::ByteStr(_, _)
            | PureExpr::RomRef { .. }
            | PureExpr::ResultVal(_, _)
            | PureExpr::FixedZero { .. }
            | PureExpr::Hole { .. } => {
                let v = self.eval_pure(e, f, env, None)?;
                self.record_int(Self::val_to_trace_int(&v));
                Ok(v)
            }
        }
    }

    /// Evaluate `cond` while recording oracle entries in exact `witness.rs::ser_cond` order!
    pub(crate) fn eval_cond_traced(
        &mut self,
        cond: &PureExpr,
        f: &IrFunction,
        env: &[Val],
    ) -> Result<bool, PilotTrap> {
        if self.trace.is_none() {
            return Ok(matches!(self.eval_pure(cond, f, env, None)?, Val::Bool(true)));
        }
        match cond {
            PureExpr::Bool(b, _) => Ok(*b),
            PureExpr::Unary {
                op: UnaryOp::Not,
                expr,
                ..
            } => Ok(!self.eval_cond_traced(expr, f, env)?),
            PureExpr::Binary {
                op: BinOp::And,
                lhs,
                rhs,
                ..
            } => {
                let l = self.eval_cond_traced(lhs, f, env)?;
                if !l {
                    return Ok(false);
                }
                self.eval_cond_traced(rhs, f, env)
            }
            PureExpr::Binary {
                op: BinOp::Or,
                lhs,
                rhs,
                ..
            } => {
                let l = self.eval_cond_traced(lhs, f, env)?;
                if l {
                    return Ok(true);
                }
                self.eval_cond_traced(rhs, f, env)
            }
            PureExpr::Binary {
                op: BinOp::Le | BinOp::Lt | BinOp::Eq | BinOp::Ne,
                lhs,
                rhs,
                ..
            } => {
                let _ = self.eval_pure_traced(lhs, f, env)?;
                let _ = self.eval_pure_traced(rhs, f, env)?;
                Ok(matches!(self.eval_pure(cond, f, env, None)?, Val::Bool(true)))
            }
            PureExpr::Binary {
                op: BinOp::Ge | BinOp::Gt,
                lhs,
                rhs,
                ..
            } => {
                // `ser_cond` lowers `Ge`/`Gt` to `(le rhs lhs)` / `(lt rhs lhs)`!
                let _ = self.eval_pure_traced(rhs, f, env)?;
                let _ = self.eval_pure_traced(lhs, f, env)?;
                Ok(matches!(self.eval_pure(cond, f, env, None)?, Val::Bool(true)))
            }
            _ => {
                if expr_has_trap_site(cond) {
                    let _ = self.eval_pure_traced(cond, f, env)?;
                    let _ = self.eval_pure_traced(cond, f, env)?;
                }
                let res = matches!(self.eval_pure(cond, f, env, None)?, Val::Bool(true));
                self.record_bool(res);
                Ok(res)
            }
        }
    }
}
