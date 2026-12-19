//! Control-flow Tier-0 ownership & lexical-lock checks (`WithLock`, `If`, `ForCounted`,
//! `While`, `Match`, `SwitchInt`, `Return`, `Give`, `Fail`, `DropLocal`, `Break`/`Continue`)
//! split out of `laws.rs` (`LLP 0032.000` Step 17.0) to keep every compiler file comfortably
//! below the 1,500-LOC cap.
//!
//! @ref LLP 0032.000#1-summary — Step 17.0 laws.rs modularization

use std::collections::BTreeSet;

use laser_syntax::ParamMode;

use crate::aggregates::TypeDefs;
use crate::ir::*;
use crate::laws::{check_stmts, ActiveLock, LockKind, Part};
use crate::laws_audit::{
    block_always_terminates, check_expr_reads, check_lock_conflict,
};
use crate::moves::{check_live, reject, transfer};
use crate::types::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn check_ctrl_stmt(
    stmt: &IrStmt,
    f: &IrFunction,
    loans: crate::laws::LoanContext<'_>,
    defs: TypeDefs<'_>,
    fn_metas: &[(String, FacetSet, Vec<(ParamMode, Ty)>, Ty)],
    externs: &[(String, FacetSet)],
    locks: &mut Vec<ActiveLock>,
    lock_base: usize,
    live_linear: &mut BTreeSet<LocalId>,
    live_affine: &mut BTreeSet<LocalId>,
    live_cage_ptrs: &mut BTreeSet<LocalId>,
    loop_entry: Option<(&BTreeSet<LocalId>, &BTreeSet<LocalId>)>,
    diags: &mut Vec<Diagnostic>,
) {
    match stmt {
        IrStmt::WithLock {
            root,
            mutable,
            init_call,
            body,
            span,
            out_dst,
            ..
        } => {
            if out_dst
                .is_some_and(|id| defs.ownership(f.locals[id.0 as usize].ty) != OwnershipKind::Copy)
            {
                reject(diags, *span, "a borrow cannot produce a new owner");
            }
            if let Some(ic) = init_call {
                loans.projections.check_with(ic, *root, *span, diags);
                if let IrStmt::Call { args, dst, .. } = ic.as_ref() {
                    if dst.is_some_and(|id| {
                        defs.ownership(f.locals[id.0 as usize].ty) != OwnershipKind::Copy
                    }) || args.iter().any(|(mode, v)| {
                        *mode == ParamMode::Move
                            && defs.ownership(v.ty()) != OwnershipKind::Copy
                    }) {
                        reject(diags, *span, "a projection cannot take or produce an owner");
                    }
                }
                check_stmts(
                    f,
                    loans,
                    defs,
                    std::slice::from_ref(ic.as_ref()),
                    fn_metas,
                    externs,
                    locks,
                    live_linear,
                    live_affine,
                    live_cage_ptrs,
                    loop_entry,
                    diags,
                );
            } else if f.locals.get(root.0 as usize).is_some() {
                check_live(f, defs, *root, *span, live_linear, live_affine, diags);
            }
            let lock = ActiveLock {
                view: None,
                root: *root,
                part: Part::Whole,
                kind: if *mutable {
                    LockKind::Exclusive
                } else {
                    LockKind::Shared
                },
                span: *span,
            };
            check_lock_conflict(f, lock.clone(), locks, diags);
            locks.push(lock);
            // The explicit lock now protects the selected temporary and
            // its ancestors. Release unrelated actuals before the body.
            let projected = init_call.as_deref().filter(|ic| loans.projections.edge(ic).is_some());
            if let Some(IrStmt::Call { args, .. }) = projected {
                crate::laws::release_temp_arg_view_locks(f, args, locks, lock_base);
            }
            check_stmts(
                f,
                loans,
                defs,
                body,
                fn_metas,
                externs,
                locks,
                live_linear,
                live_affine,
                live_cage_ptrs,
                loop_entry,
                diags,
            );
            locks.pop();
            if projected.is_some() {
                crate::laws::release_temp_view(f, *root, locks, lock_base);
            }
        }
        IrStmt::If {
            cond,
            then_body,
            else_body,
            span,
        } => {
            check_expr_reads(f, defs, cond, locks, live_linear, live_affine, *span, diags);
            let mut lin_then = live_linear.clone();
            let mut lin_else = live_linear.clone();
            let mut aff_then = live_affine.clone();
            let mut aff_else = live_affine.clone();
            let mut ptr_then = live_cage_ptrs.clone();
            let mut ptr_else = live_cage_ptrs.clone();
            check_stmts(
                f, loans, defs, then_body, fn_metas, externs, locks,
                &mut lin_then, &mut aff_then, &mut ptr_then, loop_entry, diags,
            );
            check_stmts(
                f, loans, defs, else_body, fn_metas, externs, locks,
                &mut lin_else, &mut aff_else, &mut ptr_else, loop_entry, diags,
            );
            let then_term = block_always_terminates(then_body);
            let else_term = block_always_terminates(else_body);
            match (then_term, else_term) {
                (true, true) => {
                    live_linear.clear();
                    live_affine.clear();
                }
                (true, false) => {
                    *live_linear = lin_else;
                    *live_affine = aff_else;
                }
                (false, true) => {
                    *live_linear = lin_then;
                    *live_affine = aff_then;
                }
                (false, false) => {
                    if lin_then != lin_else {
                        diags.push(Diagnostic {
                            code: "LSR1005",
                            severity: Severity::Error,
                            span: *span,
                            message: "linear protocol tokens must be consumed identically across `if`/`else` branches (Law 4/5)".into(),
                            hint: Some("Consume or discard linear protocol tokens consistently on both branches.".into()),
                        });
                    }
                    *live_linear = lin_then;
                    *live_affine = aff_then.intersection(&aff_else).copied().collect();
                }
            }
        }
        IrStmt::ForCounted {
            start,
            end,
            body,
            span,
            ..
        } => {
            check_expr_reads(f, defs, start, locks, live_linear, live_affine, *span, diags);
            check_expr_reads(f, defs, end, locks, live_linear, live_affine, *span, diags);
            let before_lin = live_linear.clone();
            let before_aff = live_affine.clone();
            check_stmts(
                f, loans, defs, body, fn_metas, externs, locks,
                live_linear, live_affine, live_cage_ptrs, Some((&before_lin, &before_aff)), diags,
            );
            if block_always_terminates(body) {
                *live_linear = before_lin;
                *live_affine = before_aff;
            } else if *live_linear != before_lin || *live_affine != before_aff {
                diags.push(Diagnostic {
                    code: "LSR1005",
                    severity: Severity::Error,
                    span: *span,
                    message: "cannot consume outer moved value inside a loop body".into(),
                    hint: None,
                });
            }
        }
        IrStmt::While {
            cond,
            decreases,
            body,
            span,
            ..
        } => {
            if (f.certify.no_trap || !f.ensures.is_empty())
                && !f.facets.fuel
                && decreases.is_none()
            {
                diags.push(Diagnostic {
                    code: "LSR1009",
                    severity: Severity::Error,
                    span: *span,
                    message: "`while` loop in a contracted/certified function requires `facets: fuel` or an explicit `decreases` measure".into(),
                    hint: Some("Add `decreases <expr>` to prove termination or `facets: fuel`.".into()),
                });
            }
            check_expr_reads(f, defs, cond, locks, live_linear, live_affine, *span, diags);
            let before_lin = live_linear.clone();
            let before_aff = live_affine.clone();
            check_stmts(
                f, loans, defs, body, fn_metas, externs, locks,
                live_linear, live_affine, live_cage_ptrs, Some((&before_lin, &before_aff)), diags,
            );
            if block_always_terminates(body) {
                *live_linear = before_lin;
                *live_affine = before_aff;
            } else if *live_linear != before_lin || *live_affine != before_aff {
                diags.push(Diagnostic {
                    code: "LSR1005",
                    severity: Severity::Error,
                    span: *span,
                    message: "cannot consume outer moved value inside a `while` loop".into(),
                    hint: None,
                });
            }
        }
        IrStmt::Match {
            scrutinee,
            arms,
            span,
            ..
        } => {
            transfer(f, defs, scrutinee, locks, live_linear, live_affine, diags);
            let mut survivors: Vec<BTreeSet<LocalId>> = Vec::new();
            let mut aff_survivors: Vec<BTreeSet<LocalId>> = Vec::new();
            for arm in arms {
                let mut al = live_linear.clone();
                let mut af = live_affine.clone();
                let mut ap = live_cage_ptrs.clone();
                for &bid in &arm.bindings {
                    match defs.ownership(f.locals[bid.0 as usize].ty) {
                        OwnershipKind::LinearProtocol => {
                            al.insert(bid);
                        }
                        OwnershipKind::AffineRaii => {
                            af.insert(bid);
                        }
                        OwnershipKind::Copy => {}
                    }
                }
                check_stmts(
                    f, loans, defs, &arm.body, fn_metas, externs, locks,
                    &mut al, &mut af, &mut ap, loop_entry, diags,
                );
                if !block_always_terminates(&arm.body) {
                    survivors.push(al);
                    aff_survivors.push(af);
                }
            }
            merge_arm_survivors(
                &survivors,
                &aff_survivors,
                live_linear,
                live_affine,
                *span,
                "linear protocol tokens must be consumed identically across `match` arms",
                diags,
            );
        }
        IrStmt::SwitchInt {
            scrutinee,
            arms,
            default,
            span,
        } => {
            check_expr_reads(f, defs, scrutinee, locks, live_linear, live_affine, *span, diags);
            let mut survivors: Vec<BTreeSet<LocalId>> = Vec::new();
            let mut aff_survivors: Vec<BTreeSet<LocalId>> = Vec::new();
            for arm in arms {
                let mut al = live_linear.clone();
                let mut af = live_affine.clone();
                let mut ap = live_cage_ptrs.clone();
                check_stmts(
                    f, loans, defs, &arm.body, fn_metas, externs, locks,
                    &mut al, &mut af, &mut ap, loop_entry, diags,
                );
                if !block_always_terminates(&arm.body) {
                    survivors.push(al);
                    aff_survivors.push(af);
                }
            }
            let mut dl = live_linear.clone();
            let mut df = live_affine.clone();
            let mut dp = live_cage_ptrs.clone();
            check_stmts(
                f, loans, defs, default, fn_metas, externs, locks,
                &mut dl, &mut df, &mut dp, loop_entry, diags,
            );
            if !block_always_terminates(default) {
                survivors.push(dl);
                aff_survivors.push(df);
            }
            merge_arm_survivors(
                &survivors,
                &aff_survivors,
                live_linear,
                live_affine,
                *span,
                "linear protocol tokens must be consumed identically across integer `match` arms",
                diags,
            );
        }
        IrStmt::Return { value, span } => {
            if let Some(v) = value {
                transfer(f, defs, v, locks, live_linear, live_affine, diags);
            }
            if value.is_none() && defs.ownership(f.ret_ty) != OwnershipKind::Copy {
                reject(diags, *span, "missing owned return value");
            }
            for lid in live_linear.iter() {
                let l = &f.locals[lid.0 as usize];
                diags.push(Diagnostic {
                    code: "LSR1005",
                    severity: Severity::Error,
                    span: *span,
                    message: format!(
                        "linear protocol resource `{}` is unconsumed at `return` (Law 4/5, LLP 0014 §1.1)",
                        l.name
                    ),
                    hint: Some("Consume it explicitly before returning (containers holding linear elements are linear on normal paths).".into()),
                });
            }
            live_linear.clear();
            live_affine.clear();
        }
        IrStmt::Give { value, span } => {
            if defs.ownership(value.ty()) != OwnershipKind::Copy {
                reject(
                    diags,
                    *span,
                    "cannot move owned values out of a borrow with `give`",
                );
            }
            if value.ty().privilege() != Privilege::FirstClass {
                diags.push(Diagnostic {
                    code: "LSR1001",
                    severity: Severity::Error,
                    span: *span,
                    message: "`give` cannot return a second-class view out of a `with` block (Law 1/2)".into(),
                    hint: Some("Return a scalar, POD record, `Span`, or `Handle[T]`.".into()),
                });
            }
            check_expr_reads(f, defs, value, locks, live_linear, live_affine, *span, diags);
        }
        IrStmt::Fail { value, span } => {
            if defs.ownership(value.ty()) != OwnershipKind::Copy {
                reject(
                    diags,
                    *span,
                    "cannot pass an owner through the failure status",
                );
            }
            if f.facets.fail_sum.is_none() {
                diags.push(Diagnostic {
                    code: "LSR1007",
                    severity: Severity::Error,
                    span: *span,
                    message: "`fail` used in a function without `facets: fail[Err]`".into(),
                    hint: Some("Declare `facets: fail[YourErr]` in the function header.".into()),
                });
            }
            check_expr_reads(f, defs, value, locks, live_linear, live_affine, *span, diags);
            for lid in live_linear.iter() {
                let l = &f.locals[lid.0 as usize];
                diags.push(Diagnostic {
                    code: "LSR1005",
                    severity: Severity::Error,
                    span: *span,
                    message: format!(
                        "linear protocol resource `{}` is unconsumed on `fail` exit path (Law 4/5, LLP 0014 §1.1)",
                        l.name
                    ),
                    hint: Some("Explicitly drain or cancel linear protocol resources before `fail`.".into()),
                });
            }
            live_linear.clear();
            live_affine.clear();
        }
        IrStmt::DropLocal { local, span } => {
            let l = &f.locals[local.0 as usize];
            if defs.ownership(l.ty) == OwnershipKind::LinearProtocol {
                diags.push(Diagnostic {
                    code: "LSR1006",
                    severity: Severity::Error,
                    span: *span,
                    message: format!(
                        "cannot implicitly `DropLocal` linear protocol resource `{}` on a normal path (LLP 0014 §1.1)",
                        l.name
                    ),
                    hint: Some("Call an explicit drain or cancel consumer instead.".into()),
                });
            }
            live_affine.remove(local);
        }
        IrStmt::Break(span) | IrStmt::Continue(span) => match loop_entry {
            None => reject(diags, *span, "loop exit outside a loop"),
            Some((lin, aff)) if lin != live_linear || !aff.is_subset(live_affine) => {
                reject(diags, *span, "loop exit loses or consumes a carried owner")
            }
            _ => {}
        },
        _ => {}
    }
}

fn merge_arm_survivors(
    survivors: &[BTreeSet<LocalId>],
    aff_survivors: &[BTreeSet<LocalId>],
    live_linear: &mut BTreeSet<LocalId>,
    live_affine: &mut BTreeSet<LocalId>,
    span: laser_syntax::Span,
    msg: &str,
    diags: &mut Vec<Diagnostic>,
) {
    if let Some(first) = survivors.first() {
        for other in &survivors[1..] {
            if other != first {
                diags.push(Diagnostic {
                    code: "LSR1005",
                    severity: Severity::Error,
                    span,
                    message: msg.into(),
                    hint: None,
                });
            }
        }
        *live_linear = first.clone();
        if let Some(af0) = aff_survivors.first() {
            let mut inter = af0.clone();
            for o in &aff_survivors[1..] {
                inter = inter.intersection(o).copied().collect();
            }
            *live_affine = inter;
        }
    } else {
        live_linear.clear();
        live_affine.clear();
    }
}
