//! Tier-0 checkers:
//! 1. Laws 1–6 ownership, field-path lexical locks, compositional aggregate linear/affine
//!    transfer tracking, `no_gc` privilege cap.
//! 2. Bradley–Manna–Sipma (VMCAI 2006) `forall` decidability linter with concrete rewrite hints.
//!
//! @ref LLP 0011.000#4-privilege-lattice-ownership-laws-16--flux-mode-refinements — Laws 1-6
//! @ref LLP 0013.002#3-bradley-manna--sipma--whats-decidable-about-arrays-vmcai-2006 — BMS linter
//! @ref LLP 0031.000#summary — Step 16.2 compositional aggregate ownership consolidation

use std::collections::{BTreeMap, BTreeSet};

use laser_syntax::{ParamMode, Span};

use crate::aggregates::TypeDefs;
use crate::ir::*;
use crate::laws_audit::*;
use crate::loan_ends::Groups;
use crate::moves::{check_live, reject, transfer};
use crate::types::*;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub(crate) enum LockKind {
    Shared,
    Exclusive,
}

#[derive(Clone, Copy)]
pub(crate) struct LoanContext<'a> {
    groups: Option<&'a Groups>,
    pub(crate) projections: &'a crate::view_origins::Projections,
    k: bool,
}

// @ref LLP 0049.001#revision — equality must survive intervening arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cut {
    Literal(u32),
    Local(LocalId),
}

impl Cut {
    pub(crate) fn stable(f: &IrFunction, expr: &PureExpr) -> Option<Self> {
        use Ty::Scalar;
        let value = match expr {
            PureExpr::Byte(n, _) => u32::from(*n),
            PureExpr::Int(n, Scalar(ScalarTy::U8), _) => u32::from(u8::try_from(*n).ok()?),
            PureExpr::Int(n, Scalar(ScalarTy::U32), _) => u32::try_from(*n).ok()?,
            PureExpr::Local(id, ty @ Scalar(ScalarTy::U8 | ScalarTy::U32), _) => {
                // K lowering rejects assignment to these bindings and
                // requires a writable local for scalar edit arguments.
                let local = &f.locals[id.0 as usize];
                return (local.ty == *ty
                    && !local.is_mut
                    && !local.is_temp
                    && !local.is_project
                    && local.mode == ParamMode::In)
                    .then_some(Self::Local(*id));
            }
            _ => return None,
        };
        Some(Self::Literal(value))
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Part {
    Whole,
    Field(u32),
    Prefix(Option<Cut>),
    Suffix(Option<Cut>),
}

impl Part {
    // @ref LLP 0049.010.001#revision — positive separation, never
    // inferred from the absence of a conflict between shared loans.
    pub(crate) fn separate(self, other: Self) -> bool {
        use Part::{Prefix, Suffix};
        matches!((self,other), (Prefix(Some(a)),Suffix(Some(b))) | (Suffix(Some(b)),Prefix(Some(a))) if a==b)
    }

    pub(crate) fn opposite(self, other: Self) -> bool {
        use Part::{Prefix, Suffix};
        matches!((self, other), (Prefix(_), Suffix(_)) | (Suffix(_), Prefix(_)))
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ActiveLock {
    pub(crate) root: LocalId,
    /// The local that owns this derived view. A path alone cannot identify
    /// a loan when two readers borrow the same parent.
    pub(crate) view: Option<LocalId>,
    pub(crate) part: Part,
    pub(crate) kind: LockKind,
    pub(crate) span: Span,
}

impl ActiveLock {
    pub(crate) fn conflicts_with(&self, other: &Self) -> bool {
        if self.root != other.root {
            return false;
        }
        // Compare siblings of this immediate parent only. Two unknown
        // cuts never establish disjointness. Ancestors keep their locks.
        if matches!((self.part, other.part), (Part::Field(a), Part::Field(b)) if a != b)
            || (self.view.is_some() && other.view.is_some() && self.part.separate(other.part))
        {
            return false;
        }
        // `(in, in)` shared overlap is allowed; any exclusive participant conflicts.
        self.kind == LockKind::Exclusive || other.kind == LockKind::Exclusive
    }
}

/// Run Tier-0 ownership (Laws 1–6), `no_gc` privilege cap, and BMS `forall` linting over `module`.
/// Raw IR need not retain source statement boundaries. This entry
/// conservatively retains lexical locks. K elaboration uses check_grouped
/// before any rewriting pass, with the original source statement groups.
pub fn check_tier0(module: &mut IrModule) {
    check_grouped(module, &BTreeMap::new(), None);
}

pub(crate) fn check_grouped(
    module: &mut IrModule,
    groups: &BTreeMap<FnId, Groups>,
    k_end: Option<u32>,
) {
    let mut diags = Vec::new();
    check_record_privilege_rules(module, &mut diags);
    crate::row_loans::check(module, &mut diags);
    crate::fixed_fields::check(module, &mut diags);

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

    let mut externs = module.externs.clone();
    externs.extend(
        module
            .imported_fns
            .iter()
            .map(|f| (format!("__modcall_{}", f.name), f.facets)),
    );
    let projections = crate::view_origins::Projections::check(module, &mut diags);
    let defs = module.type_defs();
    for f in &module.functions {
        let k = k_end.is_some_and(|end| f.header_span.start < end);
        let loans = LoanContext { groups: groups.get(&f.id), projections: &projections, k };
        check_fn_laws(f, loans, defs, &fn_metas, &externs, &mut diags);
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
    const STORAGE_HINT: &str = "Keep the storage separate. For a slice, store an offset and length as integers, then check them against the original storage when borrowing again.";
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
                    hint: Some(STORAGE_HINT.into()),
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
                        hint: Some(STORAGE_HINT.into()),
                    });
                }
            }
        }
    }
}

fn check_fn_laws(
    f: &IrFunction,
    loans: LoanContext<'_>,
    defs: TypeDefs<'_>,
    fn_metas: &[(String, FacetSet, Vec<(ParamMode, Ty)>, Ty)],
    externs: &[(String, FacetSet)],
    diags: &mut Vec<Diagnostic>,
) {
    let k = loans.k;
    // Law 1a: returning a View/MutView requires EXACTLY ONE `project` parameter.
    let project_count = f
        .params
        .iter()
        .filter(|pid| f.locals[pid.0 as usize].is_project)
        .count();
    if f.ret_ty.privilege() != Privilege::FirstClass {
        if project_count != 1 {
            // @ref LLP 0043.043.000#explicit-root — keep remedies language-specific.
            let (message, hint) = if k && matches!(f.ret_ty, Ty::Slice { .. }) {
                (format!("K function `{}` needs a source for its borrowed slice", f.name),
                 "For a private helper write `-> Slice[u8] from data` with the input element type, or return integer bounds and use `data.tail(start).take(length)` in the caller. Use a byte literal where it is consumed, or fill a caller-supplied `edit` slice.")
            } else if k {
                (format!("K function `{}` cannot return a borrowed view", f.name),
                 "Keep the storage in the caller and return indices or a copy of the values.")
            } else {
                (format!("function `{}` returns a second-class view without exactly one `project` root parameter (found {project_count}; Law 1a)", f.name),
                 "Mark exactly one `in`/`inout` parameter `project`, or return a value `Span`/`Handle[T]`.")
            };
            diags.push(Diagnostic {
                code: "LSR1002",
                severity: Severity::Error,
                span: f.header_span,
                message,
                hint: Some(hint.into()),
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

    let mut locks: Vec<ActiveLock> = Vec::new();
    let mut live_linear: BTreeSet<LocalId> = BTreeSet::new();
    let mut live_affine: BTreeSet<LocalId> = BTreeSet::new();
    let mut live_cage_ptrs: BTreeSet<LocalId> = BTreeSet::new();

    for &pid in &f.params {
        let l = &f.locals[pid.0 as usize];
        // `out` parameter ownership restriction (`LLP 0017.000 §1.1`):
        // forbid `out` on `AffineRaii`, `LinearProtocol`, and `Sum` (return by value/move instead!).
        if l.mode == ParamMode::Out {
            let bad_out = defs.ownership(l.ty) != OwnershipKind::Copy || matches!(l.ty, Ty::Sum(_));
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
            match defs.ownership(l.ty) {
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
        loans,
        defs,
        &f.body,
        fn_metas,
        externs,
        &mut locks,
        &mut live_linear,
        &mut live_affine,
        &mut live_cage_ptrs,
        None,
        diags,
    );

    if defs.ownership(f.ret_ty) != OwnershipKind::Copy && !block_always_terminates(&f.body) {
        reject(
            diags,
            f.header_span,
            "function can fall through without returning an owner",
        );
    }
    if !live_linear.is_empty() {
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
pub(crate) fn check_stmts(
    f: &IrFunction,
    loans: LoanContext<'_>,
    defs: TypeDefs<'_>,
    stmts: &[IrStmt],
    fn_metas: &[(String, FacetSet, Vec<(ParamMode, Ty)>, Ty)],
    externs: &[(String, FacetSet)],
    locks: &mut Vec<ActiveLock>,
    live_linear: &mut BTreeSet<LocalId>,
    live_affine: &mut BTreeSet<LocalId>,
    live_cage_ptrs: &mut BTreeSet<LocalId>,
    loop_entry: Option<(&BTreeSet<LocalId>, &BTreeSet<LocalId>)>,
    diags: &mut Vec<Diagnostic>,
) {
    let lock_base = locks.len();
    let mut ends = Groups::schedule(loans.groups, loans.projections, &f.locals, stmts);
    for (index, stmt) in stmts.iter().enumerate() {
        // Container use-after-move & non-Copy element check (`ArenaClear`/`ArenaFill` included!).
        match stmt {
            IrStmt::ArenaPush { arena: id, span, .. }
            | IrStmt::ArenaPop { arena: id, span, .. }
            | IrStmt::ArenaClear { arena: id, span }
            | IrStmt::ArenaFill { arena: id, span, .. }
            | IrStmt::ArenaGet { arena: id, span, .. }
            | IrStmt::ArenaSet { arena: id, span, .. }
            | IrStmt::PoolInsert { pool: id, span, .. }
            | IrStmt::PoolGet { pool: id, span, .. }
            | IrStmt::PoolUpdate { pool: id, span, .. }
            | IrStmt::PoolRemove { pool: id, span, .. }
            | IrStmt::PoolIsLive { pool: id, span, .. } => {
                check_live(f, defs, *id, *span, live_linear, live_affine, diags);
                // Current element access copies by value; copying owned elements would leak or
                // duplicate storage because `LaserArena`/`LaserPool` set `drop_fn == NULL`.
                if let Ty::Arena(r) | Ty::Pool(r) = f.locals[id.0 as usize].ty {
                    if defs.record_ownership(r) != OwnershipKind::Copy {
                        reject(
                            diags,
                            *span,
                            "copying container operations cannot transfer owned elements",
                        );
                    }
                }
            }
            _ => {}
        }
        match stmt {
            IrStmt::Let { dst, value, span } => {
                transfer(f, defs, value, locks, live_linear, live_affine, diags);
                if let PureExpr::SliceLen { slice, .. } = value {
                    release_temp_view(f, *slice, locks, lock_base);
                }
                let l = &f.locals[dst.0 as usize];
                // An editable row is a parameter or a direct call temporary.
                if matches!(l.ty, Ty::RowEdit(_)) {
                    reject(diags, *span, "cannot bind a second name for an editable row slice");
                }
                if l.is_mut && matches!(l.ty, Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_)) {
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
                    if matches!(sty, Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_)) {
                        if matches!(sty, Ty::SlabView(_))
                            && !f.locals[src.0 as usize].is_temp
                            && locks.iter().any(|loan| {
                                loan.view == Some(*src)
                                    && matches!(
                                        f.locals[loan.root.0 as usize].ty,
                                        Ty::FixedRows { .. }
                                    )
                            })
                        {
                            reject(
                                diags,
                                *span,
                                "cannot copy a named view of a local record array",
                            );
                        }
                        if matches!(sty, Ty::Slice { writable: true, .. })
                            && !f.locals[src.0 as usize].is_temp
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
                        } else if f.locals[src.0 as usize].is_temp {
                            if let Some(loan) = locks.iter_mut().find(|l| l.view == Some(*src)) {
                                loan.view = Some(*dst);
                            }
                        }
                    }
                }
                match defs.ownership(l.ty) {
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
            IrStmt::SliceTail { dst, slice, off: cut, writable, unchecked, span, .. }
            | IrStmt::SliceTake { dst, slice, len: cut, writable, unchecked, span, .. } => {
                check_expr_reads(f, defs, cut, locks, live_linear, live_affine, *span, diags);
                let part = if loans.k && !*unchecked {
                    let stable = Cut::stable(f, cut);
                    match stmt {
                        IrStmt::SliceTail { .. } => Part::Suffix(stable),
                        _ => Part::Prefix(stable),
                    }
                } else {
                    Part::Whole
                };
                let lock = ActiveLock {
                    view: Some(*dst),
                    root: *slice,
                    part,
                    kind: if *writable {
                        LockKind::Exclusive
                    } else {
                        LockKind::Shared
                    },
                    span: *span,
                };
                check_lock_conflict(f, lock.clone(), locks, diags);
                locks.push(lock);
            }
            // @ref LLP 0041.007#scope — a loan prevents even a move of
            // the inline buffer. Reborrows keep this root lock alive.
            IrStmt::ArenaAsSlice {
                dst,
                arena,
                writable,
                span,
            } => {
                let owner = &f.locals[arena.0 as usize];
                check_live(f, defs, *arena, *span, live_linear, live_affine, diags);
                if owner.is_param || owner.is_temp || (*writable && !owner.is_mut) {
                    diags.push(Diagnostic {
                        code: "LSR1003",
                        severity: Severity::Error,
                        span: *span,
                        message: if *writable {
                            "as_mut_slice requires a local var of type Arena[u8]"
                        } else {
                            "as_slice requires a local owner of type Arena[u8]"
                        }
                        .into(),
                        hint: None,
                    });
                }
                let lock = ActiveLock {
                    view: Some(*dst),
                    root: *arena,
                    part: Part::Whole,
                    kind: if *writable { LockKind::Exclusive } else { LockKind::Shared },
                    span: *span,
                };
                check_lock_conflict(f, lock.clone(), locks, diags);
                locks.push(lock);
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
                    view: Some(*dst),
                    root: *array,
                    part: Part::Whole,
                    kind: if *writable { LockKind::Exclusive } else { LockKind::Shared },
                    span: *span,
                };
                check_lock_conflict(f, lock.clone(), locks, diags);
                locks.push(lock);
            }
            IrStmt::Assign { dst, value, span } => {
                check_expr_reads(f, defs, value, locks, live_linear, live_affine, *span, diags);
                let dl = &f.locals[dst.0 as usize];
                if defs.ownership(dl.ty) != OwnershipKind::Copy
                    || defs.ownership(value.ty()) != OwnershipKind::Copy
                {
                    reject(
                        diags,
                        *span,
                        "cannot overwrite an owned binding, move into a fresh binding",
                    );
                }
                if matches!(dl.ty, Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_)) {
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
                        view: None,
                        root: *dst,
                        part: Part::Whole,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::FieldAssign {
                base,
                record,
                field_idx,
                value,
                span,
                ..
            } => {
                check_live(f, defs, *base, *span, live_linear, live_affine, diags);
                let field_ty = defs.records[record.0 as usize].fields[*field_idx as usize].ty;
                if defs.ownership(field_ty) != OwnershipKind::Copy
                    || defs.ownership(value.ty()) != OwnershipKind::Copy
                {
                    reject(diags, *span, "cannot overwrite an owned field");
                }
                check_expr_reads(f, defs, value, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        view: None,
                        root: *base,
                        part: Part::Field(*field_idx),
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
                check_expr_reads(f, defs, index, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        view: None,
                        root: *slice,
                        part: Part::Whole,
                        kind: LockKind::Shared,
                        span: *span,
                    },
                    locks,
                    diags,
                );
                release_temp_view(f, *slice, locks, lock_base);
            }
            IrStmt::SliceStore {
                slice,
                index,
                value,
                span,
                ..
            } => {
                check_expr_reads(f, defs, index, locks, live_linear, live_affine, *span, diags);
                check_expr_reads(f, defs, value, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        view: None,
                        root: *slice,
                        part: Part::Whole,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
                release_temp_view(f, *slice, locks, lock_base);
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
                check_expr_reads(f, defs, index, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        view: None,
                        root: *slice,
                        part: Part::Whole,
                        kind: LockKind::Shared,
                        span: *span,
                    },
                    locks,
                    diags,
                );
                release_temp_view(f, *slice, locks, lock_base);
            }
            IrStmt::V128Or { lhs, rhs, span, .. } => {
                check_expr_reads(f, defs, lhs, locks, live_linear, live_affine, *span, diags);
                check_expr_reads(f, defs, rhs, locks, live_linear, live_affine, *span, diags);
            }
            IrStmt::V128AllAscii { val, span, .. } => {
                check_expr_reads(f, defs, val, locks, live_linear, live_affine, *span, diags);
            }
            IrStmt::ArenaNew {
                dst,
                budget_bytes: size,
                span,
                ..
            }
            | IrStmt::PoolNew {
                dst,
                cap: size,
                span,
                ..
            } => {
                check_expr_reads(f, defs, size, locks, live_linear, live_affine, *span, diags);
                let ty = f.locals[dst.0 as usize].ty;
                let valid = match stmt {
                    IrStmt::ArenaNew { .. } => {
                        matches!(ty, Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_))
                    }
                    _ => matches!(ty, Ty::Pool(_)),
                };
                if !valid {
                    reject(diags, *span, "allocator requires a matching Arena or Pool type");
                } else if matches!(ty, Ty::Arena(r) | Ty::Pool(r) if defs.record_ownership(r) != OwnershipKind::Copy)
                {
                    // `LaserArena` / `LaserPool` currently emit `drop_fn == NULL`, so constructing
                    // a container of non-`Copy` (`AffineRaii` or `LinearProtocol`) records would
                    // either leak nested storage or be unusable; reject at construction!
                    reject(
                        diags,
                        *span,
                        "Arena/Pool construction currently requires a `Copy` element type",
                    );
                } else if defs.ownership(ty) == OwnershipKind::LinearProtocol {
                    live_linear.insert(*dst);
                } else {
                    live_affine.insert(*dst);
                }
            }
            IrStmt::ArenaPush {
                arena, value, span, ..
            } => {
                check_expr_reads(f, defs, value, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        view: None,
                        root: *arena,
                        part: Part::Whole,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::ArenaPop { arena, span, .. } | IrStmt::ArenaClear { arena, span } => {
                let field = if matches!(stmt, IrStmt::ArenaPop { .. }) { "pop" } else { "clear" };
                let loc = &f.locals[arena.0 as usize];
                if (loc.is_param && loc.mode == ParamMode::In) || (!loc.is_param && !loc.is_mut) {
                    diags.push(Diagnostic {
                        code: "LSR1003",
                        severity: Severity::Error,
                        span: *span,
                        message: format!("cannot `.{field}()` on read-only `Arena` `{}`", loc.name),
                        hint: Some("Declare the arena with `var` or pass it as `inout`.".into()),
                    });
                }
                if defs.ownership(loc.ty) == OwnershipKind::LinearProtocol {
                    diags.push(Diagnostic {
                        code: "LSR1006",
                        severity: Severity::Error,
                        span: *span,
                        message: format!("cannot `.{field}()` linear protocol `Arena` `{}`", loc.name),
                        hint: Some("Linear protocol elements must be explicitly consumed.".into()),
                    });
                }
                check_lock_conflict(
                    f,
                    ActiveLock {
                        view: None,
                        root: *arena,
                        part: Part::Whole,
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
                check_expr_reads(f, defs, count, locks, live_linear, live_affine, *span, diags);
                check_expr_reads(f, defs, value, locks, live_linear, live_affine, *span, diags);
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
                        view: None,
                        root: *arena,
                        part: Part::Whole,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::ArenaGet {
                arena, index, span, ..
            } => {
                check_expr_reads(f, defs, index, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        view: None,
                        root: *arena,
                        part: Part::Whole,
                        kind: LockKind::Shared,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::ArenaSet {
                arena,
                index,
                value,
                span,
                ..
            } => {
                check_expr_reads(f, defs, index, locks, live_linear, live_affine, *span, diags);
                check_expr_reads(f, defs, value, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        view: None,
                        root: *arena,
                        part: Part::Whole,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::PoolInsert {
                pool, value, span, ..
            } => {
                check_expr_reads(f, defs, value, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        view: None,
                        root: *pool,
                        part: Part::Whole,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::PoolGet {
                pool, handle, span, ..
            }
            | IrStmt::PoolIsLive {
                pool, handle, span, ..
            } => {
                check_expr_reads(f, defs, handle, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        view: None,
                        root: *pool,
                        part: Part::Whole,
                        kind: LockKind::Shared,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::PoolUpdate {
                pool,
                handle,
                value,
                span,
            } => {
                check_expr_reads(f, defs, handle, locks, live_linear, live_affine, *span, diags);
                check_expr_reads(f, defs, value, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        view: None,
                        root: *pool,
                        part: Part::Whole,
                        kind: LockKind::Exclusive,
                        span: *span,
                    },
                    locks,
                    diags,
                );
            }
            IrStmt::PoolRemove {
                pool, handle, span, ..
            } => {
                check_expr_reads(f, defs, handle, locks, live_linear, live_affine, *span, diags);
                check_lock_conflict(
                    f,
                    ActiveLock {
                        view: None,
                        root: *pool,
                        part: Part::Whole,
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
                check_expr_reads(f, defs, offset, locks, live_linear, live_affine, *span, diags);
                let _ = cage;
                if matches!(f.locals[dst.0 as usize].ty, Ty::Ptr32(_)) {
                    live_cage_ptrs.insert(*dst);
                }
            }
            IrStmt::CageStoreBarrier {
                offset,
                value,
                span,
                ..
            } => {
                if !f.facets.no_gc {
                    diags.push(Diagnostic {
                        code: "LSR1006",
                        severity: Severity::Error,
                        span: *span,
                        message: "`cage_store_barrier` requires `facets: no_gc` (Law 3)".into(),
                        hint: Some("Confine direct cage stores to `no_gc` scopes.".into()),
                    });
                }
                check_expr_reads(f, defs, offset, locks, live_linear, live_affine, *span, diags);
                check_expr_reads(f, defs, value, locks, live_linear, live_affine, *span, diags);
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
                    defs,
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
                    match defs.ownership(f.locals[d.0 as usize].ty) {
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
                if loans.projections.attach(stmt, locks, diags) || f.locals
                    .get(dst.map(|d| d.0 as usize).unwrap_or(usize::MAX))
                    .map(|l| l.ty.privilege() == Privilege::FirstClass)
                    .unwrap_or(true)
                {
                    release_temp_arg_view_locks(f, args, locks, lock_base);
                }
            }
            IrStmt::BuiltinCall {
                dst,
                name,
                args,
                span,
                ..
            } => {
                crate::moves::check_builtin(f, defs, name, *dst, args, *span, diags);
                let mut bf = externs
                    .iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, facets)| *facets)
                    .unwrap_or_default();
                if matches!(name.as_str(), "eval_turn" | "reclaim" | "lease_arena") {
                    bf.may_gc = true;
                }
                check_call_args_and_facets(
                    f,
                    defs,
                    name,
                    bf,
                    args,
                    name.starts_with("__modcall_") && bf.fail_sum.is_some(),
                    *span,
                    locks,
                    live_linear,
                    live_affine,
                    live_cage_ptrs,
                    diags,
                );
                if let Some(d) = dst {
                    match defs.ownership(f.locals[d.0 as usize].ty) {
                        OwnershipKind::LinearProtocol => {
                            live_linear.insert(*d);
                        }
                        OwnershipKind::AffineRaii => {
                            live_affine.insert(*d);
                        }
                        OwnershipKind::Copy => {}
                    }
                }
                if f.locals
                    .get(dst.map(|d| d.0 as usize).unwrap_or(usize::MAX))
                    .map(|l| l.ty.privilege() == Privilege::FirstClass)
                    .unwrap_or(true)
                {
                    release_temp_arg_view_locks(f, args, locks, lock_base);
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
                if defs.ownership(f.ret_ty) != OwnershipKind::Copy
                    || args
                        .iter()
                        .any(|(_, arg)| defs.ownership(arg.ty()) != OwnershipKind::Copy)
                {
                    reject(
                        diags,
                        *span,
                        "tail calls cannot transfer owned values, use a call and return",
                    );
                }
                let mut tail_cf = cf;
                tail_cf.may_gc = false;
                check_call_args_and_facets(
                    f,
                    defs,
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
            IrStmt::WithLock { .. }
            | IrStmt::If { .. }
            | IrStmt::ForCounted { .. }
            | IrStmt::While { .. }
            | IrStmt::Match { .. }
            | IrStmt::SwitchInt { .. }
            | IrStmt::Return { .. }
            | IrStmt::Give { .. }
            | IrStmt::Fail { .. }
            | IrStmt::DropLocal { .. }
            | IrStmt::Break(_)
            | IrStmt::Continue(_) => {
                crate::laws_ctrl::check_ctrl_stmt(
                    stmt,
                    f,
                    loans,
                    defs,
                    fn_metas,
                    externs,
                    locks,
                    lock_base,
                    live_linear,
                    live_affine,
                    live_cage_ptrs,
                    loop_entry,
                    diags,
                );
            }
        }
        if stmt_terminates(stmt) {
            break;
        }
        ends.release(index + 1, &f.locals, locks, lock_base);
    }
    locks.truncate(lock_base);
}

/// @ref LLP 0041.005#checked-windows — follow the exact chain of unnamed
/// reborrows, stopping at a named binding or a root without a view loan.
pub(crate) fn release_temp_view(f: &IrFunction, view: LocalId, locks: &mut Vec<ActiveLock>, floor: usize) {
    if f.locals[view.0 as usize].is_temp {
        crate::loan_ends::release_chain(&f.locals, locks, floor, view);
    }
}

pub(crate) fn release_temp_arg_view_locks(
    f: &IrFunction,
    args: &[(ParamMode, PureExpr)],
    locks: &mut Vec<ActiveLock>,
    floor: usize,
) {
    for (_, arg) in args {
        if let PureExpr::Local(id, Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_), _) = arg {
            release_temp_view(f, *id, locks, floor);
        }
    }
}
