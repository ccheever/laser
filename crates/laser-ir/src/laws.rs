//! Tier-0 checkers:
//! 1. Laws 1–6 ownership, field-path lexical locks, linear token consumption, `no_gc` privilege cap.
//! 2. Bradley–Manna–Sipma (VMCAI 2006) `forall` decidability linter with concrete rewrite hints.
//!
//! @ref LLP 0011.000#4-privilege-lattice-ownership-laws-16--flux-mode-refinements — Laws 1-6
//! @ref LLP 0013.002#3-bradley-manna--sipma--whats-decidable-about-arrays-vmcai-2006 — BMS linter

use std::collections::{BTreeMap, BTreeSet};

use laser_syntax::{BinOp, ParamMode, Span};

use crate::ir::*;
use crate::types::*;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum LockKind {
    Shared,
    Exclusive,
}

#[derive(Clone, Debug)]
struct ActiveLock {
    root: LocalId,
    field: Option<u32>,
    kind: LockKind,
    span: Span,
}

impl ActiveLock {
    fn conflicts_with(&self, other: &Self) -> bool {
        if self.root != other.root {
            return false;
        }
        // Distinct fields of the same root do NOT conflict (field-path lock granularity!).
        if let (Some(f1), Some(f2)) = (self.field, other.field) {
            if f1 != f2 {
                return false;
            }
        }
        // `(in, in)` shared overlap is allowed; any exclusive participant conflicts.
        self.kind == LockKind::Exclusive || other.kind == LockKind::Exclusive
    }
}

/// Run Tier-0 ownership (Laws 1–6), `no_gc` privilege cap, and BMS `forall` linting over `module`.
pub fn check_tier0(module: &mut IrModule) {
    let mut diags = Vec::new();
    check_record_privilege_rules(module, &mut diags);

    let fn_metas: Vec<(String, FacetSet, Vec<(ParamMode, Ty)>, Ty)> = module
        .functions
        .iter()
        .map(|f| {
            let ps = f
                .params
                .iter()
                .map(|pid| {
                    let l = &f.locals[pid.0 as usize];
                    (l.mode, l.ty)
                })
                .collect();
            (f.name.clone(), f.facets, ps, f.ret_ty)
        })
        .collect();

    for f in &module.functions {
        check_fn_laws(f, &module.records, &fn_metas, &module.externs, &mut diags);
        for req in &f.requires {
            lint_bms_expr(req, &mut diags);
        }
        for ens in &f.ensures {
            lint_bms_expr(ens, &mut diags);
        }
        lint_bms_stmts(&f.body, &mut diags);
    }

    module.diagnostics.extend(diags);
}

/// Law 1a / Osvald Rule 1: no `FirstClass` record or sum may store any `SecondClass*` view.
fn check_record_privilege_rules(module: &IrModule, diags: &mut Vec<Diagnostic>) {
    for r in &module.records {
        for f in &r.fields {
            if f.ty.privilege() != Privilege::FirstClass {
                diags.push(Diagnostic {
                    code: "LSR1001",
                    severity: Severity::Error,
                    span: r.span,
                    message: format!(
                        "record `{}` field `{}` stores a second-class view type (violates Law 1/2)",
                        r.name, f.name
                    ),
                    hint: Some("Store a value `Span` cursor or `Handle[T]` instead of a view.".into()),
                });
            }
        }
    }
    for s in &module.sums {
        for v in &s.variants {
            for (fname, ty) in &v.fields {
                if ty.privilege() != Privilege::FirstClass {
                    diags.push(Diagnostic {
                        code: "LSR1001",
                        severity: Severity::Error,
                        span: s.span,
                        message: format!(
                            "sum `{}.{}` field `{}` stores a second-class view type (violates Law 1/2)",
                            s.name, v.name, fname
                        ),
                        hint: Some("Store a value `Span` cursor or `Handle[T]` instead of a view.".into()),
                    });
                }
            }
        }
    }
}

fn check_fn_laws(
    f: &IrFunction,
    records: &[RecordDef],
    fn_metas: &[(String, FacetSet, Vec<(ParamMode, Ty)>, Ty)],
    externs: &[(String, FacetSet)],
    diags: &mut Vec<Diagnostic>,
) {
    // Law 1a: returning a View/MutView requires EXACTLY ONE `project` parameter.
    let project_count = f
        .params
        .iter()
        .filter(|pid| f.locals[pid.0 as usize].is_project)
        .count();
    if f.ret_ty.privilege() != Privilege::FirstClass {
        if project_count != 1 {
            diags.push(Diagnostic {
                code: "LSR1002",
                severity: Severity::Error,
                span: f.header_span,
                message: format!(
                    "function `{}` returns a second-class view without exactly one `project` root parameter (found {project_count}; Law 1a)",
                    f.name
                ),
                hint: Some("Mark exactly one `in`/`inout` parameter `project`, or return a value `Span`/`Handle[T]`.".into()),
            });
        }
    } else if project_count > 0 {
        diags.push(Diagnostic {
            code: "LSR1002",
            severity: Severity::Warning,
            span: f.header_span,
            message: format!(
                "function `{}` declares `project` parameter but returns a first-class value",
                f.name
            ),
            hint: None,
        });
    }

    // Track active lexical locks, strictly linear protocol tokens (must-consume on every exit),
    // affine RAII owned resources (use-after-move forbidden; auto-dropped on scope exit/fail!),
    // and live `Ptr32` cage pointers.
    let mut locks: Vec<ActiveLock> = Vec::new();
    let mut live_linear: BTreeSet<LocalId> = BTreeSet::new();
    let mut live_affine: BTreeSet<LocalId> = BTreeSet::new();
    let mut live_cage_ptrs: BTreeSet<LocalId> = BTreeSet::new();

    for &pid in &f.params {
        let l = &f.locals[pid.0 as usize];
        if l.mode == ParamMode::Move {
            match l.ty.ownership_in(records) {
                OwnershipKind::LinearProtocol => {
                    live_linear.insert(pid);
                }
                OwnershipKind::AffineRaii => {
                    live_affine.insert(pid);
                }
                OwnershipKind::Copy => {}
            }
        }
        if matches!(l.ty, Ty::Ptr32(_)) {
            live_cage_ptrs.insert(pid);
        }
    }

    check_stmts(
        f,
        records,
        &f.body,
        fn_metas,
        externs,
        &mut locks,
        &mut live_linear,
        &mut live_affine,
        &mut live_cage_ptrs,
        diags,
    );

    // Check unconsumed linear locals at implicit fallthrough (non-returning void fns).
    if f.ret_ty == Ty::Scalar(ScalarTy::Unit) && !live_linear.is_empty() {
        for lid in &live_linear {
            let l = &f.locals[lid.0 as usize];
            diags.push(Diagnostic {
                code: "LSR1005",
                severity: Severity::Error,
                span: l.span,
                message: format!(
                    "linear value `{}` is not consumed before function `{}` exits (Law 4/5)",
                    l.name, f.name
                ),
                hint: Some("Consume it via `publish(move ...)`, `reclaim(move ...)`, or `discard(move ...)`.".into()),
            });
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn check_stmts(
    f: &IrFunction,
    records: &[RecordDef],
    stmts: &[IrStmt],
    fn_metas: &[(String, FacetSet, Vec<(ParamMode, Ty)>, Ty)],
    externs: &[(String, FacetSet)],
    locks: &mut Vec<ActiveLock>,
    live_linear: &mut BTreeSet<LocalId>,
    live_affine: &mut BTreeSet<LocalId>,
    live_cage_ptrs: &mut BTreeSet<LocalId>,
    diags: &mut Vec<Diagnostic>,
) {
    for stmt in stmts {
        match stmt {
            IrStmt::Let { dst, value, span } => {
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
                let l = &f.locals[dst.0 as usize];
                match l.ty.ownership_in(records) {
                    OwnershipKind::LinearProtocol => {
                        live_linear.insert(*dst);
                    }
                    OwnershipKind::AffineRaii => {
                        live_affine.insert(*dst);
                    }
                    OwnershipKind::Copy => {}
                }
                if matches!(l.ty, Ty::Ptr32(_)) {
                    live_cage_ptrs.insert(*dst);
                }
            }
            IrStmt::Assign { dst, value, span } => {
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        root: *dst,
                        field: None,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::FieldAssign {
                base,
                field_idx,
                value,
                span,
                ..
            } => {
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        root: *base,
                        field: Some(*field_idx),
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::SliceLoad {
                slice, index, span, ..
            } => {
                check_expr_reads(f, records, index, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        root: *slice,
                        field: None,
                        kind: LockKind::Shared,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::SliceStore {
                slice,
                index,
                value,
                span,
                ..
            } => {
                check_expr_reads(f, records, index, locks, live_linear, live_affine, *span, diags);
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        root: *slice,
                        field: None,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::SliceEqAt {
                slice, index, span, ..
            }
            | IrStmt::SliceReadLe {
                slice, index, span, ..
            }
            | IrStmt::V128LoadU {
                slice, index, span, ..
            } => {
                check_expr_reads(f, records, index, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        root: *slice,
                        field: None,
                        kind: LockKind::Shared,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::V128Or { lhs, rhs, span, .. } => {
                check_expr_reads(f, records, lhs, locks, live_linear, live_affine, *span, diags);
                check_expr_reads(f, records, rhs, locks, live_linear, live_affine, *span, diags);
            }
            IrStmt::V128AllAscii { val, span, .. } => {
                check_expr_reads(f, records, val, locks, live_linear, live_affine, *span, diags);
            }
            IrStmt::ArenaNew { dst, budget_bytes, span, .. } => {
                check_expr_reads(f, records, budget_bytes, locks, live_linear, live_affine, *span, diags);
                match f.locals[dst.0 as usize].ty.ownership_in(records) {
                    OwnershipKind::LinearProtocol => {
                        live_linear.insert(*dst);
                    }
                    OwnershipKind::AffineRaii => {
                        live_affine.insert(*dst);
                    }
                    OwnershipKind::Copy => {}
                }
            }
            IrStmt::PoolNew { dst, cap, span, .. } => {
                check_expr_reads(f, records, cap, locks, live_linear, live_affine, *span, diags);
                match f.locals[dst.0 as usize].ty.ownership_in(records) {
                    OwnershipKind::LinearProtocol => {
                        live_linear.insert(*dst);
                    }
                    OwnershipKind::AffineRaii => {
                        live_affine.insert(*dst);
                    }
                    OwnershipKind::Copy => {}
                }
            }
            IrStmt::ArenaPush { arena, value, span, .. } => {
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        root: *arena,
                        field: None,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::ArenaGet { arena, index, span, .. } => {
                check_expr_reads(f, records, index, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        root: *arena,
                        field: None,
                        kind: LockKind::Shared,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::ArenaSet { arena, index, value, span, .. } => {
                check_expr_reads(f, records, index, locks, live_linear, live_affine, *span, diags);
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        root: *arena,
                        field: None,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::PoolInsert { pool, value, span, .. } => {
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        root: *pool,
                        field: None,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::PoolGet { pool, handle, span, .. }
            | IrStmt::PoolIsLive { pool, handle, span, .. } => {
                check_expr_reads(f, records, handle, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        root: *pool,
                        field: None,
                        kind: LockKind::Shared,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::PoolUpdate { pool, handle, value, span } => {
                check_expr_reads(f, records, handle, locks, live_linear, live_affine, *span, diags);
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        root: *pool,
                        field: None,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::PoolRemove { pool, handle, span, .. } => {
                check_expr_reads(f, records, handle, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        root: *pool,
                        field: None,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::CageLoad {
                dst,
                cage,
                offset,
                span,
                ..
            } => {
                if !f.facets.no_gc {
                    diags.push(Diagnostic {
                        code: "LSR1006",
                        severity: Severity::Error,
                        span: *span,
                        message: "`cage_load` requires `facets: no_gc` (Law 3)".into(),
                        hint: Some("Add `no_gc` to this function's facets or isolate cage ops in a `no_gc` helper.".into()),
                    });
                }
                check_expr_reads(f, records, offset, locks, live_linear, live_affine, *span, diags);
                let _ = cage;
                if matches!(f.locals[dst.0 as usize].ty, Ty::Ptr32(_)) {
                    live_cage_ptrs.insert(*dst);
                }
            }
            IrStmt::CageStoreBarrier { offset, value, span, .. } => {
                if !f.facets.no_gc {
                    diags.push(Diagnostic {
                        code: "LSR1006",
                        severity: Severity::Error,
                        span: *span,
                        message: "`cage_store_barrier` requires `facets: no_gc` (Law 3)".into(),
                        hint: Some("Confine direct cage stores to `no_gc` scopes.".into()),
                    });
                }
                check_expr_reads(f, records, offset, locks, live_linear, live_affine, *span, diags);
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
            }
            IrStmt::Call {
                dst,
                callee,
                args,
                is_try,
                span,
                ..
            } => {
                let (cname, cfacets, _, _) = &fn_metas[callee.0 as usize];
                check_call_args_and_facets(
                    f,
                    records,
                    cname,
                    *cfacets,
                    args,
                    *is_try,
                    *span,
                    locks,
                    live_linear,
                    live_affine,
                    live_cage_ptrs,
                    diags,
                );
                if let Some(d) = dst {
                    match f.locals[d.0 as usize].ty.ownership_in(records) {
                        OwnershipKind::LinearProtocol => {
                            live_linear.insert(*d);
                        }
                        OwnershipKind::AffineRaii => {
                            live_affine.insert(*d);
                        }
                        OwnershipKind::Copy => {}
                    }
                    if matches!(f.locals[d.0 as usize].ty, Ty::Ptr32(_)) {
                        live_cage_ptrs.insert(*d);
                    }
                }
            }
            IrStmt::BuiltinCall { dst, name, args, span, .. } => {
                let mut bf = FacetSet::default();
                if matches!(name.as_str(), "eval_turn" | "reclaim" | "lease_arena") {
                    bf.may_gc = true;
                }
                check_call_args_and_facets(
                    f,
                    records,
                    name,
                    bf,
                    args,
                    false,
                    *span,
                    locks,
                    live_linear,
                    live_affine,
                    live_cage_ptrs,
                    diags,
                );
                if let Some(d) = dst {
                    match f.locals[d.0 as usize].ty.ownership_in(records) {
                        OwnershipKind::LinearProtocol => {
                            live_linear.insert(*d);
                        }
                        OwnershipKind::AffineRaii => {
                            live_affine.insert(*d);
                        }
                        OwnershipKind::Copy => {}
                    }
                }
            }
            IrStmt::Tailcall {
                callee_name,
                callee_id,
                args,
                span,
            } => {
                let mut cf = FacetSet::default();
                if let Some(cid) = callee_id {
                    cf = fn_metas[cid.0 as usize].1;
                } else if let Some((_, ef)) = externs.iter().find(|(n, _)| n == callee_name) {
                    cf = *ef;
                }
                let mut tail_cf = cf;
                tail_cf.may_gc = false;
                check_call_args_and_facets(
                    f,
                    records,
                    callee_name,
                    tail_cf,
                    args,
                    false,
                    *span,
                    locks,
                    live_linear,
                    live_affine,
                    live_cage_ptrs,
                    diags,
                );
                if !live_linear.is_empty() || !live_affine.is_empty() {
                    diags.push(Diagnostic {
                        code: "LSR1005",
                        severity: Severity::Error,
                        span: *span,
                        message: "cannot `tailcall` with pending linear/RAII resources needing cleanup in frame".into(),
                        hint: None,
                    });
                }
                live_linear.clear();
                live_affine.clear();
            }
            IrStmt::WithLock {
                root,
                mutable,
                init_call,
                body,
                span,
                ..
            } => {
                if let Some(ic) = init_call {
                    check_stmts(
                        f,
                        records,
                        std::slice::from_ref(ic.as_ref()),
                        fn_metas,
                        externs,
                        locks,
                        live_linear,
                        live_affine,
                        live_cage_ptrs,
                        diags,
                    );
                }
                let lock = ActiveLock {
                    root: *root,
                    field: None,
                    kind: if *mutable {
                        LockKind::Exclusive
                    } else {
                        LockKind::Shared
                    },
                    span: *span,
                };
                check_lock_conflict(f, lock.clone(), locks, diags);
                locks.push(lock);
                check_stmts(
                    f,
                    records,
                    body,
                    fn_metas,
                    externs,
                    locks,
                    live_linear,
                    live_affine,
                    live_cage_ptrs,
                    diags,
                );
                locks.pop();
            }
            IrStmt::If {
                cond,
                then_body,
                else_body,
                span,
            } => {
                check_expr_reads(f, records, cond, locks, live_linear, live_affine, *span, diags);
                let mut lin_then = live_linear.clone();
                let mut lin_else = live_linear.clone();
                let mut aff_then = live_affine.clone();
                let mut aff_else = live_affine.clone();
                let mut ptr_then = live_cage_ptrs.clone();
                let mut ptr_else = live_cage_ptrs.clone();
                check_stmts(f, records, then_body, fn_metas, externs, locks, &mut lin_then, &mut aff_then, &mut ptr_then, diags);
                check_stmts(f, records, else_body, fn_metas, externs, locks, &mut lin_else, &mut aff_else, &mut ptr_else, diags);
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
                        // Affine RAII containers are live after `if`/`else` iff live on BOTH branches
                        // (if moved on one branch, auto-dropped on the other at branch join!).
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
                check_expr_reads(f, records, start, locks, live_linear, live_affine, *span, diags);
                check_expr_reads(f, records, end, locks, live_linear, live_affine, *span, diags);
                let before_lin = live_linear.clone();
                let before_aff = live_affine.clone();
                check_stmts(f, records, body, fn_metas, externs, locks, live_linear, live_affine, live_cage_ptrs, diags);
                if *live_linear != before_lin || *live_affine != before_aff {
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
                if (f.certify.no_trap || !f.ensures.is_empty()) && !f.facets.fuel && decreases.is_none() {
                    diags.push(Diagnostic {
                        code: "LSR1009",
                        severity: Severity::Error,
                        span: *span,
                        message: "`while` loop in a contracted/certified function requires `facets: fuel` or an explicit `decreases` measure".into(),
                        hint: Some("Add `decreases <expr>` to prove termination or `facets: fuel`.".into()),
                    });
                }
                check_expr_reads(f, records, cond, locks, live_linear, live_affine, *span, diags);
                let before_lin = live_linear.clone();
                let before_aff = live_affine.clone();
                check_stmts(f, records, body, fn_metas, externs, locks, live_linear, live_affine, live_cage_ptrs, diags);
                if *live_linear != before_lin || *live_affine != before_aff {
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
                check_expr_reads(f, records, scrutinee, locks, live_linear, live_affine, *span, diags);
                let mut survivors: Vec<BTreeSet<LocalId>> = Vec::new();
                let mut aff_survivors: Vec<BTreeSet<LocalId>> = Vec::new();
                for arm in arms {
                    let mut al = live_linear.clone();
                    let mut af = live_affine.clone();
                    let mut ap = live_cage_ptrs.clone();
                    for &bid in &arm.bindings {
                        match f.locals[bid.0 as usize].ty.ownership_in(records) {
                            OwnershipKind::LinearProtocol => {
                                al.insert(bid);
                            }
                            OwnershipKind::AffineRaii => {
                                af.insert(bid);
                            }
                            OwnershipKind::Copy => {}
                        }
                    }
                    check_stmts(f, records, &arm.body, fn_metas, externs, locks, &mut al, &mut af, &mut ap, diags);
                    if !block_always_terminates(&arm.body) {
                        survivors.push(al);
                        aff_survivors.push(af);
                    }
                }
                if let Some(first) = survivors.first() {
                    for other in &survivors[1..] {
                        if other != first {
                            diags.push(Diagnostic {
                                code: "LSR1005",
                                severity: Severity::Error,
                                span: *span,
                                message: "linear protocol tokens must be consumed identically across `match` arms".into(),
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
            IrStmt::SwitchInt {
                scrutinee,
                arms,
                default,
                span,
            } => {
                check_expr_reads(f, records, scrutinee, locks, live_linear, live_affine, *span, diags);
                let mut survivors: Vec<BTreeSet<LocalId>> = Vec::new();
                let mut aff_survivors: Vec<BTreeSet<LocalId>> = Vec::new();
                for arm in arms {
                    let mut al = live_linear.clone();
                    let mut af = live_affine.clone();
                    let mut ap = live_cage_ptrs.clone();
                    check_stmts(f, records, &arm.body, fn_metas, externs, locks, &mut al, &mut af, &mut ap, diags);
                    if !block_always_terminates(&arm.body) {
                        survivors.push(al);
                        aff_survivors.push(af);
                    }
                }
                let mut dl = live_linear.clone();
                let mut df = live_affine.clone();
                let mut dp = live_cage_ptrs.clone();
                check_stmts(f, records, default, fn_metas, externs, locks, &mut dl, &mut df, &mut dp, diags);
                if !block_always_terminates(default) {
                    survivors.push(dl);
                    aff_survivors.push(df);
                }
                if let Some(first) = survivors.first() {
                    for other in &survivors[1..] {
                        if other != first {
                            diags.push(Diagnostic {
                                code: "LSR1005",
                                severity: Severity::Error,
                                span: *span,
                                message: "linear protocol tokens must be consumed identically across integer `match` arms".into(),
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
            IrStmt::Return { value, span } => {
                if let Some(v) = value {
                    check_expr_reads(f, records, v, locks, live_linear, live_affine, *span, diags);
                    if let PureExpr::Local(lid, _, _) = v {
                        live_linear.remove(lid);
                        live_affine.remove(lid);
                    }
                }
                // ONLY LinearProtocol tokens (and containers holding them!) error if unconsumed at return;
                // pure AffineRaii containers auto-drop via explicit `DropLocal`!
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
                if value.ty().privilege() != Privilege::FirstClass {
                    diags.push(Diagnostic {
                        code: "LSR1001",
                        severity: Severity::Error,
                        span: *span,
                        message: "`give` cannot return a second-class view out of a `with` block (Law 1/2)".into(),
                        hint: Some("Return a scalar, POD record, `Span`, or `Handle[T]`.".into()),
                    });
                }
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
            }
            IrStmt::Fail { value, span } => {
                if f.facets.fail_sum.is_none() {
                    diags.push(Diagnostic {
                        code: "LSR1007",
                        severity: Severity::Error,
                        span: *span,
                        message: "`fail` used in a function without `facets: fail[Err]`".into(),
                        hint: Some("Declare `facets: fail[YourErr]` in the function header.".into()),
                    });
                }
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
                // AffineRaii containers (`Arena`, `Pool`, `Own`) auto-drop cleanly on `fail`!
                // ONLY LinearProtocol tokens (or containers holding them) force explicit cleanup!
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
                if l.ty.ownership_in(records) == OwnershipKind::LinearProtocol {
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
            IrStmt::Break(_) | IrStmt::Continue(_) => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn check_call_args_and_facets(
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
                match f.locals[root.0 as usize].ty.ownership_in(records) {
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

fn check_lock_conflict(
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
                    "aliasing conflict on `{}`: cannot acquire {:?} access while {:?} lock is active (Law 1)",
                    f.locals[candidate.root.0 as usize].name, candidate.kind, ex.kind
                ),
                hint: Some("Close the `with` lock block before mutating/moving the owner, or split disjoint fields.".into()),
            });
            break;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn check_expr_reads(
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

fn expr_root_path(expr: &PureExpr) -> Option<(LocalId, Option<u32>)> {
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

fn block_always_terminates(stmts: &[IrStmt]) -> bool {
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
fn lint_bms_stmts(stmts: &[IrStmt], diags: &mut Vec<Diagnostic>) {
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

fn lint_bms_expr(expr: &PureExpr, diags: &mut Vec<Diagnostic>) {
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
