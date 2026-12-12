//! Tier-0 checkers:
//! 1. Laws 1–6 ownership, field-path lexical locks, linear token consumption, `no_gc` privilege cap.
//! 2. Bradley–Manna–Sipma (VMCAI 2006) `forall` decidability linter with concrete rewrite hints.
//!
//! @ref LLP 0011.000#4-privilege-lattice-ownership-laws-16--flux-mode-refinements — Laws 1-6
//! @ref LLP 0013.002#3-bradley-manna--sipma--whats-decidable-about-arrays-vmcai-2006 — BMS linter

use std::collections::{BTreeMap, BTreeSet};

use laser_syntax::{ParamMode, Span};

use crate::ir::*;
use crate::laws_audit::*;
use crate::types::*;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub(crate) enum LockKind {
    Shared,
    Exclusive,
}

#[derive(Clone, Debug)]
pub(crate) struct ActiveLock {
    pub(crate) root: LocalId,
    pub(crate) field: Option<u32>,
    pub(crate) kind: LockKind,
    pub(crate) span: Span,
}

impl ActiveLock {
    pub(crate) fn conflicts_with(&self, other: &Self) -> bool {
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
    let mut view_parent: BTreeMap<LocalId, LocalId> = BTreeMap::new();
    let mut live_linear: BTreeSet<LocalId> = BTreeSet::new();
    let mut live_affine: BTreeSet<LocalId> = BTreeSet::new();
    let mut live_cage_ptrs: BTreeSet<LocalId> = BTreeSet::new();

    for &pid in &f.params {
        let l = &f.locals[pid.0 as usize];
        // `out` parameter ownership restriction (`LLP 0017.000 §1.1`):
        // forbid `out` on `AffineRaii`, `LinearProtocol`, and `Sum` (return by value/move instead!).
        if l.mode == ParamMode::Out {
            let bad_out = l.ty.ownership_in(records) != OwnershipKind::Copy
                || matches!(l.ty, Ty::Sum(_));
            if bad_out {
                diags.push(Diagnostic {
                    code: "LSR1011",
                    severity: Severity::Error,
                    span: l.span,
                    message: format!(
                        "`out` parameter `{}` cannot have owned container, linear, or `sum` type",
                        l.name
                    ),
                    hint: Some("Return owned containers (`Arena`/`Pool`) and `sum` types by value instead of `out`.".into()),
                });
            }
        }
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
        &mut view_parent,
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
    view_parent: &mut BTreeMap<LocalId, LocalId>,
    live_linear: &mut BTreeSet<LocalId>,
    live_affine: &mut BTreeSet<LocalId>,
    live_cage_ptrs: &mut BTreeSet<LocalId>,
    diags: &mut Vec<Diagnostic>,
) {
    let lock_base = locks.len();
    for stmt in stmts {
        match stmt {
            IrStmt::Let { dst, value, span } => {
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
                let l = &f.locals[dst.0 as usize];
                // Disallow `var` mutable bindings of derived lexical views (`LLP 0017.000 §1.2`)
                // and disallow copying an exclusive `MutSlice` local (`let m2 = m`).
                if l.is_mut && matches!(l.ty, Ty::Slice { .. } | Ty::SlabView(_)) {
                    diags.push(Diagnostic {
                        code: "LSR1013",
                        severity: Severity::Error,
                        span: *span,
                        message: format!(
                            "derived slice/view `{}` must be a non-rebindable `let` binding (not `var`)",
                            l.name
                        ),
                        hint: Some("Use `let` so the view cannot escape an inner stack scope.".into()),
                    });
                }
                if let PureExpr::Local(src, sty, _) = value {
                    if matches!(sty, Ty::Slice { .. } | Ty::SlabView(_)) {
                        if matches!(sty, Ty::Slice { writable: true, .. })
                            && !f.locals[src.0 as usize].name.starts_with("__t")
                        {
                            diags.push(Diagnostic {
                                code: "LSR1003",
                                severity: Severity::Error,
                                span: *span,
                                message: format!(
                                    "cannot alias exclusive `MutSlice` `{}` into `{}` (Law 1)",
                                    f.locals[src.0 as usize].name, l.name
                                ),
                                hint: Some("Derive a lexically scoped child view with `.tail_mut()` / `.take_mut()`.".into()),
                            });
                        } else if f.locals[src.0 as usize].name.starts_with("__t") {
                            // Transfer ownership of the derived temp's parent relationship to `dst`.
                            if let Some(p) = view_parent.get(src).copied() {
                                view_parent.insert(*dst, p);
                            }
                        } else {
                            // Read-only `let s2 = s` inherits the lock root of `s`.
                            let root = view_parent.get(src).copied().unwrap_or(*src);
                            view_parent.insert(*dst, root);
                        }
                    }
                }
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
            IrStmt::SliceTail {
                dst,
                slice,
                off,
                writable,
                span,
                ..
            } => {
                check_expr_reads(f, records, off, locks, live_linear, live_affine, *span, diags);
                let lock = ActiveLock {
                    root: *slice,
                    field: None,
                    kind: if *writable { LockKind::Exclusive } else { LockKind::Shared },
                    span: *span,
                };
                check_lock_conflict(f, lock.clone(), locks, diags);
                locks.push(lock);
                view_parent.insert(*dst, *slice);
            }
            IrStmt::SliceTake {
                dst,
                slice,
                len,
                writable,
                span,
                ..
            } => {
                check_expr_reads(f, records, len, locks, live_linear, live_affine, *span, diags);
                let lock = ActiveLock {
                    root: *slice,
                    field: None,
                    kind: if *writable { LockKind::Exclusive } else { LockKind::Shared },
                    span: *span,
                };
                check_lock_conflict(f, lock.clone(), locks, diags);
                locks.push(lock);
                view_parent.insert(*dst, *slice);
            }
            IrStmt::FixedAsSlice {
                dst,
                array,
                writable,
                span,
                ..
            } => {
                let al = &f.locals[array.0 as usize];
                if *writable && al.is_param && al.mode == ParamMode::In {
                    diags.push(Diagnostic {
                        code: "LSR1003",
                        severity: Severity::Error,
                        span: *span,
                        message: format!(
                            "cannot take `.as_mut_slice()` from read-only `in` parameter `{}` (Law 1)",
                            al.name
                        ),
                        hint: Some("Use `.as_slice()` for read-only access or declare the parameter `inout`.".into()),
                    });
                } else if *writable && !al.is_param && !al.is_mut {
                    diags.push(Diagnostic {
                        code: "LSR1003",
                        severity: Severity::Error,
                        span: *span,
                        message: format!(
                            "cannot take `.as_mut_slice()` from immutable `let` array `{}` (Law 1)",
                            al.name
                        ),
                        hint: Some("Declare the array `var` or use `.as_slice()`.".into()),
                    });
                }
                let lock = ActiveLock {
                    root: *array,
                    field: None,
                    kind: if *writable { LockKind::Exclusive } else { LockKind::Shared },
                    span: *span,
                };
                check_lock_conflict(f, lock.clone(), locks, diags);
                locks.push(lock);
                view_parent.insert(*dst, *array);
            }
            IrStmt::Assign { dst, value, span } => {
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
                let dl = &f.locals[dst.0 as usize];
                if matches!(dl.ty, Ty::Slice { .. } | Ty::SlabView(_)) {
                    diags.push(Diagnostic {
                        code: if dl.is_param { "LSR1010" } else { "LSR1013" },
                        severity: Severity::Error,
                        span: *span,
                        message: format!(
                            "cannot rebind slice/view `{}` (prevents stack-view escape, LLP 0017.000 §1.1–1.2)",
                            dl.name
                        ),
                        hint: Some("Bind a fresh `let` view inside the owning scope instead.".into()),
                    });
                }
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
            IrStmt::ArenaClear { arena, span } => {
                let loc = &f.locals[arena.0 as usize];
                if (loc.is_param && loc.mode == ParamMode::In) || (!loc.is_param && !loc.is_mut) {
                    diags.push(Diagnostic {
                        code: "LSR1003",
                        severity: Severity::Error,
                        span: *span,
                        message: format!("cannot `.clear()` on read-only `Arena` `{}`", loc.name),
                        hint: Some("Declare the arena with `var` or pass it as `inout`.".into()),
                    });
                }
                if loc.ty.ownership_in(records) == OwnershipKind::LinearProtocol {
                    diags.push(Diagnostic {
                        code: "LSR1006",
                        severity: Severity::Error,
                        span: *span,
                        message: format!("cannot `.clear()` linear protocol `Arena` `{}`", loc.name),
                        hint: Some("Linear protocol elements must be explicitly consumed.".into()),
                    });
                }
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
            IrStmt::ArenaFill {
                arena,
                count,
                value,
                span,
                ..
            } => {
                check_expr_reads(f, records, count, locks, live_linear, live_affine, *span, diags);
                check_expr_reads(f, records, value, locks, live_linear, live_affine, *span, diags);
                let loc = &f.locals[arena.0 as usize];
                if (loc.is_param && loc.mode == ParamMode::In) || (!loc.is_param && !loc.is_mut) {
                    diags.push(Diagnostic {
                        code: "LSR1003",
                        severity: Severity::Error,
                        span: *span,
                        message: format!("cannot `.fill(...)` on read-only `Arena` `{}`", loc.name),
                        hint: Some("Declare the arena with `var` or pass it as `inout`.".into()),
                    });
                }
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
                // Call-scoped temporary view cleanup (`LLP 0017.001` friction fix):
                // if a call returns a `FirstClass` value (not a view!), any unnamed `__t*` temp view
                // derived solely to pass as an argument dies at call return — release its lock now!
                if f.locals.get(dst.map(|d| d.0 as usize).unwrap_or(usize::MAX))
                    .map(|l| l.ty.privilege() == Privilege::FirstClass)
                    .unwrap_or(true)
                {
                    release_temp_arg_view_locks(f, args, locks, view_parent);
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
                if f.locals.get(dst.map(|d| d.0 as usize).unwrap_or(usize::MAX))
                    .map(|l| l.ty.privilege() == Privilege::FirstClass)
                    .unwrap_or(true)
                {
                    release_temp_arg_view_locks(f, args, locks, view_parent);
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
                        view_parent,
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
                    view_parent,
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
                check_stmts(f, records, then_body, fn_metas, externs, locks, view_parent, &mut lin_then, &mut aff_then, &mut ptr_then, diags);
                check_stmts(f, records, else_body, fn_metas, externs, locks, view_parent, &mut lin_else, &mut aff_else, &mut ptr_else, diags);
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
                check_stmts(f, records, body, fn_metas, externs, locks, view_parent, live_linear, live_affine, live_cage_ptrs, diags);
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
                check_stmts(f, records, body, fn_metas, externs, locks, view_parent, live_linear, live_affine, live_cage_ptrs, diags);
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
                    check_stmts(f, records, &arm.body, fn_metas, externs, locks, view_parent, &mut al, &mut af, &mut ap, diags);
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
                    check_stmts(f, records, &arm.body, fn_metas, externs, locks, view_parent, &mut al, &mut af, &mut ap, diags);
                    if !block_always_terminates(&arm.body) {
                        survivors.push(al);
                        aff_survivors.push(af);
                    }
                }
                let mut dl = live_linear.clone();
                let mut df = live_affine.clone();
                let mut dp = live_cage_ptrs.clone();
                check_stmts(f, records, default, fn_metas, externs, locks, view_parent, &mut dl, &mut df, &mut dp, diags);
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
    // Release lexical view locks acquired inside this block (`LLP 0017.000 §1.2`).
    locks.truncate(lock_base);
}

/// Pop locks owned solely by unnamed `__t*` temporary slice views passed directly into a
/// first-class-returning call (e.g. `validate(arr.as_slice())`), since the temp cannot be
/// referenced again after the call completes (`LLP 0017.001`).
fn release_temp_arg_view_locks(
    f: &IrFunction,
    args: &[(ParamMode, PureExpr)],
    locks: &mut Vec<ActiveLock>,
    view_parent: &mut BTreeMap<LocalId, LocalId>,
) {
    for (_, arg) in args {
        if let PureExpr::Local(lid, ty, _) = arg {
            if matches!(ty, Ty::Slice { .. } | Ty::SlabView(_))
                && f.locals[lid.0 as usize].name.starts_with("__t")
            {
                let mut cur = *lid;
                while let Some(parent) = view_parent.remove(&cur) {
                    if let Some(pos) = locks.iter().rposition(|l| l.root == parent) {
                        locks.remove(pos);
                    }
                    if f.locals[parent.0 as usize].name.starts_with("__t") {
                        cur = parent;
                    } else {
                        break;
                    }
                }
            }
        }
    }
}
