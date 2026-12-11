//! Call-site Law-1/3/4 checks, lock conflict helpers, and Bradley-Manna-Sipma `forall` linter.
//!
//! Split out of `laws.rs` (Step 0a, `LLP 0017.000 §2`) to stay well under the 1,500-line cap.

use std::collections::{BTreeMap, BTreeSet};

use laser_syntax::{BinOp, ParamMode, Span};

use crate::ir::*;
use crate::laws::{ActiveLock, LockKind};
use crate::types::*;

pub(crate) fn check_call_args_and_facets(
    f: &IrFunction,
    records: &[RecordDef],
    callee_name: &str,
    callee_facets: FacetSet,
    args: &[(ParamMode, PureExpr)],
    is_try: bool,
    span: Span,
    locks: &[ActiveLock],
    live_linear: &mut BTreeSet<LocalId>,
    live_affine: &mut BTreeSet<LocalId>,
    live_cage_ptrs: &mut BTreeSet<LocalId>,
    diags: &mut Vec<Diagnostic>,
) {
    if f.facets.no_gc && callee_facets.may_gc {
        diags.push(Diagnostic {
            code: "LSR1006",
            severity: Severity::Error,
            span,
            message: format!(
                "`no_gc` function `{}` cannot call `may_gc` function `{callee_name}` (Law 3)",
                f.name
            ),
            hint: Some("Outline slow paths via `tailcall` or remove `no_gc` and reload `Ptr32` from `RootSlot`.".into()),
        });
    }
    if callee_facets.may_gc && !live_cage_ptrs.is_empty() {
        diags.push(Diagnostic {
            code: "LSR1006",
            severity: Severity::Error,
            span,
            message: format!(
                "calling `may_gc` `{callee_name}` invalidates live `Ptr32` cage pointers (Law 3)"
            ),
            hint: Some("Reload `Ptr32` from a traced `RootSlot` inside a fresh `no_gc` scope.".into()),
        });
        live_cage_ptrs.clear();
    }
    if callee_facets.fail_sum.is_some() && !is_try {
        diags.push(Diagnostic {
            code: "LSR1007",
            severity: Severity::Error,
            span,
            message: format!(
                "call to fallible function `{callee_name}` must be marked with explicit `try`"
            ),
            hint: Some(format!("Write `try {callee_name}(...)` (zero hidden control flow).")),
        });
    }
    let mut call_locks: Vec<ActiveLock> = Vec::new();
    for (mode, expr) in args {
        if *mode != ParamMode::Move {
            check_expr_reads(f, records, expr, locks, live_linear, live_affine, span, diags);
        }
        if let Some((root, field)) = expr_root_path(expr) {
            let kind = match mode {
                ParamMode::In => LockKind::Shared,
                ParamMode::Out | ParamMode::InOut | ParamMode::Move => LockKind::Exclusive,
            };
            let al = ActiveLock {
                root,
                field,
                kind,
                span,
            };
            check_lock_conflict(f, al.clone(), locks, diags);
            check_lock_conflict(f, al.clone(), &call_locks, diags);
            call_locks.push(al);
            if *mode == ParamMode::Move {
                let rl = &f.locals[root.0 as usize];
                if rl.is_param && matches!(rl.mode, ParamMode::InOut | ParamMode::Out | ParamMode::In) {
                    diags.push(Diagnostic {
                        code: "LSR1012",
                        severity: Severity::Error,
                        span,
                        message: format!(
                            "cannot `move`-consume caller-owned parameter `{}` (mode `{:?}`)",
                            rl.name, rl.mode
                        ),
                        hint: Some("Declare the parameter `move` to transfer ownership into this function.".into()),
                    });
                }
                match rl.ty.ownership_in(records) {
                    OwnershipKind::LinearProtocol => {
                        if !live_linear.remove(&root) {
                            diags.push(Diagnostic {
                                code: "LSR1005",
                                severity: Severity::Error,
                                span,
                                message: format!(
                                    "linear protocol token `{}` was already moved/consumed (use-after-move, Law 4/5)",
                                    f.locals[root.0 as usize].name
                                ),
                                hint: None,
                            });
                        }
                    }
                    OwnershipKind::AffineRaii => {
                        if !live_affine.remove(&root) {
                            diags.push(Diagnostic {
                                code: "LSR1005",
                                severity: Severity::Error,
                                span,
                                message: format!(
                                    "owned value `{}` was already moved (use-after-move)",
                                    f.locals[root.0 as usize].name
                                ),
                                hint: None,
                            });
                        }
                    }
                    OwnershipKind::Copy => {}
                }
            }
        }
    }
    // Tier-0 linear-at-propagating-call check (`LLP 0015.001 §2`): after moving args, if this
    // call can propagate `fail` (`is_try` or fallible callee) while any `LinearProtocol` local
    // remains live in the caller frame, reject statically (`LSR1005`)!
    if (is_try || callee_facets.fail_sum.is_some()) && !live_linear.is_empty() {
        for lid in live_linear.iter() {
            let l = &f.locals[lid.0 as usize];
            diags.push(Diagnostic {
                code: "LSR1005",
                severity: Severity::Error,
                span,
                message: format!(
                    "linear protocol resource `{}` cannot remain live across fallible `try` call `{callee_name}` (LLP 0015.001 §2)",
                    l.name
                ),
                hint: Some("Consume or cancel linear protocol resources before propagating `try` calls.".into()),
            });
        }
    }
}

pub(crate) fn check_lock_conflict(
    f: &IrFunction,
    candidate: ActiveLock,
    existing: &[ActiveLock],
    diags: &mut Vec<Diagnostic>,
) {
    for ex in existing {
        if candidate.conflicts_with(ex) {
            diags.push(Diagnostic {
                code: "LSR1003",
                severity: Severity::Error,
                span: candidate.span,
                message: format!(
                    "aliasing conflict on `{}`: cannot acquire {:?} access while {:?} lock (from {}..{}) is active (Law 1)",
                    f.locals[candidate.root.0 as usize].name,
                    candidate.kind,
                    ex.kind,
                    ex.span.start,
                    ex.span.end
                ),
                hint: Some("Scope derived slice views inside a sub-block (`if true { let v = ... }`) or close the `with` lock block before mutating the owner.".into()),
            });
            break;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn check_expr_reads(
    f: &IrFunction,
    records: &[RecordDef],
    expr: &PureExpr,
    locks: &[ActiveLock],
    live_linear: &BTreeSet<LocalId>,
    live_affine: &BTreeSet<LocalId>,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) {
    match expr {
        PureExpr::Local(lid, ty, sp) => {
            let l = &f.locals[lid.0 as usize];
            if !l.is_param || l.mode == ParamMode::Move {
                match ty.ownership_in(records) {
                    OwnershipKind::LinearProtocol if !live_linear.contains(lid) => {
                        diags.push(Diagnostic {
                            code: "LSR1005",
                            severity: Severity::Error,
                            span: *sp,
                            message: format!("use of already-moved linear value `{}`", l.name),
                            hint: None,
                        });
                    }
                    OwnershipKind::AffineRaii if !live_affine.contains(lid) => {
                        diags.push(Diagnostic {
                            code: "LSR1005",
                            severity: Severity::Error,
                            span: *sp,
                            message: format!("use of already-moved owned value `{}`", l.name),
                            hint: None,
                        });
                    }
                    _ => {}
                }
            }
            check_lock_conflict(
                f,
                ActiveLock {
                    root: *lid,
                    field: None,
                    kind: LockKind::Shared,
                    span: *sp,
                },
                locks,
                diags,
            );
        }
        PureExpr::FieldGet { base, field_idx, span: sp, .. } => {
            if let PureExpr::Local(lid, _, _) = base.as_ref() {
                check_lock_conflict(
                    f,
                    ActiveLock {
                        root: *lid,
                        field: Some(*field_idx),
                        kind: LockKind::Shared,
                        span: *sp,
                    },
                    locks,
                    diags,
                );
            } else {
                check_expr_reads(f, records, base, locks, live_linear, live_affine, span, diags);
            }
        }
        PureExpr::Cast { expr, .. } | PureExpr::Unary { expr, .. } => {
            check_expr_reads(f, records, expr, locks, live_linear, live_affine, span, diags)
        }
        PureExpr::Binary { lhs, rhs, .. } => {
            check_expr_reads(f, records, lhs, locks, live_linear, live_affine, span, diags);
            check_expr_reads(f, records, rhs, locks, live_linear, live_affine, span, diags);
        }
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
            for fe in fields {
                check_expr_reads(f, records, fe, locks, live_linear, live_affine, span, diags);
            }
        }
        PureExpr::ErrorWrap { inner, .. } => {
            check_expr_reads(f, records, inner, locks, live_linear, live_affine, span, diags);
        }
        _ => {}
    }
}

pub(crate) fn expr_root_path(expr: &PureExpr) -> Option<(LocalId, Option<u32>)> {
    match expr {
        PureExpr::Local(id, _, _) => Some((*id, None)),
        PureExpr::FieldGet {
            base, field_idx, ..
        } => {
            if let PureExpr::Local(id, _, _) = base.as_ref() {
                Some((*id, Some(*field_idx)))
            } else {
                expr_root_path(base).map(|(r, _)| (r, None))
            }
        }
        _ => None,
    }
}

pub(crate) fn block_always_terminates(stmts: &[IrStmt]) -> bool {
    stmts.last().is_some_and(|s| {
        matches!(
            s,
            IrStmt::Return { .. } | IrStmt::Fail { .. } | IrStmt::Tailcall { .. }
        )
    })
}

/// Bradley–Manna–Sipma (VMCAI 2006) Array Property Fragment linter (`LLP 0013.002 §3`).
/// Rejects undecidable `a[i + 1]`, `a[b[i]]`, arithmetic on quantified `uvar`s in guards,
/// and nested quantifiers — emitting concrete auto-rewrite hints!
pub(crate) fn lint_bms_stmts(stmts: &[IrStmt], diags: &mut Vec<Diagnostic>) {
    for s in stmts {
        match s {
            IrStmt::ForCounted { invariants, body, .. } => {
                for inv in invariants {
                    lint_bms_expr(inv, diags);
                }
                lint_bms_stmts(body, diags);
            }
            IrStmt::While { invariants, body, .. } => {
                for inv in invariants {
                    lint_bms_expr(inv, diags);
                }
                lint_bms_stmts(body, diags);
            }
            IrStmt::If {
                then_body,
                else_body,
                ..
            } => {
                lint_bms_stmts(then_body, diags);
                lint_bms_stmts(else_body, diags);
            }
            IrStmt::WithLock { body, .. } => lint_bms_stmts(body, diags),
            IrStmt::Match { arms, .. } => {
                for a in arms {
                    lint_bms_stmts(&a.body, diags);
                }
            }
            IrStmt::SwitchInt { arms, default, .. } => {
                for a in arms {
                    lint_bms_stmts(&a.body, diags);
                }
                lint_bms_stmts(default, diags);
            }
            _ => {}
        }
    }
}

pub(crate) fn lint_bms_expr(expr: &PureExpr, diags: &mut Vec<Diagnostic>) {
    match expr {
        PureExpr::Forall {
            vars,
            guard,
            body,
            span,
        } => {
            let uvars: BTreeSet<&str> = vars.iter().map(String::as_str).collect();
            if vars.len() > 2 {
                diags.push(Diagnostic {
                    code: "LSR2010",
                    severity: Severity::Error,
                    span: *span,
                    message: format!(
                        "`forall` quantifier height {} exceeds decidable BMS cap of 2",
                        vars.len()
                    ),
                    hint: Some("Keep `forall` to at most 2 quantified indices for quadratic `|I|^2` instantiation.".into()),
                });
            }
            check_bms_guard(guard, &uvars, diags);
            check_bms_body(body, &uvars, diags);
        }
        PureExpr::Binary { lhs, rhs, .. } => {
            lint_bms_expr(lhs, diags);
            lint_bms_expr(rhs, diags);
        }
        PureExpr::Unary { expr, .. } => lint_bms_expr(expr, diags),
        PureExpr::WhenIs { body, .. } => lint_bms_expr(body, diags),
        _ => {}
    }
}

fn check_bms_guard(expr: &PureExpr, uvars: &BTreeSet<&str>, diags: &mut Vec<Diagnostic>) {
    match expr {
        PureExpr::Unary {
            op: laser_syntax::UnaryOp::Not,
            span,
            ..
        } => {
            diags.push(Diagnostic {
                code: "LSR2011",
                severity: Severity::Error,
                span: *span,
                message: "negation `!` is forbidden in a BMS `forall` index guard (undecidable)".into(),
                hint: Some("Use positive `&&`/`||` over `<=` and `==` only.".into()),
            });
        }
        PureExpr::Binary {
            op, lhs, rhs, span, ..
        } => match op {
            BinOp::And | BinOp::Or => {
                check_bms_guard(lhs, uvars, diags);
                check_bms_guard(rhs, uvars, diags);
            }
            BinOp::Le | BinOp::Ge | BinOp::Eq | BinOp::Lt | BinOp::Gt => {
                // Arithmetic on a quantified variable inside an index guard is undecidable (Thm 4.3)!
                if expr_has_uvar_arith(lhs, uvars) || expr_has_uvar_arith(rhs, uvars) {
                    diags.push(Diagnostic {
                        code: "LSR2012",
                        severity: Severity::Error,
                        span: *span,
                        message: "arithmetic on quantified index inside `forall` guard is undecidable (Bradley–Manna–Sipma Thm 4.3)".into(),
                        hint: Some("Move arithmetic onto program variables (`i <= n - 2`), or rewrite sortedness to height-2 `forall i, j where (0 <= i) && (i <= j) && (j <= n - 1) => ...`.".into()),
                    });
                }
            }
            _ => {}
        },
        _ => {}
    }
}

fn check_bms_body(expr: &PureExpr, uvars: &BTreeSet<&str>, diags: &mut Vec<Diagnostic>) {
    match expr {
        PureExpr::Forall { span, .. } => {
            diags.push(Diagnostic {
                code: "LSR2013",
                severity: Severity::Error,
                span: *span,
                message: "nested `forall` inside `forall` body breaks BMS quantifier alternation (Thm 3)".into(),
                hint: Some("Flatten into a single height-2 `forall i, j where ... => ...`.".into()),
            });
        }
        PureExpr::Binary {
            op, lhs, rhs, span, ..
        } => {
            if matches!(
                op,
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::WrapAdd | BinOp::WrapSub
            ) && (expr_mentions_uvar_name(lhs, uvars) || expr_mentions_uvar_name(rhs, uvars))
            {
                diags.push(Diagnostic {
                    code: "LSR2014",
                    severity: Severity::Error,
                    span: *span,
                    message: "arithmetic on quantified variable `i` (e.g. `a[i + 1]`) inside `forall` body is undecidable (BMS Thm 4.3)".into(),
                    hint: Some("Rewrite adjacent `a[i] <= a[i + 1]` into decidable pairwise `forall i, j where (0 <= i) && (i <= j) && (j <= n - 1) => a.at(i) <= a.at(j)`.".into()),
                });
            }
            check_bms_body(lhs, uvars, diags);
            check_bms_body(rhs, uvars, diags);
        }
        PureExpr::Unary { expr, .. } => check_bms_body(expr, uvars, diags),
        _ => {}
    }
}

fn expr_has_uvar_arith(expr: &PureExpr, uvars: &BTreeSet<&str>) -> bool {
    match expr {
        PureExpr::Binary { op, lhs, rhs, .. } => {
            let is_arith = matches!(
                op,
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::WrapAdd | BinOp::WrapSub
            );
            if is_arith
                && (expr_mentions_uvar_name(lhs, uvars) || expr_mentions_uvar_name(rhs, uvars))
            {
                return true;
            }
            expr_has_uvar_arith(lhs, uvars) || expr_has_uvar_arith(rhs, uvars)
        }
        _ => false,
    }
}

fn expr_mentions_uvar_name(expr: &PureExpr, uvars: &BTreeSet<&str>) -> bool {
    match expr {
        PureExpr::Binary { lhs, rhs, .. } => {
            expr_mentions_uvar_name(lhs, uvars) || expr_mentions_uvar_name(rhs, uvars)
        }
        PureExpr::Unary { expr, .. } => expr_mentions_uvar_name(expr, uvars),
        PureExpr::Hole { .. } => false,
        PureExpr::FieldGet { base, .. } => expr_mentions_uvar_name(base, uvars),
        PureExpr::ErrorWrap { inner, .. } => expr_mentions_uvar_name(inner, uvars),
        // Quantified variable names stored in `Local` via synthetic IDs or `RecordLit` placeholders:
        PureExpr::ByteStr(b, _) => {
            let s = std::str::from_utf8(b).unwrap_or("");
            uvars.contains(s)
        }
        _ => false,
    }
}

/// Public lookup helper for `laser query facts` / layout inspection.
pub fn summarize_locks_map(f: &IrFunction) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for l in &f.locals {
        m.insert(
            l.name.clone(),
            format!("{:?}/{:?}", l.mode, l.ty.privilege()),
        );
    }
    m
}
