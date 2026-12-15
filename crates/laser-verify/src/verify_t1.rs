//! Tier-1 relational abstract interpreter (`verify_t1`), check deletion, priority-ordered
//! `RepairPacket`, and `--spec-lock` / `--spec-audit` anti-reward-hacking ratchet.
//!
//! @ref LLP 0011.000#5-verification-engine-spec-verify_t0-verify_t1-verify_t2--anti-reward-hacking — verify_t1

use std::collections::BTreeMap;

use laser_ir::*;
use laser_syntax::Span;

use crate::contracts::{
    is_octagonal_contract_expr, scan_fn_effects_exhaustive, subst_contract_args, ClauseVerdict,
};
use crate::domain_ops::{
    assume_cond, assume_lt_expr, collect_modified_vars, eval_interval, eval_var_plus_const,
    expr_as_var, line_starts, offset_to_line, reseed_var_type_bounds, VarMap,
};
use crate::farkas::FarkasCert;
use crate::octagon::{ClosedOctagon, UnclosedOctagon};

/// AutoVerus-style priority classes (`type -> bounds/overflow -> loop-entry -> preservation -> post`).
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum FailurePriority {
    TypeOrOwnership = 1,
    BoundsOrOverflow = 2,
    LoopEntry = 3,
    LoopPreservation = 4,
    Postcondition = 5,
}

#[derive(Clone, Debug)]
pub struct ResidualObligation {
    pub fn_name: String,
    pub priority: FailurePriority,
    pub kind: &'static str,
    pub span: Span,
    pub detail: String,
    pub known_facts: Vec<String>,
    pub hint: String,
}

#[derive(Clone, Debug)]
pub struct FnVerifyReport {
    pub fn_name: String,
    pub checks_total: u32,
    pub checks_deleted: u32,
    pub farkas_certs: usize,
    pub residuals: Vec<ResidualObligation>,
    pub certified_bounds_eliminated: bool,
    pub certified_no_trap: bool,
    pub certified_no_alloc: bool,
    pub certify_ok: bool,
    pub ensures_verdicts: Vec<ClauseVerdict>,
    pub facts_by_line: BTreeMap<u32, Vec<String>>,
}

/// Complete verification + priority-ordered `RepairPacket` output for a module.
#[derive(Clone, Debug)]
pub struct VerifyReport {
    pub functions: Vec<FnVerifyReport>,
    pub verified_fns: u32,
    pub total_errors: u32,
    pub total_warnings: u32,
    pub certify_ok: bool,
    pub repair_queue: Vec<ResidualObligation>,
}

impl VerifyReport {
    /// AlphaVerus REBASE scalar score: `(V - 0.1*E - 0.03*W) / max(1, total_fns)`.
    pub fn progress_score(&self) -> f64 {
        let denom = self.functions.len().max(1) as f64;
        (self.verified_fns as f64
            - 0.1 * (self.total_errors as f64)
            - 0.03 * (self.total_warnings as f64))
            / denom
    }
}

/// Run Tier-1 Octagon + Farkas verification over `module`, mutating `unchecked = true` on every
/// proven-safe slice/arena load/store/eq_at/read_le and checked arithmetic op, and computing
/// obligation-specific `certify:` verdicts including callee trap/alloc propagation (`LLP 0015.002 §2`).
pub fn verify_module(module: &mut IrModule) -> VerifyReport {
    let mut reports = Vec::new();
    let mut all_residuals = Vec::new();
    let mut verified_fns = 0u32;

    let src_lines = line_starts(&module.source);

    // Snapshot callee signatures & `requires:` so `verify_function` can prove call-site `requires:`!
    let local_callee_reqs: Vec<(Vec<LocalId>, Vec<PureExpr>)> = module
        .functions
        .iter()
        .map(|f| (f.params.clone(), f.requires.clone()))
        .collect();
    let imp_callee_reqs: BTreeMap<String, (Vec<LocalId>, Vec<PureExpr>)> = module
        .imported_fns
        .iter()
        .map(|im| {
            let pids: Vec<LocalId> = (0..im.params.len() as u32).map(LocalId).collect();
            (im.name.clone(), (pids, im.requires.clone()))
        })
        .collect();

    // Pass 1: run per-function Tier-1 verification (updating `unchecked` & `requires_unchecked`).
    for f in &mut module.functions {
        let rep = verify_function(
            f,
            &module.records,
            &local_callee_reqs,
            &imp_callee_reqs,
            &src_lines,
        );
        reports.push(rep);
    }

    // Pass 1b: Exhaustive post-verify IR scan computing exact local trap-freedom & alloc effects
    // directly from the verified IR (NEVER from `residuals.is_empty()`, `LLP 0018.000 §1.1`)!
    let mut fn_local_no_trap = Vec::with_capacity(module.functions.len());
    let mut fn_local_no_alloc = Vec::with_capacity(module.functions.len());
    let mut fn_calls_local: Vec<Vec<FnId>> = Vec::with_capacity(module.functions.len());
    let mut fn_calls_imported: Vec<Vec<String>> = Vec::with_capacity(module.functions.len());

    for (i, f) in module.functions.iter().enumerate() {
        let eff = scan_fn_effects_exhaustive(f, module);
        let has_loop_or_dec_res = reports[i].residuals.iter().any(|r| {
            matches!(
                r.kind,
                "loop_invariant_entry" | "loop_invariant_preservation" | "decreases_measure"
            )
        });
        let local_trap_free = !eff.has_unchecked_trap_site && !has_loop_or_dec_res;
        fn_local_no_trap.push(local_trap_free);
        fn_local_no_alloc.push(!eff.has_alloc);
        fn_calls_local.push(eff.local_calls);
        fn_calls_imported.push(eff.imp_calls);
    }

    // Pass 2: monotone fixpoint computing transitive `no_trap` and `no_alloc` across local & imported callees!
    let imported_map: BTreeMap<&str, CertifySet> = module
        .imported_fns
        .iter()
        .map(|im| (im.name.as_str(), im.certify))
        .collect();
    let mut trans_no_trap = fn_local_no_trap.clone();
    let mut trans_no_alloc = fn_local_no_alloc.clone();
    for i in 0..module.functions.len() {
        for imp_name in &fn_calls_imported[i] {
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
        for i in 0..module.functions.len() {
            for &cid in &fn_calls_local[i] {
                let ci = cid.0 as usize;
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

    // Pass 3: finalize obligation-specific `certify_ok` per function!
    let mut module_certify_ok = true;
    for (i, rep) in reports.iter_mut().enumerate() {
        let cert = module.functions[i].certify;
        // Gate `bounds_eliminated` on zero bounds residuals AND zero loop-invariant residuals (`LLP 0018.000 §1.1`).
        let bounds_ok = !rep.residuals.iter().any(|r| {
            matches!(
                r.kind,
                "bounds_check" | "loop_invariant_entry" | "loop_invariant_preservation"
            )
        });
        rep.certified_bounds_eliminated = bounds_ok;
        rep.certified_no_trap = trans_no_trap[i];
        rep.certified_no_alloc = trans_no_alloc[i];
        let fn_cert_ok = (!cert.bounds_eliminated || rep.certified_bounds_eliminated)
            && (!cert.no_trap || rep.certified_no_trap)
            && (!cert.no_alloc || rep.certified_no_alloc);
        rep.certify_ok = fn_cert_ok;
        if !fn_cert_ok {
            module_certify_ok = false;
        }
        if rep.residuals.is_empty() && fn_cert_ok {
            verified_fns += 1;
        }
        all_residuals.extend(rep.residuals.clone());
    }

    // Strict AutoVerus priority sort (`LLP 0013.007 §3`).
    all_residuals.sort_by_key(|r| (r.priority, r.span.start));

    let total_errors = module
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count() as u32
        + all_residuals.len() as u32;
    let total_warnings = module
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Warning)
        .count() as u32;

    VerifyReport {
        functions: reports,
        verified_fns,
        total_errors,
        total_warnings,
        certify_ok: module_certify_ok,
        repair_queue: all_residuals,
    }
}

pub(crate) struct FnVerifier<'a> {
    records: &'a [RecordDef],
    pub(crate) fn_name: String,
    pub(crate) locals: &'a [LocalDecl],
    pub(crate) ensures: &'a [PureExpr],
    pub(crate) local_callee_reqs: &'a [(Vec<LocalId>, Vec<PureExpr>)],
    pub(crate) imp_callee_reqs: &'a BTreeMap<String, (Vec<LocalId>, Vec<PureExpr>)>,
    pub(crate) vmap: VarMap,
    pub(crate) src_lines: &'a [u32],
    pub(crate) checks_total: u32,
    pub(crate) checks_deleted: u32,
    pub(crate) farkas_certs: Vec<FarkasCert>,
    pub(crate) residuals: Vec<ResidualObligation>,
    pub(crate) ensures_verdicts: Vec<ClauseVerdict>,
    pub(crate) facts_by_line: BTreeMap<u32, Vec<String>>,
    /// Maps local `RecordLit`/`SumLit` bindings for sound `WhenIs` postcondition unfolding (`LLP 0018.000 §1.4`).
    pub(crate) record_defs: BTreeMap<LocalId, PureExpr>,
    /// Linear multi-variable invariants proved alongside the Octagon (e.g. `path_off + path_len <= pos`).
    pub(crate) extra_lin_invs: Vec<crate::farkas::LinIneq>,
    /// Tight `(lo, hi)` bounds for untracked `__tN` temporaries produced by bounded pure builtins
    /// (`ctz32`, `ctz64`, `v128_first_msb_u8`) so `let x = ctz64(m)` propagates `[0, 64]` to `x`!
    pub(crate) builtin_tmp_bounds: BTreeMap<LocalId, (i128, i128)>,
}

fn verify_function(
    f: &mut IrFunction,
    records: &[RecordDef],
    local_callee_reqs: &[(Vec<LocalId>, Vec<PureExpr>)],
    imp_callee_reqs: &BTreeMap<String, (Vec<LocalId>, Vec<PureExpr>)>,
    src_lines: &[u32],
) -> FnVerifyReport {
    let vmap = VarMap::build(f);
    let mut oct = ClosedOctagon::top(vmap.n());

    // Seed type ranges for parameters & exact container length bounds (`LLP 0018.000 §1.1`):
    // `Slice`/`SlabView` -> `[0, u32::MAX]`, `Arena`/`Pool` -> `[0, i32::MAX]`, `FixedArray` -> `[N, N]`.
    for &pid in &f.params {
        let l = &f.locals[pid.0 as usize];
        if let Some(&v) = vmap.local_var.get(&pid) {
            if let Ty::Scalar(s) = l.ty {
                if let Some((lo, hi)) = s.bounds() {
                    oct.add_range(v, lo, hi);
                }
            }
        }
        if let Some(&lv) = vmap.len_var.get(&pid) {
            match l.ty {
                Ty::FixedArray { len, .. } | Ty::FixedRows { len, .. } => {
                    oct.add_range(lv, len as i128, len as i128)
                }
                Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => {
                    oct.add_range(lv, 0, i32::MAX as i128);
                }
                _ => oct.add_range(lv, 0, u32::MAX as i128),
            }
        }
    }
    // Seed exact compile-time lengths for all local `FixedArray[T, N]` variables!
    for l in &f.locals {
        if let Ty::FixedArray { len, .. } | Ty::FixedRows { len, .. } = l.ty {
            if let Some(&lv) = vmap.len_var.get(&l.id) {
                oct.add_range(lv, len as i128, len as i128);
            }
        }
    }

    // Assume `requires:` preconditions.
    for req in &f.requires {
        assume_cond(&mut oct, req, true, &vmap);
    }

    let init_verdicts: Vec<ClauseVerdict> = f
        .ensures
        .iter()
        .map(|e| {
            if is_octagonal_contract_expr(e) {
                ClauseVerdict::Proved
            } else {
                ClauseVerdict::Unsupported
            }
        })
        .collect();

    let mut verifier = FnVerifier {
        records,
        fn_name: f.name.clone(),
        locals: &f.locals,
        ensures: &f.ensures,
        local_callee_reqs,
        imp_callee_reqs,
        vmap,
        src_lines,
        checks_total: 0,
        checks_deleted: 0,
        farkas_certs: Vec::new(),
        residuals: Vec::new(),
        ensures_verdicts: init_verdicts,
        facts_by_line: BTreeMap::new(),
        record_defs: BTreeMap::new(),
        extra_lin_invs: Vec::new(),
        builtin_tmp_bounds: BTreeMap::new(),
    };

    // Flag any non-octagonal `ensures:` clauses honestly as `Unsupported` (`LLP 0018.000 §1.1`)!
    for (ei, ens) in f.ensures.iter().enumerate() {
        if verifier.ensures_verdicts[ei] == ClauseVerdict::Unsupported {
            verifier.residuals.push(ResidualObligation {
                fn_name: verifier.fn_name.clone(),
                priority: FailurePriority::Postcondition,
                kind: "postcondition_unsupported",
                span: ens.span(),
                detail: "ensures clause outside Tier-1 octagonal fragment (not yet proved)".into(),
                known_facts: Vec::new(),
                hint: "Non-octagonal / sum-unfolding postconditions will be certified in Step 4.3.".into(),
            });
        }
    }

    verifier.exec_stmts(&mut f.body, &mut oct);

    // For void functions reaching fallthrough, check any octagonal `ensures:` here too!
    if !oct.is_bottom() && !verifier.ensures.is_empty() {
        verifier.check_ensures_at_exit(None, &oct, f.span);
    }

    let all_deleted = verifier.residuals.is_empty();
    let bounds_ok = !verifier.residuals.iter().any(|r| {
        matches!(
            r.kind,
            "bounds_check" | "loop_invariant_entry" | "loop_invariant_preservation"
        )
    });
    FnVerifyReport {
        fn_name: verifier.fn_name,
        checks_total: verifier.checks_total,
        checks_deleted: verifier.checks_deleted,
        farkas_certs: verifier.farkas_certs.len(),
        residuals: verifier.residuals,
        certified_bounds_eliminated: bounds_ok,
        certified_no_trap: all_deleted,
        certified_no_alloc: true,
        certify_ok: all_deleted,
        ensures_verdicts: verifier.ensures_verdicts,
        facts_by_line: verifier.facts_by_line,
    }
}

impl<'a> FnVerifier<'a> {
    fn record_line(&mut self, span: Span, oct: &ClosedOctagon) {
        let line = offset_to_line(self.src_lines, span.start);
        self.facts_by_line.insert(line, self.vmap.format_facts(oct));
    }

    fn exec_stmts(&mut self, stmts: &mut [IrStmt], oct: &mut ClosedOctagon) {
        let mut breaks = Vec::new();
        let mut continues = Vec::new();
        self.exec_stmts_flow(stmts, oct, &mut breaks, &mut continues);
    }

    fn exec_stmts_flow(
        &mut self,
        stmts: &mut [IrStmt],
        oct: &mut ClosedOctagon,
        break_states: &mut Vec<ClosedOctagon>,
        cont_states: &mut Vec<ClosedOctagon>,
    ) {
        for s in stmts.iter_mut() {
            if oct.is_bottom() {
                break;
            }
            match s {
                IrStmt::Let { dst, value, span } | IrStmt::Assign { dst, value, span } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(value, oct);
                    if matches!(value, PureExpr::RecordLit { .. } | PureExpr::SumLit { .. }) {
                        self.record_defs.insert(*dst, value.clone());
                    } else {
                        self.record_defs.remove(dst);
                    }
                    if let Some(&v) = self.vmap.local_var.get(dst) {
                        self.apply_var_assign(v, value, oct);
                        self.update_extra_lin_assign(v, value, oct);
                        if let PureExpr::Local(src, _, _) = value {
                            if let Some(&(lo, hi)) = self.builtin_tmp_bounds.get(src) {
                                oct.add_range(v, lo, hi);
                            }
                        }
                    }
                    self.builtin_tmp_bounds.remove(dst);
                    // Seed exact constant length for `Slice[u8]` locals initialized from a ROM
                    // byte slice (`const OPCODE_ROM: Slice[u8] = b"..."`), `ByteStr` literal,
                    // or another `Slice` local (e.g. `let t = rx.tail(off)` -> temp local copy)!
                    if let Some(&lv) = self.vmap.len_var.get(dst) {
                        match value {
                            PureExpr::RomRef { len, .. } => {
                                oct.forget(lv);
                                oct.add_range(lv, *len as i128, *len as i128);
                            }
                            PureExpr::ByteStr(bs, _) => {
                                oct.forget(lv);
                                let n = bs.len() as i128;
                                oct.add_range(lv, n, n);
                            }
                            PureExpr::Local(src, _, _) => {
                                if let Some(&slv) = self.vmap.len_var.get(src) {
                                    oct.forget(lv);
                                    oct.add_diff(lv, slv, 0);
                                    oct.add_diff(slv, lv, 0);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                IrStmt::FieldAssign { value, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(value, oct);
                }
                IrStmt::SliceLoad {
                    dst,
                    slice,
                    index,
                    unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    if self.prove_in_bounds(*slice, index, 1, oct, *span, "slice.at") {
                        *unchecked = true;
                    }
                    if let Some(&v) = self.vmap.local_var.get(dst) {
                        oct.forget(v);
                        if let Ty::Scalar(sc) = self.locals[dst.0 as usize].ty {
                            if let Some((lo, hi)) = sc.bounds() {
                                oct.add_range(v, lo, hi);
                            }
                        }
                    }
                }
                IrStmt::SliceStore {
                    slice,
                    index,
                    value,
                    unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    self.check_pure_expr(value, oct);
                    if self.prove_in_bounds(*slice, index, 1, oct, *span, "slice.set") {
                        *unchecked = true;
                    }
                }
                IrStmt::SliceEqAt {
                    slice,
                    index,
                    needle,
                    unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    // @ref LLP 0041.005#checked-windows — zero width proves no readable byte.
                    let width = needle.len() as i128;
                    if self.prove_in_bounds(*slice, index, width, oct, *span, "slice.eq_at") {
                        *unchecked = true;
                    }
                }
                IrStmt::SliceTail {
                    dst,
                    slice,
                    off,
                    unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(off, oct);
                    // 2-variable Octagon obligation: `0 <= off && off <= slice.len`!
                    if self.prove_in_bounds(*slice, off, 0, oct, *span, "slice.tail") {
                        *unchecked = true;
                    }
                    if let Some(&dlv) = self.vmap.len_var.get(dst) {
                        oct.forget(dlv);
                        oct.add_range(dlv, 0, u32::MAX as i128);
                        if let Some(&slv) = self.vmap.len_var.get(slice) {
                            if let PureExpr::Int(k, _, _) = off {
                                // Exact relation `dst.len == slice.len - k`!
                                oct.add_diff(dlv, slv, -*k);
                                oct.add_diff(slv, dlv, *k);
                            } else {
                                oct.add_diff(dlv, slv, 0); // dst.len <= slice.len
                                if let Some((Some(olo), Some(ohi))) = eval_interval(off, oct, &self.vmap) {
                                    oct.add_diff(dlv, slv, -olo);
                                    oct.add_diff(slv, dlv, ohi);
                                }
                            }
                        }
                    }
                }
                IrStmt::SliceTake {
                    dst,
                    slice,
                    len,
                    unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(len, oct);
                    // 2-variable Octagon obligation: `0 <= len && len <= slice.len`!
                    if self.prove_in_bounds(*slice, len, 0, oct, *span, "slice.take") {
                        *unchecked = true;
                    }
                    if let Some(&dlv) = self.vmap.len_var.get(dst) {
                        oct.forget(dlv);
                        if let PureExpr::Int(k, _, _) = len {
                            oct.add_range(dlv, *k, *k);
                        } else if let PureExpr::Local(llid, _, _) = len {
                            if let Some(&v) = self.vmap.local_var.get(llid) {
                                oct.add_diff(dlv, v, 0);
                                oct.add_diff(v, dlv, 0);
                            } else {
                                oct.add_range(dlv, 0, u32::MAX as i128);
                            }
                        } else {
                            oct.add_range(dlv, 0, u32::MAX as i128);
                        }
                    }
                }
                IrStmt::ArenaAsSlice {
                    dst, arena, span, ..
                } => {
                    self.record_line(*span, oct);
                    if let Some(&dlv) = self.vmap.len_var.get(dst) {
                        oct.forget(dlv);
                        if let Some(&slv) = self.vmap.len_var.get(arena) {
                            oct.add_diff(dlv, slv, 0);
                            oct.add_diff(slv, dlv, 0);
                        } else {
                            oct.add_range(dlv, 0, u32::MAX as i128);
                        }
                    }
                }
                IrStmt::FixedAsSlice { dst, span, .. } => {
                    self.record_line(*span, oct);
                    let var = self.vmap.len_var.get(dst);
                    if let (Some(len), Some(&dlv)) =
                        (s.fixed_view_len(self.locals, self.records), var)
                    {
                        oct.forget(dlv);
                        oct.add_range(dlv, len as i128, len as i128);
                    }
                }
                IrStmt::SliceReadLe {
                    dst,
                    slice,
                    index,
                    width,
                    unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    if self.prove_in_bounds(*slice, index, *width as i128, oct, *span, "slice.read_le") {
                        *unchecked = true;
                    }
                    if let Some(&v) = self.vmap.local_var.get(dst) {
                        oct.forget(v);
                        if let Ty::Scalar(sc) = self.locals[dst.0 as usize].ty {
                            if let Some((lo, hi)) = sc.bounds() {
                                oct.add_range(v, lo, hi);
                            }
                        }
                    }
                }
                IrStmt::V128LoadU {
                    slice,
                    index,
                    width,
                    unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    let w = *width as i128;
                    let op_name = if *width == 32 { "v256_load_u" } else { "v128_load_u" };
                    if self.prove_in_bounds(*slice, index, w, oct, *span, op_name) {
                        *unchecked = true;
                    }
                }
                IrStmt::V128Or { lhs, rhs, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(lhs, oct);
                    self.check_pure_expr(rhs, oct);
                }
                IrStmt::V128AllAscii { val, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(val, oct);
                }
                IrStmt::ArenaNew { dst, budget_bytes, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(budget_bytes, oct);
                    if let Some(&lv) = self.vmap.len_var.get(dst) {
                        oct.forget(lv);
                        oct.add_range(lv, 0, 0);
                    }
                }
                IrStmt::ArenaPush { arena, value, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(value, oct);
                    if let Some(&lv) = self.vmap.len_var.get(arena) {
                        oct.forget(lv);
                        // Runtime invariant (`rt_h.rs`): `LaserArena.len <= INT32_MAX`!
                        oct.add_range(lv, 0, i32::MAX as i128);
                    }
                }
                IrStmt::ArenaPop { arena, span, .. } => {
                    self.record_line(*span, oct);
                    if let Some(&lv) = self.vmap.len_var.get(arena) {
                        oct.forget(lv);
                        oct.add_range(lv, 0, i32::MAX as i128);
                    }
                }
                IrStmt::ArenaClear { arena, span } => {
                    self.record_line(*span, oct);
                    if let Some(&lv) = self.vmap.len_var.get(arena) {
                        oct.forget(lv);
                        oct.add_range(lv, 0, 0);
                    }
                }
                IrStmt::ArenaFill { arena, count, value, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(count, oct);
                    self.check_pure_expr(value, oct);
                    if let Some(&lv) = self.vmap.len_var.get(arena) {
                        oct.forget(lv);
                        // Runtime invariant (`rt_h.rs`): `LaserArena.len <= INT32_MAX`!
                        oct.add_range(lv, 0, i32::MAX as i128);
                    }
                }
                IrStmt::ArenaGet { dst, arena, index, unchecked, span, ..  } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    if self.prove_in_bounds(*arena, index, 1, oct, *span, "arena.get") {
                        *unchecked = true;
                    }
                    if let Some(&v) = self.vmap.local_var.get(dst) {
                        oct.forget(v);
                        if let Ty::Scalar(sc) = self.locals[dst.0 as usize].ty {
                            if let Some((lo, hi)) = sc.bounds() {
                                oct.add_range(v, lo, hi);
                            }
                        }
                    }
                }
                IrStmt::ArenaSet { arena, index, value, unchecked, span, ..  } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    self.check_pure_expr(value, oct);
                    if self.prove_in_bounds(*arena, index, 1, oct, *span, "arena.set") {
                        *unchecked = true;
                    }
                }
                IrStmt::PoolNew { dst, cap, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(cap, oct);
                    if let Some(&lv) = self.vmap.len_var.get(dst) {
                        oct.forget(lv);
                        oct.add_range(lv, 0, 0);
                    }
                }
                IrStmt::PoolInsert { pool, value, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(value, oct);
                    if let Some(&lv) = self.vmap.len_var.get(pool) {
                        oct.forget(lv);
                        // Runtime invariant (`rt_h.rs`): `LaserPool.cap <= INT32_MAX`!
                        oct.add_range(lv, 0, i32::MAX as i128);
                    }
                }
                IrStmt::PoolGet { handle, span, .. }
                | IrStmt::PoolIsLive { handle, span, .. }
                | IrStmt::PoolRemove { handle, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(handle, oct);
                }
                IrStmt::PoolUpdate { handle, value, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(handle, oct);
                    self.check_pure_expr(value, oct);
                }
                IrStmt::CageLoad { dst, offset, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(offset, oct);
                    if let Some(&v) = self.vmap.local_var.get(dst) {
                        oct.forget(v);
                    }
                }
                IrStmt::CageStoreBarrier {
                    offset, value, span, ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(offset, oct);
                    self.check_pure_expr(value, oct);
                }
                IrStmt::Call {
                    dst,
                    callee,
                    args,
                    requires_unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    for (_, a) in args.iter_mut() {
                        self.check_pure_expr(a, oct);
                    }
                    // Modular call-site `requires:` check BEFORE havocing `inout`/`out` (`LLP 0018.000 §1.1`)!
                    if let Some((cparams, creqs)) = self.local_callee_reqs.get(callee.0 as usize) {
                        if creqs.is_empty() {
                            *requires_unchecked = true;
                        } else {
                            let mut all_ok = true;
                            for req in creqs {
                                self.checks_total += 1;
                                let proved = subst_contract_args(req, cparams, args)
                                    .is_some_and(|sub| {
                                        is_octagonal_contract_expr(&sub) && self.entails_cond(oct, &sub)
                                    });
                                if proved {
                                    self.checks_deleted += 1;
                                } else {
                                    all_ok = false;
                                    self.residuals.push(ResidualObligation {
                                        fn_name: self.fn_name.clone(),
                                        priority: FailurePriority::BoundsOrOverflow,
                                        kind: "callee_requires",
                                        span: *span,
                                        detail: "could not prove callee `requires:` precondition at call site".into(),
                                        known_facts: self.vmap.format_facts(oct),
                                        hint: "Establish the callee's `requires:` before calling it.".into(),
                                    });
                                }
                            }
                            *requires_unchecked = all_ok;
                        }
                    }
                    self.havoc_call_outputs(args, *dst, oct);
                }
                IrStmt::BuiltinCall {
                    dst,
                    name,
                    args,
                    requires_unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    for (_, a) in args.iter_mut() {
                        self.check_pure_expr(a, oct);
                    }
                    if let Some(target) = name.strip_prefix("__modcall_") {
                        if let Some((cparams, creqs)) = self.imp_callee_reqs.get(target) {
                            if creqs.is_empty() {
                                *requires_unchecked = true;
                            } else {
                                let mut all_ok = true;
                                for req in creqs {
                                    self.checks_total += 1;
                                    let proved = subst_contract_args(req, cparams, args)
                                        .is_some_and(|sub| {
                                            is_octagonal_contract_expr(&sub) && self.entails_cond(oct, &sub)
                                        });
                                    if proved {
                                        self.checks_deleted += 1;
                                    } else {
                                        all_ok = false;
                                        self.residuals.push(ResidualObligation {
                                            fn_name: self.fn_name.clone(),
                                            priority: FailurePriority::BoundsOrOverflow,
                                            kind: "callee_requires",
                                            span: *span,
                                            detail: format!("could not prove imported `{target}` `requires:` at call site"),
                                            known_facts: self.vmap.format_facts(oct),
                                            hint: format!("Establish `{target}`'s `requires:` before calling it."),
                                        });
                                    }
                                }
                                *requires_unchecked = all_ok;
                            }
                        } else {
                            *requires_unchecked = true;
                        }
                    } else {
                        *requires_unchecked = true;
                    }
                    self.havoc_call_outputs(args, *dst, oct);
                    if let (Some(d), Some((lo, hi))) = (*dst, pure_builtin_int_bounds(name)) {
                        if let Some(&v) = self.vmap.local_var.get(&d) {
                            oct.forget(v);
                            oct.add_range(v, lo, hi);
                        } else {
                            self.builtin_tmp_bounds.insert(d, (lo, hi));
                        }
                    }
                }
                IrStmt::Tailcall { args, span, .. } => {
                    self.record_line(*span, oct);
                    for (_, a) in args.iter_mut() {
                        self.check_pure_expr(a, oct);
                    }
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                }
                IrStmt::If {
                    cond,
                    then_body,
                    else_body,
                    span,
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(cond, oct);
                    let saved_lin = self.extra_lin_invs.clone();
                    let saved_rec = self.record_defs.clone();
                    let mut then_oct = oct.clone();
                    let mut else_oct = oct.clone();
                    assume_cond(&mut then_oct, cond, true, &self.vmap);
                    assume_cond(&mut else_oct, cond, false, &self.vmap);
                    self.exec_stmts_flow(then_body, &mut then_oct, break_states, cont_states);
                    let then_lin = self.extra_lin_invs.clone();
                    self.extra_lin_invs = saved_lin;
                    self.record_defs = saved_rec.clone();
                    self.exec_stmts_flow(else_body, &mut else_oct, break_states, cont_states);
                    let else_lin = self.extra_lin_invs.clone();
                    // Join `extra_lin_invs`: keep any invariant (including weakened `+1` shift candidates
                    // like `path_off + path_len <= pos + 1`!) entailed by BOTH reachable branches!
                    let mut candidates: Vec<crate::farkas::LinIneq> = Vec::new();
                    for inv in then_lin.iter().chain(else_lin.iter()) {
                        if !candidates.contains(inv) {
                            candidates.push(inv.clone());
                        }
                        let mut relaxed = inv.clone();
                        relaxed.rhs = relaxed.rhs.saturating_add(1);
                        if !candidates.contains(&relaxed) {
                            candidates.push(relaxed);
                        }
                    }
                    let mut joined_lin = Vec::new();
                    for inv in candidates {
                        let ok_t = then_oct.is_bottom()
                            || self.entails_lin_ineq(&then_oct, &then_lin, &inv);
                        let ok_e = else_oct.is_bottom()
                            || self.entails_lin_ineq(&else_oct, &else_lin, &inv);
                        if ok_t && ok_e && !joined_lin.contains(&inv) {
                            joined_lin.push(inv);
                        }
                    }
                    self.extra_lin_invs = joined_lin;
                    self.record_defs = saved_rec;
                    *oct = then_oct.join(&else_oct);
                }
                IrStmt::ForCounted {
                    iv,
                    start,
                    end,
                    invariants,
                    body,
                    span,
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(start, oct);
                    self.check_pure_expr(end, oct);
                    let modified_vars = collect_modified_vars(body, &self.vmap);
                    let Some(&iv_v) = self.vmap.local_var.get(iv) else {
                        for &mv in &modified_vars {
                            oct.forget(mv);
                        }
                        self.exec_stmts(body, oct);
                        continue;
                    };

                    // Initialize loop induction variable `iv = start`.
                    let mut entry = oct.clone();
                    self.apply_var_assign(iv_v, start, &mut entry);

                    // Check invariants hold on loop entry (`LoopEntry` priority!).
                    let mut entry_valid: Vec<usize> = Vec::new();
                    for (idx, inv) in invariants.iter().enumerate() {
                        if self.entails_cond(&entry, inv) {
                            entry_valid.push(idx);
                        } else {
                            self.residuals.push(ResidualObligation {
                                fn_name: self.fn_name.clone(),
                                priority: FailurePriority::LoopEntry,
                                kind: "loop_invariant_entry",
                                span: inv.span(),
                                detail: "loop invariant not proved on entry".into(),
                                known_facts: self.vmap.format_facts(&entry),
                                hint: "Ensure outer variables satisfy the invariant before the loop.".into(),
                            });
                        }
                    }

                    // Sound fixpoint iteration using `UnclosedOctagon` (Miné Thm 8.2):
                    // NEVER assume unproved user `invariants` inside widening (`LLP 0018.000 §1.1`)!
                    let mut widened = UnclosedOctagon::from_closed(entry.clone());
                    let mut loop_head = entry.clone();
                    let mut converged = false;
                    let mut loop_breaks: Vec<ClosedOctagon> = Vec::new();
                    for iter in 0..8 {
                        let mut body_state = loop_head.clone();
                        assume_lt_expr(&mut body_state, iv_v, end, &self.vmap);
                        let mut dry = body.clone();
                        let saved_tot = self.checks_total;
                        let saved_del = self.checks_deleted;
                        let saved_res = self.residuals.len();
                        let mut iter_breaks = Vec::new();
                        let mut iter_conts = Vec::new();
                        self.exec_stmts_flow(&mut dry, &mut body_state, &mut iter_breaks, &mut iter_conts);
                        self.checks_total = saved_tot;
                        self.checks_deleted = saved_del;
                        self.residuals.truncate(saved_res);

                        for cs in iter_conts {
                            body_state = body_state.join(&cs);
                        }
                        body_state.assign_increment(iv_v, 1);
                        let joined = loop_head.join(&body_state);
                        if joined.is_included_in(&loop_head) {
                            converged = true;
                            loop_breaks = iter_breaks;
                            break;
                        }
                        if iter < 2 {
                            loop_head = joined;
                            widened = UnclosedOctagon::from_closed(loop_head.clone());
                        } else {
                            widened = widened.widen(&joined);
                            loop_head = widened.close_copy();
                            if let Some((Some(slo), _)) = eval_interval(start, oct, &self.vmap) {
                                loop_head.add_lower(iv_v, slo);
                            }
                            if let Some(ev) = expr_as_var(end, &self.vmap) {
                                if entry.diff_upper(iv_v, ev).is_some_and(|d| d <= 0) {
                                    loop_head.add_diff(iv_v, ev, 0);
                                }
                            }
                        }
                    }

                    // Sound fallback if widening did not stabilize in 8 iterations.
                    if !converged {
                        loop_head = entry.clone();
                        for &mv in &modified_vars {
                            loop_head.forget(mv);
                            reseed_var_type_bounds(&mut loop_head, mv, self.locals, &self.vmap);
                        }
                        loop_head.forget(iv_v);
                        reseed_var_type_bounds(&mut loop_head, iv_v, self.locals, &self.vmap);
                        if let Some((Some(slo), _)) = eval_interval(start, oct, &self.vmap) {
                            loop_head.add_lower(iv_v, slo);
                        }
                    }

                    // Jointly-inductive preservation fixed point (`LLP 0018.000 §1.1`, Astra Pass 2 #1):
                    // drop any failing invariant and re-check the surviving set until jointly inductive!
                    let saved_outer_lin = self.extra_lin_invs.clone();
                    let mut surviving = entry_valid;
                    while !surviving.is_empty() {
                        let mut check_oct = loop_head.clone();
                        assume_lt_expr(&mut check_oct, iv_v, end, &self.vmap);
                        self.extra_lin_invs.clear();
                        for &ii in &surviving {
                            assume_cond(&mut check_oct, &invariants[ii], true, &self.vmap);
                            self.collect_extra_lin_cond(&invariants[ii]);
                        }
                        let mut dry = body.clone();
                        let saved_tot = self.checks_total;
                        let saved_del = self.checks_deleted;
                        let saved_res = self.residuals.len();
                        let mut br = Vec::new();
                        let mut cn = Vec::new();
                        self.exec_stmts_flow(&mut dry, &mut check_oct, &mut br, &mut cn);
                        self.checks_total = saved_tot;
                        self.checks_deleted = saved_del;
                        self.residuals.truncate(saved_res);
                        for cs in cn {
                            check_oct = check_oct.join(&cs);
                        }
                        check_oct.assign_increment(iv_v, 1);
                        self.shift_extra_lin(iv_v, 1);
                        let mut next_surv = Vec::new();
                        for &ii in &surviving {
                            if self.entails_cond(&check_oct, &invariants[ii]) {
                                next_surv.push(ii);
                            } else {
                                self.residuals.push(ResidualObligation {
                                    fn_name: self.fn_name.clone(),
                                    priority: FailurePriority::LoopPreservation,
                                    kind: "loop_invariant_preservation",
                                    span: invariants[ii].span(),
                                    detail: "loop invariant not preserved at back-edge".into(),
                                    known_facts: self.vmap.format_facts(&check_oct),
                                    hint: "Strengthen invariant or check counter increment.".into(),
                                });
                            }
                        }
                        if next_surv.len() == surviving.len() {
                            break;
                        }
                        surviving = next_surv;
                    }

                    // Final check pass on real `body` — ONLY assumes jointly-inductive `surviving` invariants!
                    self.extra_lin_invs.clear();
                    for &ii in &surviving {
                        assume_cond(&mut loop_head, &invariants[ii], true, &self.vmap);
                        self.collect_extra_lin_cond(&invariants[ii]);
                    }
                    let mut body_oct = loop_head.clone();
                    assume_lt_expr(&mut body_oct, iv_v, end, &self.vmap);
                    let mut final_breaks = Vec::new();
                    let mut final_conts = Vec::new();
                    self.exec_stmts_flow(body, &mut body_oct, &mut final_breaks, &mut final_conts);
                    loop_breaks.extend(final_breaks);
                    self.extra_lin_invs = saved_outer_lin;

                    // Sound loop exit state = normal exit (`iv >= end`) JOIN all `break` states!
                    let mut normal_exit = loop_head;
                    if let Some(ev) = expr_as_var(end, &self.vmap) {
                        normal_exit.add_diff(ev, iv_v, 0);
                    } else if let Some((Some(elo), _)) = eval_interval(end, oct, &self.vmap) {
                        normal_exit.add_lower(iv_v, elo);
                    }
                    for bs in loop_breaks {
                        normal_exit = normal_exit.join(&bs);
                    }
                    *oct = normal_exit;
                }
                IrStmt::While {
                    cond,
                    invariants,
                    decreases,
                    body,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    let modified_vars = collect_modified_vars(body, &self.vmap);

                    // Check invariants on entry (`LoopEntry`).
                    let mut entry_valid: Vec<usize> = Vec::new();
                    for (idx, inv) in invariants.iter().enumerate() {
                        if self.entails_cond(oct, inv) {
                            entry_valid.push(idx);
                        } else {
                            self.residuals.push(ResidualObligation {
                                fn_name: self.fn_name.clone(),
                                priority: FailurePriority::LoopEntry,
                                kind: "loop_invariant_entry",
                                span: inv.span(),
                                detail: "while invariant not proved on entry".into(),
                                known_facts: self.vmap.format_facts(oct),
                                hint: "Ensure entry state establishes the loop invariant.".into(),
                            });
                        }
                    }

                    // Sound widening fixpoint for `while` loops — NEVER assumes unproved invariants!
                    let entry = oct.clone();
                    let mut widened = UnclosedOctagon::from_closed(entry.clone());
                    let mut loop_head = entry.clone();
                    let mut converged = false;
                    for iter in 0..8 {
                        let mut body_state = loop_head.clone();
                        assume_cond(&mut body_state, cond, true, &self.vmap);
                        let mut dry = body.clone();
                        let saved_tot = self.checks_total;
                        let saved_del = self.checks_deleted;
                        let saved_res = self.residuals.len();
                        let mut br = Vec::new();
                        let mut cn = Vec::new();
                        self.exec_stmts_flow(&mut dry, &mut body_state, &mut br, &mut cn);
                        self.checks_total = saved_tot;
                        self.checks_deleted = saved_del;
                        self.residuals.truncate(saved_res);
                        for cs in cn {
                            body_state = body_state.join(&cs);
                        }
                        let joined = loop_head.join(&body_state);
                        if joined.is_included_in(&loop_head) {
                            converged = true;
                            break;
                        }
                        if iter < 2 {
                            loop_head = joined;
                            widened = UnclosedOctagon::from_closed(loop_head.clone());
                        } else {
                            widened = widened.widen(&joined);
                            loop_head = widened.close_copy();
                        }
                    }
                    if !converged {
                        loop_head = entry.clone();
                        for &mv in &modified_vars {
                            loop_head.forget(mv);
                            reseed_var_type_bounds(&mut loop_head, mv, self.locals, &self.vmap);
                        }
                    }

                    // Jointly-inductive preservation fixed point for `while` invariants (`LLP 0018.000 §1.1`)!
                    let mut surviving = entry_valid;
                    while !surviving.is_empty() {
                        let mut check_oct = loop_head.clone();
                        assume_cond(&mut check_oct, cond, true, &self.vmap);
                        for &ii in &surviving {
                            assume_cond(&mut check_oct, &invariants[ii], true, &self.vmap);
                        }
                        let mut dry = body.clone();
                        let saved_tot = self.checks_total;
                        let saved_del = self.checks_deleted;
                        let saved_res = self.residuals.len();
                        let mut br = Vec::new();
                        let mut cn = Vec::new();
                        self.exec_stmts_flow(&mut dry, &mut check_oct, &mut br, &mut cn);
                        self.checks_total = saved_tot;
                        self.checks_deleted = saved_del;
                        self.residuals.truncate(saved_res);
                        for cs in cn {
                            check_oct = check_oct.join(&cs);
                        }
                        let mut next_surv = Vec::new();
                        for &ii in &surviving {
                            if self.entails_cond(&check_oct, &invariants[ii]) {
                                next_surv.push(ii);
                            } else {
                                self.residuals.push(ResidualObligation {
                                    fn_name: self.fn_name.clone(),
                                    priority: FailurePriority::LoopPreservation,
                                    kind: "loop_invariant_preservation",
                                    span: invariants[ii].span(),
                                    detail: "while invariant not preserved at back-edge".into(),
                                    known_facts: self.vmap.format_facts(&check_oct),
                                    hint: "Ensure the loop body preserves the invariant on every iteration.".into(),
                                });
                            }
                        }
                        if next_surv.len() == surviving.len() {
                            break;
                        }
                        surviving = next_surv;
                    }
                    for &ii in &surviving {
                        assume_cond(&mut loop_head, &invariants[ii], true, &self.vmap);
                    }

                    // Verify `decreases:` termination measure when present (`m >= 0` & strictly decreases)!
                    if let Some(dec) = decreases {
                        let nonneg = eval_interval(dec, &loop_head, &self.vmap)
                            .and_then(|(lo, _)| lo)
                            .is_some_and(|lo| lo >= 0);
                        let mut dec_ok = false;
                        if nonneg {
                            if let Some((dv, _)) = eval_var_plus_const(dec, &self.vmap) {
                                // Check that `body` strictly decreases `dv` by comparing before/after!
                                let mut dec_before = loop_head.clone();
                                assume_cond(&mut dec_before, cond, true, &self.vmap);
                                let before_hi = dec_before.bounds(dv).1;
                                let mut dry = body.clone();
                                let saved_tot = self.checks_total;
                                let saved_del = self.checks_deleted;
                                let saved_res = self.residuals.len();
                                let mut br = Vec::new();
                                let mut cn = Vec::new();
                                self.exec_stmts_flow(&mut dry, &mut dec_before, &mut br, &mut cn);
                                self.checks_total = saved_tot;
                                self.checks_deleted = saved_del;
                                self.residuals.truncate(saved_res);
                                for cs in cn {
                                    dec_before = dec_before.join(&cs);
                                }
                                // Check direct monotonic decrease (`after_hi < before_hi` or simple decrement stmt).
                                let after_hi = dec_before.bounds(dv).1;
                                if let (Some(bh), Some(ah)) = (before_hi, after_hi) {
                                    if ah < bh {
                                        dec_ok = true;
                                    }
                                }
                            }
                        }
                        if !dec_ok {
                            self.residuals.push(ResidualObligation {
                                fn_name: self.fn_name.clone(),
                                priority: FailurePriority::LoopPreservation,
                                kind: "decreases_measure",
                                span: dec.span(),
                                detail: "could not prove `decreases` measure is non-negative and strictly decreasing".into(),
                                known_facts: self.vmap.format_facts(&loop_head),
                                hint: "Prove the measure decreases strictly every iteration or declare `facets: fuel`.".into(),
                            });
                        }
                    }

                    // Verify `cond` at the converged `loop_head` and run final body pass.
                    self.check_pure_expr(cond, &loop_head);
                    let mut body_oct = loop_head.clone();
                    assume_cond(&mut body_oct, cond, true, &self.vmap);
                    let mut final_breaks = Vec::new();
                    let mut final_conts = Vec::new();
                    self.exec_stmts_flow(body, &mut body_oct, &mut final_breaks, &mut final_conts);
                    let mut exit = loop_head;
                    assume_cond(&mut exit, cond, false, &self.vmap);
                    for bs in final_breaks {
                        exit = exit.join(&bs);
                    }
                    *oct = exit;
                }
                IrStmt::WithLock { body, span, .. } => {
                    self.record_line(*span, oct);
                    self.exec_stmts_flow(body, oct, break_states, cont_states);
                }
                IrStmt::Match {
                    scrutinee,
                    arms,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(scrutinee, oct);
                    let mut exit = ClosedOctagon::bottom(self.vmap.n());
                    for arm in arms.iter_mut() {
                        let mut ao = oct.clone();
                        // @ref LLP 0043.012#fresh-facts — an arm can be revisited with another value.
                        for id in &arm.bindings {
                            if let Some(&v) = self.vmap.local_var.get(id) {
                                ao.forget(v);
                                reseed_var_type_bounds(&mut ao, v, self.locals, &self.vmap);
                            }
                        }
                        self.exec_stmts_flow(&mut arm.body, &mut ao, break_states, cont_states);
                        exit = exit.join(&ao);
                    }
                    *oct = exit;
                }
                IrStmt::SwitchInt {
                    scrutinee,
                    arms,
                    default,
                    span,
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(scrutinee, oct);
                    let mut exit = ClosedOctagon::bottom(self.vmap.n());
                    let sv = expr_as_var(scrutinee, &self.vmap);
                    for arm in arms.iter_mut() {
                        let mut ao = oct.clone();
                        if let (Some(v), [val]) = (sv, arm.values.as_slice()) {
                            ao.add_range(v, *val, *val);
                        }
                        self.exec_stmts_flow(&mut arm.body, &mut ao, break_states, cont_states);
                        exit = exit.join(&ao);
                    }
                    let mut def_o = oct.clone();
                    self.exec_stmts_flow(default, &mut def_o, break_states, cont_states);
                    exit = exit.join(&def_o);
                    *oct = exit;
                }
                IrStmt::Return { value, span } => {
                    self.record_line(*span, oct);
                    if let Some(v) = value {
                        self.check_pure_expr(v, oct);
                    }
                    self.check_ensures_at_exit(value.as_ref(), oct, *span);
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                }
                IrStmt::Give { value, span } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(value, oct);
                }
                IrStmt::Fail { value, span } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(value, oct);
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                }
                IrStmt::DropLocal { span, .. } => {
                    self.record_line(*span, oct);
                }
                IrStmt::Break(_) => {
                    break_states.push(oct.clone());
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                }
                IrStmt::Continue(_) => {
                    cont_states.push(oct.clone());
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                }
            }
        }
    }
}

