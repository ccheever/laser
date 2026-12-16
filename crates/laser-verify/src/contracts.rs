//! Step 4.0 Contract Substitution, Exhaustive Post-Verify IR Trap Audit, and Clause Verdict Helpers
//! (`LLP 0018.000 §1.1`).
//!
//! Split out of `verify_t1.rs` to stay cleanly under the 1,500-LOC file cap.
//!
//! @ref LLP 0018.000#11-step-40--closing-both-verifier-bug-classes--compiler-seams-structurally — exhaustive trap audit & contracts

use laser_ir::*;
use laser_syntax::{BinOp, Span, UnaryOp};

/// Explicit per-clause verification verdict (`LLP 0018.000 §1.1` — never silently mark unproved
/// or unsupported clauses as `PROVED`!).
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ClauseVerdict {
    Proved,
    Unproved,
    Unsupported,
}

/// Substitute callee parameter `LocalId`s (`callee_params[i]`) inside a contract expression `expr`
/// with the caller's actual argument expressions `actual_args[i]`. Returns `None` if an expression
/// form cannot be safely substituted (e.g. `SliceLen` on a non-local expression without a binding).
pub(crate) fn subst_contract_args(
    expr: &PureExpr,
    callee_params: &[LocalId],
    actual_args: &[(laser_syntax::ParamMode, PureExpr)],
) -> Option<PureExpr> {
    let find_param = |lid: LocalId| -> Option<&PureExpr> {
        callee_params
            .iter()
            .position(|&p| p == lid)
            .and_then(|idx| actual_args.get(idx))
            .map(|(_, a)| a)
    };
    match expr {
        PureExpr::Int(n, t, s) => Some(PureExpr::Int(*n, *t, *s)),
        PureExpr::Float(v, t, s) => Some(PureExpr::Float(*v, *t, *s)),
        PureExpr::Bool(b, s) => Some(PureExpr::Bool(*b, *s)),
        PureExpr::Byte(b, s) => Some(PureExpr::Byte(*b, *s)),
        PureExpr::ByteStr(bs, s) => Some(PureExpr::ByteStr(bs.clone(), *s)),
        PureExpr::RomRef {
            defining_mod,
            name,
            len,
            is_extern,
            span,
        } => Some(PureExpr::RomRef {
            defining_mod: defining_mod.clone(),
            name: name.clone(),
            len: *len,
            is_extern: *is_extern,
            span: *span,
        }),
        PureExpr::Local(lid, _, _) => find_param(*lid).cloned(),
        PureExpr::SliceLen { slice, span } => match find_param(*slice)? {
            PureExpr::Local(alid, _, _) => Some(PureExpr::SliceLen {
                slice: *alid,
                span: *span,
            }),
            PureExpr::ByteStr(bs, s) => Some(PureExpr::Int(
                bs.len() as i128,
                Ty::Scalar(ScalarTy::U32),
                *s,
            )),
            PureExpr::RomRef { len, span: s, .. } => Some(PureExpr::Int(
                *len as i128,
                Ty::Scalar(ScalarTy::U32),
                *s,
            )),
            _ => None,
        },
        PureExpr::ContainerLen { container, span } => match find_param(*container)? {
            PureExpr::Local(alid, _, _) => Some(PureExpr::ContainerLen {
                container: *alid,
                span: *span,
            }),
            _ => None,
        },
        PureExpr::FieldGet {
            base,
            record,
            field_idx,
            ty,
            span,
        } => Some(PureExpr::FieldGet {
            base: Box::new(subst_contract_args(base, callee_params, actual_args)?),
            record: *record,
            field_idx: *field_idx,
            ty: *ty,
            span: *span,
        }),
        PureExpr::Cast {
            expr: inner,
            to,
            sign_ext_bits,
            span,
        } => Some(PureExpr::Cast {
            expr: Box::new(subst_contract_args(inner, callee_params, actual_args)?),
            to: *to,
            sign_ext_bits: *sign_ext_bits,
            span: *span,
        }),
        PureExpr::Unary {
            op,
            expr: inner,
            ty,
            unchecked,
            site_id,
            span,
        } => Some(PureExpr::Unary {
            op: *op,
            expr: Box::new(subst_contract_args(inner, callee_params, actual_args)?),
            ty: *ty,
            unchecked: *unchecked,
            site_id: *site_id,
            span: *span,
        }),
        PureExpr::Binary {
            op,
            lhs,
            rhs,
            ty,
            unchecked,
            site_id,
            span,
        } => Some(PureExpr::Binary {
            op: *op,
            lhs: Box::new(subst_contract_args(lhs, callee_params, actual_args)?),
            rhs: Box::new(subst_contract_args(rhs, callee_params, actual_args)?),
            ty: *ty,
            unchecked: *unchecked,
            site_id: *site_id,
            span: *span,
        }),
        PureExpr::ResultVal(t, s) => Some(PureExpr::ResultVal(*t, *s)),
        PureExpr::RecordLit { .. }
        | PureExpr::SumLit { .. }
        | PureExpr::WhenIs { .. }
        | PureExpr::Forall { .. }
        | PureExpr::FixedZero { .. }
        | PureExpr::Hole { .. }
        | PureExpr::ErrorWrap { .. } => None,
    }
}

/// Return `true` iff `expr` is within the supported linear/octagonal (or `WhenIs` sum-unfolding) contract fragment.
pub(crate) fn is_octagonal_contract_expr(expr: &PureExpr) -> bool {
    match expr {
        PureExpr::Bool(_, _)
        | PureExpr::Int(_, _, _)
        | PureExpr::Byte(_, _)
        | PureExpr::Local(_, _, _)
        | PureExpr::SliceLen { .. }
        | PureExpr::ContainerLen { .. }
        | PureExpr::ResultVal(_, _) => true,
        PureExpr::FieldGet { base, .. } => is_octagonal_contract_expr(base),
        PureExpr::WhenIs { scrutinee, body, .. } => {
            matches!(scrutinee.as_ref(), PureExpr::ResultVal(_, _))
                && is_octagonal_contract_expr(body)
        }
        PureExpr::Unary {
            op: UnaryOp::Not,
            expr: inner,
            ..
        } => is_octagonal_contract_expr(inner),
        PureExpr::Binary { op, lhs, rhs, .. } => {
            matches!(
                op,
                BinOp::And
                    | BinOp::Or
                    | BinOp::Eq
                    | BinOp::Ne
                    | BinOp::Lt
                    | BinOp::Le
                    | BinOp::Gt
                    | BinOp::Ge
                    | BinOp::Add
                    | BinOp::Sub
                    | BinOp::WrapAdd
                    | BinOp::WrapSub
            ) && is_octagonal_contract_expr(lhs)
                && is_octagonal_contract_expr(rhs)
        }
        PureExpr::Float(_, _, _)
        | PureExpr::ByteStr(_, _)
        | PureExpr::RomRef { .. }
        | PureExpr::Cast { .. }
        | PureExpr::Unary { .. }
        | PureExpr::RecordLit { .. }
        | PureExpr::SumLit { .. }
        | PureExpr::Forall { .. }
        | PureExpr::FixedZero { .. }
        | PureExpr::Hole { .. }
        | PureExpr::ErrorWrap { .. } => false,
    }
}

/// Unfold `PureExpr::WhenIs` (`when result is Sum.Variant(b) => body`) against a returned `value`
/// and known local record bindings (`record_defs`: `LocalId -> PureExpr::RecordLit`).
/// Returns `Some(None)` if the returned value is a DIFFERENT variant (vacuously satisfied!),
/// `Some(Some(unfolded_expr))` if the variant matches and all field accesses unfold cleanly,
/// or `None` if the returned value cannot be structurally matched (fail closed!).
pub(crate) fn unfold_when_is_for_return(
    ens: &PureExpr,
    ret_val: Option<&PureExpr>,
    record_defs: &std::collections::BTreeMap<LocalId, std::rc::Rc<PureExpr>>,
) -> Option<Option<PureExpr>> {
    let PureExpr::WhenIs {
        scrutinee,
        sum,
        variant,
        bindings,
        body,
        ..
    } = ens
    else {
        return None;
    };
    if !matches!(scrutinee.as_ref(), PureExpr::ResultVal(_, _)) {
        return None;
    }
    let rv = ret_val?;
    let resolved = match rv {
        PureExpr::Local(lid, _, _) => record_defs.get(lid)?.as_ref(),
        other => other,
    };
    let PureExpr::SumLit {
        sum: rsum,
        variant: rvar,
        fields: rfields,
        ..
    } = resolved
    else {
        return None;
    };
    if *rsum != *sum {
        return None;
    }
    if *rvar != *variant {
        // Returning a different variant satisfies `when result is V => P` vacuously!
        return Some(None);
    }
    if bindings.len() != rfields.len() {
        return None;
    }
    let mut env: std::collections::BTreeMap<LocalId, PureExpr> =
        record_defs.iter().map(|(&k, v)| (k, (**v).clone())).collect();
    for ((id, _), field) in bindings.iter().zip(rfields) {
        env.insert(*id, field.clone());
    }
    subst_record_fields(body, &env).map(Some)
}

fn subst_record_fields(
    expr: &PureExpr,
    env: &std::collections::BTreeMap<LocalId, PureExpr>,
) -> Option<PureExpr> {
    match expr {
        PureExpr::Local(lid, _, _) => {
            if let Some(sub) = env.get(lid) {
                return subst_record_fields(sub, env);
            }
            Some(expr.clone())
        }
        PureExpr::FieldGet { base, field_idx, .. } => {
            let b_sub = subst_record_fields(base, env)?;
            if let PureExpr::RecordLit { fields, .. } = b_sub {
                let f = fields.get(*field_idx as usize)?;
                subst_record_fields(f, env)
            } else {
                None
            }
        }
        PureExpr::RecordLit { record, fields, span } => {
            let mut nf = Vec::with_capacity(fields.len());
            for fe in fields {
                nf.push(subst_record_fields(fe, env)?);
            }
            Some(PureExpr::RecordLit { record: *record, fields: nf, span: *span })
        }
        PureExpr::Binary { op, lhs, rhs, ty, unchecked, site_id, span } => Some(PureExpr::Binary {
            op: *op,
            lhs: Box::new(subst_record_fields(lhs, env)?),
            rhs: Box::new(subst_record_fields(rhs, env)?),
            ty: *ty,
            unchecked: *unchecked,
            site_id: *site_id,
            span: *span,
        }),
        PureExpr::Unary { op, expr: inner, ty, unchecked, site_id, span } => Some(PureExpr::Unary {
            op: *op,
            expr: Box::new(subst_record_fields(inner, env)?),
            ty: *ty,
            unchecked: *unchecked,
            site_id: *site_id,
            span: *span,
        }),
        PureExpr::Int(_, _, _)
        | PureExpr::Byte(_, _)
        | PureExpr::Bool(_, _)
        | PureExpr::SliceLen { .. }
        | PureExpr::ContainerLen { .. }
        | PureExpr::ResultVal(_, _) => Some(expr.clone()),
        _ => None,
    }
}

/// Exhaustive post-verify IR scan computing exact local effects & remaining trap sites
/// (`LLP 0018.000 §1.1`: zero `_ => {}` wildcard arms so any new IR variant forces a decision!).
pub struct IrEffectSummary {
    pub local_calls: Vec<FnId>,
    pub imp_calls: Vec<String>,
    pub has_alloc: bool,
    pub allocation: Option<(Span, &'static str)>,
    pub may_release: bool,
    pub opaque_call: bool,
    pub import_sites: Vec<Span>,
    pub has_unchecked_trap_site: bool,
}

pub fn scan_fn_effects_exhaustive(f: &IrFunction, module: &IrModule) -> IrEffectSummary {
    visit_fn_effects(f, module, &mut |_, _| {})
}

// @ref LLP 0043.044.000#source-of-each-finding — use the same exhaustive
// scan for the first witness and every additional direct memory effect.
#[derive(Clone, Copy, Debug)]
pub enum MemoryEffect<'a> {
    Call(FnId),
    Import(&'a str),
    Allocate(&'static str),
    Grow(&'static str),
    Release(&'static str),
    Opaque(&'static str),
}

pub fn visit_fn_effects(
    f: &IrFunction,
    module: &IrModule,
    visit: &mut impl FnMut(Span, MemoryEffect<'_>),
) -> IrEffectSummary {
    let mut sum = IrEffectSummary {
        local_calls: Vec::new(),
        imp_calls: Vec::new(),
        has_alloc: false,
        allocation: None,
        may_release: false,
        opaque_call: false,
        import_sites: Vec::new(),
        has_unchecked_trap_site: false,
    };
    scan_stmts_exhaustive(&f.body, module, &mut sum, visit);
    sum.has_alloc = sum.allocation.is_some();
    sum
}

/// Evaluate obligation-specific `certify:` claims (`no_alloc`, `bounds_eliminated`, `no_trap`)
/// directly on a post-Lean-masked `IrModule` (`LLP 0019.000 §1.2`).
/// Never hardcodes `certify_ok = true` — inspects EVERY remaining `unchecked == false` trap site,
/// allocation statement, and transitive local/imported callee effect!
pub fn evaluate_post_mask_certify(module: &IrModule, mask: &crate::lean_mask::LeanCheckMask) -> bool {
    failed_claims(module, mask).is_empty()
}

// @ref LLP 0037.001#revised-trial — one verdict for the CLI, cache and
// boolean callers. Source coordinates belong to the caller, outside the IR.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CertificationFailure {
    Claim { id: u32, function: String, claim: &'static str },
    Cutpoint(u32),
    Incomplete,
}

impl CertificationFailure {
    pub fn message(&self) -> String {
        match self {
            Self::Claim { function, claim, .. } => format!("{function} failed certify {claim}"),
            Self::Cutpoint(id) => format!("function {id} failed Lean cutpoint check"),
            Self::Incomplete => "incomplete Lean verdict".into(),
        }
    }
}

// Usually dense. Require the identity even on that fast path.
fn function_position(m: &IrModule, id: FnId) -> Option<usize> {
    let i = id.0 as usize;
    if m.functions.get(i).is_some_and(|f| f.id == id) {
        Some(i)
    } else {
        m.functions.iter().position(|f| f.id == id)
    }
}

fn failed_claims(module: &IrModule, mask: &crate::LeanCheckMask) -> Vec<CertificationFailure> {
    let n = module.functions.len();
    let mut trans_no_trap = Vec::with_capacity(n);
    let mut trans_no_alloc = Vec::with_capacity(n);
    let mut fn_local_bounds_ok = Vec::with_capacity(n);
    let mut local_calls = Vec::with_capacity(n);
    let mut imp_calls = Vec::with_capacity(n);

    for f in &module.functions {
        let eff = scan_fn_effects_exhaustive(f, module);
        let cut_ok = mask
            .fn_masks
            .iter()
            .find(|fm| fm.fn_id == f.id.0)
            .is_some_and(|fm| fm.cutpoints_ok);
        let has_bounds_trap = has_remaining_bounds_check(&f.body);
        trans_no_trap.push(cut_ok && !eff.has_unchecked_trap_site);
        trans_no_alloc.push(!eff.has_alloc);
        fn_local_bounds_ok.push(cut_ok && !has_bounds_trap);
        let Some(callees) = eff.local_calls.into_iter()
            .map(|id| function_position(module, id)).collect::<Option<Vec<_>>>() else {
            return vec![CertificationFailure::Incomplete];
        };
        local_calls.push(callees);
        imp_calls.push(eff.imp_calls);
    }

    let imported_map: std::collections::BTreeMap<&str, CertifySet> = module
        .imported_fns
        .iter()
        .map(|im| (im.name.as_str(), im.certify))
        .collect();
    for i in 0..n {
        for imp_name in &imp_calls[i] {
            let imp_cert = imported_map.get(imp_name.as_str()).copied().unwrap_or_default();
            if !imp_cert.no_trap {
                trans_no_trap[i] = false;
            }
            if !imp_cert.no_alloc {
                trans_no_alloc[i] = false;
            }
        }
    }
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..n {
            for &ci in &local_calls[i] {
                if trans_no_trap[i] && !trans_no_trap[ci] {
                    trans_no_trap[i] = false;
                    changed = true;
                }
                if trans_no_alloc[i] && !trans_no_alloc[ci] {
                    trans_no_alloc[i] = false;
                    changed = true;
                }
            }
        }
    }
    let mut errors = Vec::new();
    for (i, f) in module.functions.iter().enumerate() {
        let c = f.certify;
        for (name, failed) in [
            ("no_alloc", c.no_alloc && !trans_no_alloc[i]),
            ("bounds_eliminated", c.bounds_eliminated && !fn_local_bounds_ok[i]),
            ("no_trap", c.no_trap && !trans_no_trap[i]),
        ] {
            if failed {
                errors.push(CertificationFailure::Claim {
                    id: f.id.0, function: f.name.clone(), claim: name,
                });
            }
        }
    }
    errors
}

/// Report exactly the obligations that failed on the IR being emitted.
/// Call after apply_lean_mask_fail_closed has checked function and site identity.
pub fn strict_failures(module: &IrModule, mask: &crate::LeanCheckMask) -> Vec<CertificationFailure> {
    let mut errors = failed_claims(module, mask);
    if mask.fn_masks.len() != module.functions.len() {
        errors.push(CertificationFailure::Incomplete);
    }
    for fm in &mask.fn_masks {
        if !fm.cutpoints_ok {
            errors.push(CertificationFailure::Cutpoint(fm.fn_id));
        }
    }
    errors
}

pub fn strict_certification_errors(module: &IrModule, mask: &crate::LeanCheckMask) -> Vec<String> {
    strict_failures(module, mask).iter().map(CertificationFailure::message).collect()
}

/// Phase 19 requires every declared obligation and every function's cutpoints.
pub fn evaluate_post_mask_certify_strict(module: &IrModule, mask: &crate::LeanCheckMask) -> bool {
    strict_failures(module, mask).is_empty()
}

fn has_remaining_bounds_check(stmts: &[IrStmt]) -> bool {
    for s in stmts {
        match s {
            IrStmt::SliceLoad { unchecked, .. }
            | IrStmt::SliceStore { unchecked, .. }
            | IrStmt::SliceEqAt { unchecked, .. }
            | IrStmt::SliceReadLe { unchecked, .. }
            | IrStmt::V128LoadU { unchecked, .. }
            | IrStmt::SliceTail { unchecked, .. }
            | IrStmt::SliceTake { unchecked, .. }
            | IrStmt::ArenaGet { unchecked, .. }
            | IrStmt::ArenaSet { unchecked, .. }
            | IrStmt::CageLoad { unchecked, .. }
            | IrStmt::CageStoreBarrier { unchecked, .. } => {
                if !*unchecked {
                    return true;
                }
            }
            IrStmt::If { then_body, else_body, .. } => {
                if has_remaining_bounds_check(then_body) || has_remaining_bounds_check(else_body) {
                    return true;
                }
            }
            IrStmt::ForCounted { body, .. } | IrStmt::While { body, .. } => {
                if has_remaining_bounds_check(body) {
                    return true;
                }
            }
            IrStmt::WithLock { init_call, body, .. } => {
                if let Some(ic) = init_call {
                    if has_remaining_bounds_check(std::slice::from_ref(ic.as_ref())) {
                        return true;
                    }
                }
                if has_remaining_bounds_check(body) {
                    return true;
                }
            }
            IrStmt::Match { arms, .. } => {
                if arms.iter().any(|a| has_remaining_bounds_check(&a.body)) {
                    return true;
                }
            }
            IrStmt::SwitchInt { arms, default, .. } => {
                if arms.iter().any(|a| has_remaining_bounds_check(&a.body))
                    || has_remaining_bounds_check(default)
                {
                    return true;
                }
            }
            IrStmt::Let { .. }
            | IrStmt::Assign { .. }
            | IrStmt::FieldAssign { .. }
            | IrStmt::ArenaAsSlice { .. }
            | IrStmt::FixedAsSlice { .. }
            | IrStmt::V128Or { .. }
            | IrStmt::V128AllAscii { .. }
            | IrStmt::ArenaNew { .. }
            | IrStmt::ArenaPush { .. }
            | IrStmt::ArenaPop { .. }
            | IrStmt::ArenaClear { .. }
            | IrStmt::ArenaFill { .. }
            | IrStmt::PoolNew { .. }
            | IrStmt::PoolInsert { .. }
            | IrStmt::PoolGet { .. }
            | IrStmt::PoolUpdate { .. }
            | IrStmt::PoolRemove { .. }
            | IrStmt::PoolIsLive { .. }
            | IrStmt::Call { .. }
            | IrStmt::BuiltinCall { .. }
            | IrStmt::Tailcall { .. }
            | IrStmt::Return { .. }
            | IrStmt::Give { .. }
            | IrStmt::Fail { .. }
            | IrStmt::DropLocal { .. }
            | IrStmt::Break(_)
            | IrStmt::Continue(_) => {}
        }
    }
    false
}

fn scan_pure_traps_exhaustive(expr: &PureExpr, sum: &mut IrEffectSummary) {
    match expr {
        PureExpr::Int(_, _, _)
        | PureExpr::Float(_, _, _)
        | PureExpr::Bool(_, _)
        | PureExpr::Byte(_, _)
        | PureExpr::ByteStr(_, _)
        | PureExpr::RomRef { .. }
        | PureExpr::Local(_, _, _)
        | PureExpr::SliceLen { .. }
        | PureExpr::ContainerLen { .. }
        | PureExpr::FixedZero { .. }
        | PureExpr::ResultVal(_, _) => {}
        PureExpr::FieldGet { base, .. } => scan_pure_traps_exhaustive(base, sum),
        PureExpr::Cast { expr: inner, .. } => scan_pure_traps_exhaustive(inner, sum),
        PureExpr::Unary {
            op,
            expr: inner,
            ty,
            unchecked,
            ..
        } => {
            scan_pure_traps_exhaustive(inner, sum);
            if *op == UnaryOp::Neg
                && matches!(ty, Ty::Scalar(ScalarTy::I32 | ScalarTy::I64))
                && !*unchecked
            {
                sum.has_unchecked_trap_site = true;
            }
        }
        PureExpr::Binary {
            op,
            lhs,
            rhs,
            ty,
            unchecked,
            ..
        } => {
            scan_pure_traps_exhaustive(lhs, sum);
            scan_pure_traps_exhaustive(rhs, sum);
            if matches!(
                op,
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem
            ) && ty.is_int()
                && !*unchecked
            {
                sum.has_unchecked_trap_site = true;
            }
        }
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
            for fe in fields {
                scan_pure_traps_exhaustive(fe, sum);
            }
        }
        PureExpr::WhenIs {
            scrutinee, body, ..
        } => {
            scan_pure_traps_exhaustive(scrutinee, sum);
            scan_pure_traps_exhaustive(body, sum);
        }
        PureExpr::Forall { guard, body, .. } => {
            scan_pure_traps_exhaustive(guard, sum);
            scan_pure_traps_exhaustive(body, sum);
        }
        PureExpr::Hole { .. } | PureExpr::ErrorWrap { .. } => {
            sum.has_unchecked_trap_site = true;
        }
    }
}

fn scan_stmts_exhaustive(
    stmts: &[IrStmt],
    module: &IrModule,
    sum: &mut IrEffectSummary,
    visit: &mut impl FnMut(Span, MemoryEffect<'_>),
) {
    for s in stmts {
        match s {
            IrStmt::Let { value, .. }
            | IrStmt::Assign { value, .. }
            | IrStmt::FieldAssign { value, .. }
            | IrStmt::Give { value, .. }
            | IrStmt::Fail { value, .. } => scan_pure_traps_exhaustive(value, sum),
            IrStmt::Return { value, .. } => {
                if let Some(v) = value {
                    scan_pure_traps_exhaustive(v, sum);
                }
            }
            IrStmt::SliceLoad {
                index, unchecked, ..
            }
            | IrStmt::SliceEqAt {
                index, unchecked, ..
            }
            | IrStmt::SliceReadLe {
                index, unchecked, ..
            }
            | IrStmt::V128LoadU {
                index, unchecked, ..
            }
            | IrStmt::ArenaGet {
                index, unchecked, ..
            } => {
                scan_pure_traps_exhaustive(index, sum);
                if !*unchecked {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::SliceStore {
                index,
                value,
                unchecked,
                ..
            }
            | IrStmt::ArenaSet {
                index,
                value,
                unchecked,
                ..
            } => {
                scan_pure_traps_exhaustive(index, sum);
                scan_pure_traps_exhaustive(value, sum);
                if !*unchecked {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::SliceTail { off, unchecked, .. } => {
                scan_pure_traps_exhaustive(off, sum);
                if !*unchecked {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::SliceTake { len, unchecked, .. } => {
                scan_pure_traps_exhaustive(len, sum);
                if !*unchecked {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::ArenaAsSlice { .. }
            | IrStmt::FixedAsSlice { .. }
            | IrStmt::Break(_)
            | IrStmt::Continue(_) => {}
            IrStmt::V128Or { lhs, rhs, .. } => {
                scan_pure_traps_exhaustive(lhs, sum);
                scan_pure_traps_exhaustive(rhs, sum);
            }
            IrStmt::V128AllAscii { val, .. } => scan_pure_traps_exhaustive(val, sum),
            IrStmt::ArenaNew { budget_bytes, span, .. } => {
                visit(*span, MemoryEffect::Allocate("Arena.new"));
                sum.allocation.get_or_insert((*span, "Arena.new"));
                scan_pure_traps_exhaustive(budget_bytes, sum);
            }
            IrStmt::ArenaPush { value, span, .. } => {
                // @ref LLP 0018.000#summary — laser_arena_push can grow even borrowed
                // storage. A failed malloc or realloc also counts as an allocation attempt.
                visit(*span, MemoryEffect::Grow("Arena.push"));
                sum.allocation.get_or_insert((*span, "Arena.push"));
                sum.may_release = true; // realloc may release the old backing.
                scan_pure_traps_exhaustive(value, sum);
            }
            IrStmt::ArenaClear { .. } => {}
            IrStmt::ArenaPop { span, .. } => {
                visit(*span, MemoryEffect::Release("Arena.pop"));
                sum.may_release = true;
            }
            IrStmt::DropLocal { span, .. } => {
                visit(*span, MemoryEffect::Release("drop"));
                sum.may_release = true;
            }
            IrStmt::ArenaFill { count, value, span, .. } => {
                visit(*span, MemoryEffect::Grow("Arena.fill"));
                sum.allocation.get_or_insert((*span, "Arena.fill"));
                sum.may_release = true; // laser_arena_fill_grow frees the old backing.
                scan_pure_traps_exhaustive(count, sum);
                scan_pure_traps_exhaustive(value, sum);
            }
            IrStmt::PoolNew { cap, span, .. } => {
                visit(*span, MemoryEffect::Allocate("Pool.new"));
                sum.allocation.get_or_insert((*span, "Pool.new"));
                scan_pure_traps_exhaustive(cap, sum);
            }
            IrStmt::PoolInsert { value, .. } => scan_pure_traps_exhaustive(value, sum),
            IrStmt::PoolGet { handle, .. } => {
                scan_pure_traps_exhaustive(handle, sum);
                sum.has_unchecked_trap_site = true;
            }
            IrStmt::PoolUpdate { handle, value, .. } => {
                scan_pure_traps_exhaustive(handle, sum);
                scan_pure_traps_exhaustive(value, sum);
                sum.has_unchecked_trap_site = true;
            }
            IrStmt::PoolRemove { handle, .. } | IrStmt::PoolIsLive { handle, .. } => {
                scan_pure_traps_exhaustive(handle, sum);
            }
            IrStmt::CageLoad {
                offset, unchecked, ..
            } => {
                scan_pure_traps_exhaustive(offset, sum);
                if !*unchecked {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::CageStoreBarrier {
                offset,
                value,
                unchecked,
                ..
            } => {
                scan_pure_traps_exhaustive(offset, sum);
                scan_pure_traps_exhaustive(value, sum);
                if !*unchecked {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::Call {
                callee,
                span,
                args,
                requires_unchecked,
                on_err_drops,
                ..
            } => {
                if !on_err_drops.is_empty() {
                    visit(*span, MemoryEffect::Release("drop on error"));
                    sum.may_release = true;
                }
                for (_, a) in args {
                    scan_pure_traps_exhaustive(a, sum);
                }
                if !sum.local_calls.contains(callee) {
                    visit(*span, MemoryEffect::Call(*callee));
                    sum.local_calls.push(*callee);
                }
                if function_position(module, *callee)
                    .is_none_or(|i| !module.functions[i].requires.is_empty()) && !*requires_unchecked
                {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::BuiltinCall {
                name,
                span,
                args,
                requires_unchecked,
                on_err_drops,
                ..
            } => {
                if !on_err_drops.is_empty() {
                    visit(*span, MemoryEffect::Release("drop on error"));
                    sum.may_release = true;
                }
                for (_, a) in args {
                    scan_pure_traps_exhaustive(a, sum);
                }
                if let Some(target) = name.strip_prefix("__modcall_") {
                    visit(*span, MemoryEffect::Import(target));
                    sum.imp_calls.push(target.to_string());
                    sum.import_sites.push(*span);
                    if let Some(im) = module.imported_fns.iter().find(|im| im.name == target) {
                        if !im.requires.is_empty() && !*requires_unchecked {
                            sum.has_unchecked_trap_site = true;
                        }
                    }
                } else if lookup_pure_builtin(name).is_none() {
                    // @ref LLP 0034.001#representation — an opaque provider
                    // has no checked upper bound on resource effects.
                    sum.opaque_call = true;
                    sum.may_release = true;
                    visit(*span, MemoryEffect::Opaque("unknown provider"));
                    sum.allocation.get_or_insert((*span, "unknown provider"));
                }
            }
            IrStmt::Tailcall { callee_id, args, span, .. } => {
                if let Some(id) = callee_id {
                    if !sum.local_calls.contains(id) {
                        visit(*span, MemoryEffect::Call(*id));
                        sum.local_calls.push(*id);
                    }
                    sum.has_unchecked_trap_site |= function_position(module, *id)
                        .is_none_or(|i| !module.functions[i].requires.is_empty());
                } else {
                    sum.opaque_call = true;
                    sum.may_release = true;
                    visit(*span, MemoryEffect::Opaque("unknown provider"));
                    sum.allocation.get_or_insert((*span, "unknown provider"));
                }
                for (_, a) in args {
                    scan_pure_traps_exhaustive(a, sum);
                }
            }
            IrStmt::If {
                cond,
                then_body,
                else_body,
                ..
            } => {
                scan_pure_traps_exhaustive(cond, sum);
                scan_stmts_exhaustive(then_body, module, sum, visit);
                scan_stmts_exhaustive(else_body, module, sum, visit);
            }
            IrStmt::ForCounted {
                start, end, body, ..
            } => {
                scan_pure_traps_exhaustive(start, sum);
                scan_pure_traps_exhaustive(end, sum);
                scan_stmts_exhaustive(body, module, sum, visit);
            }
            IrStmt::While { cond, body, .. } => {
                scan_pure_traps_exhaustive(cond, sum);
                scan_stmts_exhaustive(body, module, sum, visit);
            }
            IrStmt::WithLock {
                init_call, body, ..
            } => {
                if let Some(ic) = init_call {
                    scan_stmts_exhaustive(std::slice::from_ref(ic.as_ref()), module, sum, visit);
                }
                scan_stmts_exhaustive(body, module, sum, visit);
            }
            IrStmt::Match {
                scrutinee, arms, ..
            } => {
                scan_pure_traps_exhaustive(scrutinee, sum);
                for a in arms {
                    scan_stmts_exhaustive(&a.body, module, sum, visit);
                }
            }
            IrStmt::SwitchInt {
                scrutinee,
                arms,
                default,
                ..
            } => {
                scan_pure_traps_exhaustive(scrutinee, sum);
                for a in arms {
                    scan_stmts_exhaustive(&a.body, module, sum, visit);
                }
                scan_stmts_exhaustive(default, module, sum, visit);
            }
        }
    }
}
